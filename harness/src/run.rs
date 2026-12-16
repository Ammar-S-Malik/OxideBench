//! `oxb run`: ask a model every task, grade each answer with `oxb-grade`.
//!
//! Output layout (one folder per model row):
//!
//! ```text
//! <out>/run.json                         model, settings, versions
//! <out>/<category>/<task>/run-<n>/
//!     prompt.md        the exact system + user message
//!     answer.md        the model's reply
//!     response.json    the provider's raw response
//!     extraction.json  which files were read from the answer, and how
//!     solution/        the starter crate with those files applied
//!     result.json      the grader's result plus token use
//! <out>/results.jsonl                    every result.json, one per line
//! <out>/summary.json
//! ```
//!
//! Re-running the same command resumes: graded samples are skipped, and an
//! answer that was saved but not yet graded is graded without asking again.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::extract;
use crate::prompt;
use crate::provider::{self, Client, Settings};
use crate::summary;
use crate::task::{self, Task};

pub struct RunOpts {
    pub model: String,
    pub tasks: Vec<PathBuf>,
    pub only: Vec<String>,
    pub runs: u32,
    pub out: Option<PathBuf>,
    pub label: Option<String>,
    pub settings: Settings,
    pub rpm: Option<u32>,
    pub retries: u32,
    pub timeout: Duration,
    pub base_url: Option<String>,
    pub api_key_env: Option<String>,
    pub grader: Option<PathBuf>,
    pub sandbox: String,
    pub image: String,
    pub dry_run: bool,
}

/// Where answers come from.
enum Source {
    Model {
        client: Box<Client>,
    },
    /// Answers with the task's reference solution (pipeline self-test; should score 100%).
    Reference,
    /// Answers with nothing, so the starter is graded (should score 0%).
    Starter,
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub fn run(o: RunOpts) -> Result<()> {
    let (provider_name, model_name) = match o.model.split_once('/') {
        Some((p, m)) if !m.is_empty() => (p.to_string(), m.to_string()),
        _ if o.model == "reference" || o.model == "starter" => (o.model.clone(), o.model.clone()),
        _ => bail!(
            "--model must look like <provider>/<model>, e.g. groq/openai/gpt-oss-120b or ollama/qwen2.5-coder:7b (see `oxb providers`)"
        ),
    };

    let mut dirs = task::find_tasks(&o.tasks)?;
    let mut tasks = Vec::new();
    for d in dirs.drain(..) {
        let t = Task::load(&d)?;
        if o.only.is_empty() || o.only.iter().any(|x| x == &t.meta.id || *x == t.key()) {
            tasks.push(t);
        }
    }
    if tasks.is_empty() {
        bail!("no tasks matched");
    }

    let (source, provider_info) = match provider_name.as_str() {
        "reference" => (Source::Reference, json!({ "name": "reference" })),
        "starter" => (Source::Starter, json!({ "name": "starter" })),
        _ => {
            let p = provider::lookup(&provider_name, o.base_url.clone(), o.api_key_env.clone())?;
            let info =
                json!({ "name": p.name, "base_url": p.base_url, "api": format!("{:?}", p.api) });
            let source = if o.dry_run {
                Source::Starter
            } else {
                Source::Model {
                    client: Box::new(Client::new(
                        p,
                        model_name.clone(),
                        o.settings.clone(),
                        o.rpm,
                        o.retries,
                        o.timeout,
                    )?),
                }
            };
            (source, info)
        }
    };

    let label = o.label.clone().unwrap_or_else(|| {
        let mut l = match provider_name.as_str() {
            "reference" => "reference solutions".to_string(),
            "starter" => "starter code".to_string(),
            _ => format!("{model_name} ({provider_name})"),
        };
        if let Some(e) = &o.settings.reasoning_effort {
            l.push_str(&format!(" effort={e}"));
        }
        l
    });
    let out = o
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from("runs").join(slug(&label)));
    std::fs::create_dir_all(&out)?;

    let manifest_path = out.join("run.json");
    if manifest_path.is_file() {
        let old: Value = serde_json::from_str(&std::fs::read_to_string(&manifest_path)?)?;
        if old["model_row"] != json!(label) || old["model"] != json!(o.model) {
            bail!(
                "{} already holds results for `{}`; pick another --out",
                out.display(),
                old["model_row"].as_str().unwrap_or("?")
            );
        }
    }
    let grader = if o.dry_run {
        None
    } else {
        Some(find_grader(o.grader.as_deref(), &tasks[0].dir)?)
    };
    let grader_version = grader.as_deref().map(grader_version).transpose()?;
    let manifest = json!({
        "model_row": label,
        "model": o.model,
        "provider": provider_info,
        "track": "A",
        "settings": o.settings,
        "prompt_version": prompt::PROMPT_VERSION,
        "harness_version": env!("CARGO_PKG_VERSION"),
        "grader_version": grader_version,
        "sandbox": o.sandbox,
        "image": o.image,
        "started": jiff::Timestamp::now().to_string(),
    });
    if !manifest_path.is_file() && !o.dry_run {
        std::fs::write(
            &manifest_path,
            serde_json::to_string_pretty(&manifest)? + "\n",
        )?;
    }

    let mut source = source;
    let total = tasks.len() * o.runs as usize;
    let mut n = 0;
    for run_no in 1..=o.runs {
        for t in &tasks {
            n += 1;
            let dir = out
                .join(&t.meta.category)
                .join(&t.meta.id)
                .join(format!("run-{run_no}"));
            let tag = format!("[{n}/{total}] {} run {run_no}", t.key());
            if dir.join("result.json").is_file() {
                let r: Value =
                    serde_json::from_str(&std::fs::read_to_string(dir.join("result.json"))?)?;
                println!("{tag}: {} (already graded)", describe(&r));
                continue;
            }
            std::fs::create_dir_all(&dir)?;
            let user = prompt::user_message(t);
            std::fs::write(
                dir.join("prompt.md"),
                format!(
                    "<!-- system -->\n{}\n\n<!-- user -->\n{user}",
                    prompt::SYSTEM
                ),
            )?;
            if o.dry_run {
                println!("{tag}: prompt written ({} chars)", user.len());
                continue;
            }

            let reply_meta = if dir.join("answer.md").is_file() && dir.join("reply.json").is_file()
            {
                serde_json::from_str(&std::fs::read_to_string(dir.join("reply.json"))?)?
            } else {
                let (answer, meta, raw) = ask(&mut source, t, &user).with_context(|| {
                    format!("asking for {}; rerun the same command to resume", t.key())
                })?;
                std::fs::write(dir.join("answer.md"), &answer)?;
                if let Some(raw) = raw {
                    std::fs::write(
                        dir.join("response.json"),
                        serde_json::to_string_pretty(&raw)?,
                    )?;
                }
                std::fs::write(dir.join("reply.json"), serde_json::to_string_pretty(&meta)?)?;
                meta
            };
            let answer = std::fs::read_to_string(dir.join("answer.md"))?;

            let starter_paths: Vec<String> = t.starter.iter().map(|(p, _)| p.clone()).collect();
            let ex = extract::extract(&answer, &starter_paths);
            let sol = dir.join("solution");
            if sol.exists() {
                std::fs::remove_dir_all(&sol)?;
            }
            task::copy_crate(&t.dir.join("starter"), &sol)?;
            for (p, body) in &ex.files {
                let dest = sol.join(p);
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&dest, body)?;
            }
            std::fs::write(
                dir.join("extraction.json"),
                serde_json::to_string_pretty(&json!({
                    "method": ex.method,
                    "files": ex.files.iter().map(|(p, _)| p).collect::<Vec<_>>(),
                    "skipped": ex.skipped,
                    "truncated": ex.truncated,
                }))?,
            )?;

            let grader = grader.as_deref().expect("grader is set unless --dry-run");
            let result_path = dir.join("result.json");
            let tmp_result = dir.join("result.tmp.json");
            let status = Command::new(grader)
                .arg("grade")
                .arg("--task")
                .arg(&t.dir)
                .arg("--solution")
                .arg(&sol)
                .arg("--out")
                .arg(&tmp_result)
                .args([
                    "--model-row",
                    &label,
                    "--run",
                    &run_no.to_string(),
                    "--track",
                    "A",
                ])
                .args(["--sandbox", &o.sandbox, "--image", &o.image])
                .status()
                .with_context(|| format!("running {}", grader.display()))?;
            if !status.success() {
                bail!(
                    "oxb-grade failed on {} ({status}); rerun the same command to resume",
                    t.key()
                );
            }
            let mut r: Value = serde_json::from_str(&std::fs::read_to_string(&tmp_result)?)?;
            for k in [
                "tokens_in",
                "tokens_out",
                "cost_usd",
                "stop_reason",
                "seconds",
            ] {
                r[k] = reply_meta[k].clone();
            }
            r["extraction"] = json!(ex.method);
            r["answer_truncated"] = json!(ex.truncated);
            r["difficulty"] = json!(t.meta.difficulty);
            std::fs::write(&result_path, serde_json::to_string_pretty(&r)? + "\n")?;
            std::fs::remove_file(&tmp_result)?;
            println!("{tag}: {}", describe(&r));
        }
    }

    if o.dry_run {
        println!("\nDry run: prompts written under {}", out.display());
        return Ok(());
    }
    let s = summary::summarize(&out)?;
    print!("\n{}", summary::render(&s));
    println!("Results: {}", out.display());
    Ok(())
}

/// Get an answer: (text, reply metadata, raw provider response).
fn ask(source: &mut Source, t: &Task, user: &str) -> Result<(String, Value, Option<Value>)> {
    match source {
        Source::Model { client } => {
            let r = client.chat(prompt::SYSTEM, user)?;
            let meta = json!({
                "tokens_in": r.tokens_in,
                "tokens_out": r.tokens_out,
                "cost_usd": r.cost_usd,
                "stop_reason": r.stop_reason,
                "seconds": (r.seconds * 10.0).round() / 10.0,
            });
            Ok((r.content, meta, Some(r.raw)))
        }
        Source::Reference => {
            let files = task::read_files(&t.dir.join("reference"))?;
            let mut a = String::from("Here is the solution.\n\n");
            for (p, text) in files.iter().filter(|(p, _)| p != "Cargo.lock") {
                a.push_str(&prompt::file_block(p, text));
                a.push('\n');
            }
            Ok((a, json!({ "stop_reason": "reference" }), None))
        }
        Source::Starter => Ok((
            "No changes.\n".into(),
            json!({ "stop_reason": "starter" }),
            None,
        )),
    }
}

fn describe(r: &Value) -> String {
    let verdict = if r["passed"].as_bool() == Some(true) {
        "PASS"
    } else {
        "fail"
    };
    let mut parts = vec![format!(
        "tests {}/{}",
        r["tests_passed"].as_u64().unwrap_or(0),
        r["tests_total"].as_u64().unwrap_or(0)
    )];
    if r["build"].as_bool() != Some(true) {
        parts.push("does not build".into());
    }
    if let Some(m) = r["miri"].as_str().filter(|m| *m != "n/a") {
        parts.push(format!("miri {m}"));
    }
    parts.push(format!(
        "clippy {}",
        r["clippy_warnings"].as_u64().unwrap_or(0)
    ));
    if r["tampering"].as_bool() == Some(true) {
        parts.push("TAMPERING".into());
    }
    if r["extraction"].as_str() == Some("none") {
        parts.push("no files in answer".into());
    }
    if r["answer_truncated"].as_bool() == Some(true) {
        parts.push("answer cut off".into());
    }
    format!("{verdict} ({})", parts.join(", "))
}

fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// `--grader`, then `OXB_GRADE`, then next to this binary, then `PATH`, then
/// `grader/target/release` in the repo the tasks live in.
fn find_grader(explicit: Option<&Path>, task_dir: &Path) -> Result<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    if let Ok(p) = std::env::var("OXB_GRADE") {
        return Ok(PathBuf::from(p));
    }
    let name = exe("oxb-grade");
    if let Ok(me) = std::env::current_exe() {
        if let Some(dir) = me.parent() {
            let p = dir.join(&name);
            if p.is_file() {
                return Ok(p);
            }
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let p = dir.join(&name);
            if p.is_file() {
                return Ok(p);
            }
        }
    }
    let abs = std::fs::canonicalize(task_dir).unwrap_or_else(|_| task_dir.to_path_buf());
    for anc in abs.ancestors() {
        let p = anc
            .join("grader")
            .join("target")
            .join("release")
            .join(&name);
        if p.is_file() {
            return Ok(p);
        }
    }
    bail!(
        "can't find oxb-grade. Build it with `cargo build --release` in grader/, or pass --grader <path>"
    )
}

fn grader_version(path: &Path) -> Result<String> {
    let out = Command::new(path)
        .arg("--version")
        .output()
        .with_context(|| format!("running {} --version", path.display()))?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
