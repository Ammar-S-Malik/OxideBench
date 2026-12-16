//! Runs the grading steps inside the locked-down container.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};

use crate::result::StepsReport;
use crate::steps;
use crate::task::TaskMeta;

pub struct DockerOpts {
    pub image: String,
    pub gvisor: bool,
}

pub fn run_steps(
    task_dir: &Path,
    work: &Path,
    meta: &TaskMeta,
    opts: &DockerOpts,
) -> Result<StepsReport> {
    let task_abs = host_path(task_dir)?;
    let work_abs = host_path(work)?;
    let tests_abs = host_path(&task_dir.join("tests"))?;
    let name = format!(
        "oxb-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );

    let mut c = Command::new("docker");
    c.args(["run", "--rm", "--name", &name]);
    c.args(["--network", "none", "--read-only"]);
    c.args(["--tmpfs", "/tmp:rw,exec,size=2g"]);
    c.args([
        "--memory",
        "4g",
        "--memory-swap",
        "4g",
        "--cpus",
        "2",
        "--pids-limit",
        "1024",
    ]);
    c.args(["--cap-drop", "ALL", "--security-opt", "no-new-privileges"]);
    if opts.gvisor {
        c.arg("--runtime=runsc");
    }
    if let Some(user) = host_user() {
        c.args(["--user", &user]);
    }
    c.arg("--mount")
        .arg(format!("type=bind,source={task_abs},target=/task,readonly"));
    c.arg("--mount")
        .arg(format!("type=bind,source={work_abs},target=/work"));
    // The hidden tests are mounted read-only over the work copy, so nothing
    // the solution runs at build or test time can edit them.
    c.arg("--mount").arg(format!(
        "type=bind,source={tests_abs},target=/work/tests,readonly"
    ));
    c.args([
        opts.image.as_str(),
        "oxb-grade",
        "run-steps",
        "--task",
        "/task",
        "--work",
        "/work",
        "--out",
        "/work/.oxb/steps.json",
    ]);

    let logs = work.join(".oxb").join("host-logs");
    let limit = Duration::from_secs(meta.timeouts.total_secs() + 120);
    let out = steps::exec(c, limit, &logs, "docker")?;
    if out.timed_out {
        let _ = Command::new("docker").args(["kill", &name]).output();
    }
    let report_path = work.join(".oxb").join("steps.json");
    if !report_path.is_file() {
        if out.timed_out {
            bail!(
                "the container hit the overall time limit of {}s",
                limit.as_secs()
            );
        }
        bail!(
            "the grading container produced no result. Is Docker running and the image `{}` built?\n{}",
            opts.image,
            out.stderr.trim()
        );
    }
    let text = std::fs::read_to_string(&report_path)?;
    let mut rep: StepsReport =
        serde_json::from_str(&text).context("reading the container's result")?;
    // Re-check on the host rather than trusting the container's answer.
    rep.tests_intact = crate::prepare::tests_unchanged(task_dir, work);
    Ok(rep)
}

/// An absolute path Docker accepts as a bind-mount source.
fn host_path(p: &Path) -> Result<String> {
    let abs: PathBuf =
        std::fs::canonicalize(p).with_context(|| format!("resolving {}", p.display()))?;
    let s = abs.to_string_lossy().to_string();
    // Windows canonical paths start with \\?\, which Docker rejects.
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
    if s.contains(',') {
        bail!("paths containing commas can't be mounted: {s}");
    }
    Ok(s)
}

/// On Linux and macOS, run as the calling user so the work folder stays
/// writable. Docker Desktop on Windows doesn't need this.
fn host_user() -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    let id = |flag: &str| {
        Command::new("id")
            .arg(flag)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
    };
    Some(format!("{}:{}", id("-u")?, id("-g")?))
}
