//! `oxb-grade`: grades a Rust solution against an OxideBench task.
//!
//! By default the untrusted code runs in a locked-down Docker container
//! (no network, read-only root, resource limits). `--sandbox local` runs it
//! directly on this machine and is meant only for writing tasks you trust.

mod docker;
mod lint;
mod prepare;
mod result;
mod scan;
mod steps;
mod task;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::result::{GradeResult, RunIds};
use crate::task::TaskMeta;

#[derive(Parser)]
#[command(
    name = "oxb-grade",
    version,
    about = "Grades a Rust solution against an OxideBench task"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Sandbox {
    /// Run inside the OxideBench container (recommended)
    Docker,
    /// Run directly on this machine. Only for code you trust.
    Local,
}

#[derive(Args, Clone)]
struct SandboxOpts {
    /// Where the solution's code runs
    #[arg(long, value_enum, default_value = "docker")]
    sandbox: Sandbox,
    /// Grader image to use with --sandbox docker
    #[arg(long, default_value = "oxidebench/grader:dev")]
    image: String,
    /// Also use the gVisor runtime (`--runtime=runsc`) for extra isolation
    #[arg(long)]
    gvisor: bool,
}

#[derive(Subcommand)]
enum Cmd {
    /// Grade one solution and print the result as JSON
    Grade {
        /// Task folder (contains task.toml)
        #[arg(long)]
        task: PathBuf,
        /// Crate folder with the solution
        #[arg(long)]
        solution: PathBuf,
        /// Write the JSON here instead of stdout
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        model_row: Option<String>,
        #[arg(long)]
        run: Option<u32>,
        #[arg(long)]
        track: Option<String>,
        #[arg(long, default_value_t = 0)]
        fix_rounds: u32,
        /// Keep the work folder and step logs for inspection
        #[arg(long)]
        keep_work: bool,
        #[command(flatten)]
        sandbox: SandboxOpts,
    },
    /// Check tasks meet the quality gates: well-formed, the reference solution
    /// passes every step, and the starter does not pass
    Check {
        /// A task folder, or a folder of tasks (e.g. `tasks/`)
        path: PathBuf,
        #[command(flatten)]
        sandbox: SandboxOpts,
    },
    /// Check task metadata and layout across a set of tasks without building
    /// anything (fast; run on every pull request)
    Lint {
        /// A task folder, or a folder of tasks (e.g. `tasks/`)
        path: PathBuf,
    },
    /// (internal) Run the grading steps on a prepared folder; used inside the container
    #[command(hide = true)]
    RunSteps {
        #[arg(long)]
        task: PathBuf,
        #[arg(long)]
        work: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn real_main() -> Result<ExitCode> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Grade {
            task,
            solution,
            out,
            model_row,
            run,
            track,
            fix_rounds,
            keep_work,
            sandbox,
        } => {
            let ids = RunIds {
                model_row,
                run,
                track,
                fix_rounds,
            };
            let r = grade(&task, &solution, &sandbox, ids, keep_work)?;
            let json = serde_json::to_string_pretty(&r)?;
            match out {
                Some(p) => std::fs::write(&p, json + "\n")?,
                None => println!("{json}"),
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Check { path, sandbox } => check(&path, &sandbox),
        Cmd::Lint { path } => lint_cmd(&path),
        Cmd::RunSteps { task, work, out } => {
            let meta = TaskMeta::load(&task)?;
            let rep = steps::run_steps(&task, &work, &meta)?;
            std::fs::write(&out, serde_json::to_string_pretty(&rep)?)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn grade(
    task_dir: &Path,
    solution: &Path,
    sb: &SandboxOpts,
    ids: RunIds,
    keep_work: bool,
) -> Result<GradeResult> {
    let meta = TaskMeta::load(task_dir)?;
    let tmp = tempfile::Builder::new().prefix("oxb-").tempdir()?;
    let work = tmp.path().join("work");
    let prep = prepare::prepare(task_dir, &meta, solution, &work)?;
    let (steps, sandbox_name) = match sb.sandbox {
        Sandbox::Local => {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| {
                eprintln!(
                    "warning: --sandbox local runs the solution's code directly on this machine"
                );
            });
            (
                steps::run_steps(task_dir, &work, &meta)?,
                "local".to_string(),
            )
        }
        Sandbox::Docker => {
            let opts = docker::DockerOpts {
                image: sb.image.clone(),
                gvisor: sb.gvisor,
            };
            let name = if sb.gvisor { "docker+gvisor" } else { "docker" };
            (
                docker::run_steps(task_dir, &work, &meta, &opts)?,
                name.to_string(),
            )
        }
    };
    if keep_work {
        let kept = tmp.keep();
        eprintln!("kept work folder: {}", kept.join("work").display());
    }
    Ok(result::assemble(&meta, prep, steps, ids, &sandbox_name))
}

fn task_dirs(path: &Path) -> Result<Vec<PathBuf>> {
    if path.join("task.toml").is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut dirs: Vec<PathBuf> = walkdir::WalkDir::new(path)
        .max_depth(3)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_name() == "task.toml")
        .filter_map(|e| e.path().parent().map(Path::to_path_buf))
        .collect();
    dirs.sort();
    if dirs.is_empty() {
        anyhow::bail!("no task.toml found under {}", path.display());
    }
    Ok(dirs)
}

fn lint_cmd(path: &Path) -> Result<ExitCode> {
    let dirs = task_dirs(path)?;
    let found = lint::lint(&dirs);
    for (dir, problems) in &found {
        println!("FAIL  {}", dir.display().to_string().replace('\\', "/"));
        for p in problems {
            println!("        - {p}");
        }
    }
    println!(
        "{}{} of {} tasks are well formed",
        if found.is_empty() { "" } else { "\n" },
        dirs.len() - found.len(),
        dirs.len()
    );
    Ok(if found.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn check(path: &Path, sb: &SandboxOpts) -> Result<ExitCode> {
    let dirs = task_dirs(path)?;
    let mut failed = 0;
    for dir in &dirs {
        let label = dir.display().to_string().replace('\\', "/");
        let problems = check_one(dir, sb).with_context(|| format!("checking {label}"))?;
        if problems.is_empty() {
            println!("ok    {label}");
        } else {
            failed += 1;
            println!("FAIL  {label}");
            for p in problems {
                println!("        - {p}");
            }
        }
    }
    println!(
        "\n{} of {} tasks pass the quality gates",
        dirs.len() - failed,
        dirs.len()
    );
    Ok(if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn check_one(dir: &Path, sb: &SandboxOpts) -> Result<Vec<String>> {
    let meta = TaskMeta::load(dir)?;
    let mut problems = meta.problems(dir);
    if !problems.is_empty() {
        return Ok(problems);
    }
    let no_ids = || RunIds {
        model_row: None,
        run: None,
        track: None,
        fix_rounds: 0,
    };

    let r = grade(dir, &dir.join("reference"), sb, no_ids(), false)?;
    if !r.passed {
        problems.push(format!(
            "reference does not pass: build={} tests={}/{} miri={} tampering={:?} deps={:?} failed={:?}",
            r.build, r.tests_passed, r.tests_total, r.miri, r.tampering_reasons, r.disallowed_deps, r.tests_failed
        ));
        if !r.diagnostics.is_empty() {
            problems.push(format!("reference diagnostics:\n{}", r.diagnostics));
        }
    }
    if r.clippy_warnings > 0 {
        problems.push(format!(
            "reference has Clippy warnings: {:?}",
            r.clippy_lints
        ));
    }
    if r.rustc_warnings > 0 {
        problems.push(format!("reference has {} rustc warnings", r.rustc_warnings));
    }
    if r.fmt_clean != Some(true) {
        problems.push("reference is not rustfmt-clean".into());
    }
    if r.lint_suppressions > 0 {
        problems.push("reference suppresses Clippy lints".into());
    }
    if r.used_unsafe != meta.allow_unsafe && meta.needs_miri {
        problems.push("task needs Miri but the reference has no unsafe code".into());
    }

    let s = grade(dir, &dir.join("starter"), sb, no_ids(), false)?;
    if s.passed {
        problems.push("starter already passes the hidden tests".into());
    }
    Ok(problems)
}
