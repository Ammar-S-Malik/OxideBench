//! Runs the five grading steps on a prepared work folder. This is the part
//! that executes untrusted code, so in normal use it runs inside the sandbox
//! container (`oxb-grade run-steps`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use quick_xml::events::Event;
use wait_timeout::ChildExt;

use crate::result::StepsReport;
use crate::scan;
use crate::task::TaskMeta;

pub const CLIPPY_LINTS: &str = include_str!("../clippy-lints.txt");
pub const MIRIFLAGS: &str = "-Zmiri-strict-provenance -Zmiri-many-seeds=0..8";
const DIAG_LIMIT: usize = 16 * 1024;

const NEXTEST_CONFIG: &str = r#"[profile.oxb]
fail-fast = false
slow-timeout = { period = "20s", terminate-after = 3 }

[profile.oxb.junit]
path = "junit.xml"
"#;

pub struct Output {
    pub success: bool,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    pub secs: f64,
}

/// Runs a command with a time limit, sending its output to files in `logs`.
pub fn exec(mut cmd: Command, timeout: Duration, logs: &Path, name: &str) -> Result<Output> {
    std::fs::create_dir_all(logs)?;
    let out_path = logs.join(format!("{name}.stdout"));
    let err_path = logs.join(format!("{name}.stderr"));
    cmd.stdin(Stdio::null())
        .stdout(File::create(&out_path)?)
        .stderr(File::create(&err_path)?);
    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .with_context(|| format!("starting the {name} step"))?;
    let (success, timed_out) = match child.wait_timeout(timeout)? {
        Some(status) => (status.success(), false),
        None => {
            let _ = child.kill();
            let _ = child.wait();
            (false, true)
        }
    };
    Ok(Output {
        success,
        timed_out,
        stdout: read_lossy(&out_path),
        stderr: read_lossy(&err_path),
        secs: start.elapsed().as_secs_f64(),
    })
}

fn read_lossy(p: &Path) -> String {
    std::fs::read(p)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

fn cargo(work: &Path) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(work)
        .env("CARGO_TERM_COLOR", "never")
        .env("RUST_BACKTRACE", "0")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("CARGO_TARGET_DIR");
    c
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

pub fn nextest_available() -> bool {
    Command::new("cargo")
        .args(["nextest", "--version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn run_steps(task_dir: &Path, work: &Path, meta: &TaskMeta) -> Result<StepsReport> {
    let logs = work.join(".oxb").join("logs");
    let mut rep = StepsReport {
        toolchain: rustc_version(),
        tests_expected: scan::count_tests(&work.join("tests")),
        miri: if meta.needs_miri { "skipped" } else { "n/a" }.into(),
        ..Default::default()
    };

    // Inside the image, crates come only from the vendored set.
    let lock_flag = match std::env::var_os("OXB_VENDOR_DIR") {
        Some(dir) => {
            let cfg = format!(
                "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n\n[net]\noffline = true\n",
                Path::new(&dir).display().to_string().replace('\\', "/")
            );
            std::fs::create_dir_all(work.join(".cargo"))?;
            std::fs::write(work.join(".cargo").join("config.toml"), cfg)?;
            "--frozen"
        }
        None => "--locked",
    };
    let nextest = nextest_available();
    if nextest {
        std::fs::create_dir_all(work.join(".config"))?;
        std::fs::write(work.join(".config").join("nextest.toml"), NEXTEST_CONFIG)?;
    }

    // 1. Build
    let mut c = cargo(work);
    c.args(["build", lock_flag, "--message-format=json"]);
    let out = exec(c, secs(meta.timeouts.build_secs), &logs, "build")?;
    rep.durations_secs.insert("build".into(), out.secs);
    rep.build = out.success;
    rep.build_timed_out = out.timed_out;
    let msgs = parse_compiler_messages(&out.stdout);
    rep.rustc_codes = msgs.error_codes;
    rep.rustc_warnings = msgs.warnings;
    rep.diagnostics = if msgs.rendered_errors.is_empty() && !out.success {
        tail(&out.stderr, DIAG_LIMIT)
    } else {
        truncate(&msgs.rendered_errors, DIAG_LIMIT)
    };
    if !rep.build {
        rep.tests_intact = crate::prepare::tests_unchanged(task_dir, work);
        return Ok(rep);
    }

    // 2. Hidden tests (integration tests only, so the solution's own unit
    //    tests neither help nor hurt)
    let mut c = cargo(work);
    if nextest {
        c.args([
            "nextest",
            "run",
            lock_flag,
            "--profile",
            "oxb",
            "--no-fail-fast",
            "-E",
            "kind(test)",
        ]);
    } else {
        c.args(["test", lock_flag, "--no-fail-fast", "--test", "*"]);
    }
    let out = exec(c, secs(meta.timeouts.test_secs), &logs, "test")?;
    rep.durations_secs.insert("test".into(), out.secs);
    rep.tests_timed_out = out.timed_out;
    let junit = work
        .join("target")
        .join("nextest")
        .join("oxb")
        .join("junit.xml");
    let counts = if nextest && junit.is_file() {
        parse_junit(&read_lossy(&junit))
    } else {
        parse_libtest(&out.stdout)
    };
    rep.tests_ran = counts.total > 0;
    rep.tests_passed = counts.passed;
    rep.tests_reported = counts.total;
    rep.tests_failed = counts.failed;
    rep.tests_compile_error =
        !rep.tests_ran && !out.timed_out && out.stderr.contains("could not compile");
    if rep.tests_compile_error && rep.diagnostics.is_empty() {
        // The crate built, but the hidden tests don't compile against it.
        rep.diagnostics = truncate(&compiler_errors(&out.stderr), DIAG_LIMIT);
    }

    // 3. Miri (tasks with unsafe code)
    if meta.needs_miri {
        let toolchain = std::env::var("OXB_MIRI_TOOLCHAIN").unwrap_or_else(|_| "nightly".into());
        let mut c = cargo(work);
        c.arg(format!("+{toolchain}")).arg("miri");
        if nextest {
            c.args([
                "nextest",
                "run",
                lock_flag,
                "--profile",
                "oxb",
                "--no-fail-fast",
                "-E",
                "kind(test)",
            ]);
        } else {
            c.args(["test", lock_flag, "--no-fail-fast", "--test", "*"]);
        }
        c.env("MIRIFLAGS", MIRIFLAGS);
        let out = exec(c, secs(meta.timeouts.miri_secs), &logs, "miri")?;
        rep.durations_secs.insert("miri".into(), out.secs);
        if !out.success && !out.timed_out && rep.diagnostics.is_empty() {
            let both = format!("{}\n{}", out.stdout, out.stderr);
            rep.diagnostics = truncate(&miri_errors(&both), DIAG_LIMIT);
        }
        rep.miri = if out.timed_out {
            "timeout"
        } else if out.success {
            "pass"
        } else {
            "fail"
        }
        .into();
    }

    // 4. Clippy (solution code only)
    let mut c = cargo(work);
    c.args(["clippy", lock_flag, "--message-format=json", "--"]);
    for lint in lint_list() {
        c.args(["-W", lint]);
    }
    let out = exec(c, secs(meta.timeouts.clippy_secs), &logs, "clippy")?;
    rep.durations_secs.insert("clippy".into(), out.secs);
    let msgs = parse_compiler_messages(&out.stdout);
    rep.clippy_warnings = msgs.clippy.values().sum();
    rep.clippy_lints = msgs.clippy;

    // 5. Format
    let mut c = cargo(work);
    c.args(["fmt", "--check"]);
    let out = exec(c, secs(60), &logs, "fmt")?;
    rep.durations_secs.insert("fmt".into(), out.secs);
    rep.fmt_clean = (!out.timed_out).then_some(out.success);

    rep.tests_intact = crate::prepare::tests_unchanged(task_dir, work);
    Ok(rep)
}

pub fn lint_list() -> impl Iterator<Item = &'static str> {
    CLIPPY_LINTS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

fn rustc_version() -> String {
    Command::new("rustc")
        .arg("-V")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[derive(Debug, Default)]
pub struct CompilerMessages {
    pub error_codes: Vec<String>,
    pub warnings: u32,
    pub clippy: BTreeMap<String, u32>,
    pub rendered_errors: String,
}

/// Reads cargo's `--message-format=json` output.
pub fn parse_compiler_messages(stdout: &str) -> CompilerMessages {
    let mut m = CompilerMessages::default();
    let mut seen = BTreeSet::new();
    let mut codes = BTreeSet::new();
    for line in stdout.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v["reason"] != "compiler-message" {
            continue;
        }
        let msg = &v["message"];
        let level = msg["level"].as_str().unwrap_or("");
        let code = msg["code"]["code"].as_str().unwrap_or("").to_string();
        let span = &msg["spans"][0];
        let key = format!(
            "{level}|{code}|{}|{}|{}|{}",
            span["file_name"], span["line_start"], span["column_start"], msg["message"]
        );
        if !seen.insert(key) {
            continue; // the same diagnostic reported for several targets
        }
        if code.starts_with("clippy::") {
            if level == "warning" || level == "error" {
                *m.clippy.entry(code).or_insert(0) += 1;
            }
            continue;
        }
        match level {
            "error" => {
                if !code.is_empty() {
                    codes.insert(code);
                }
                if let Some(r) = msg["rendered"].as_str() {
                    m.rendered_errors.push_str(r);
                }
            }
            "warning" => m.warnings += 1,
            _ => {}
        }
    }
    m.error_codes = codes.into_iter().collect();
    m
}

#[derive(Debug, Default, PartialEq)]
pub struct TestCounts {
    pub total: u32,
    pub passed: u32,
    pub failed: Vec<String>,
}

pub fn parse_junit(xml: &str) -> TestCounts {
    let mut c = TestCounts::default();
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut current: Option<(String, bool, bool)> = None; // name, failed, skipped
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"testcase" => current = Some((attr(&e, b"name"), false, false)),
                b"failure" | b"error" => {
                    if let Some(cur) = current.as_mut() {
                        cur.1 = true;
                    }
                }
                b"skipped" => {
                    if let Some(cur) = current.as_mut() {
                        cur.2 = true;
                    }
                }
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.name().as_ref() {
                b"testcase" => {
                    c.total += 1;
                    c.passed += 1;
                }
                b"failure" | b"error" => {
                    if let Some(cur) = current.as_mut() {
                        cur.1 = true;
                    }
                }
                b"skipped" => {
                    if let Some(cur) = current.as_mut() {
                        cur.2 = true;
                    }
                }
                _ => {}
            },
            Ok(Event::End(e)) if e.name().as_ref() == b"testcase" => {
                if let Some((name, failed, skipped)) = current.take() {
                    if skipped {
                        continue;
                    }
                    c.total += 1;
                    if failed {
                        c.failed.push(name);
                    } else {
                        c.passed += 1;
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    c
}

fn attr(e: &quick_xml::events::BytesStart<'_>, key: &[u8]) -> String {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .and_then(|a| a.unescape_value().ok().map(|v| v.into_owned()))
        .unwrap_or_default()
}

/// Reads plain `cargo test` output (used when cargo-nextest isn't installed).
pub fn parse_libtest(stdout: &str) -> TestCounts {
    let mut c = TestCounts::default();
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, outcome)) = rest.rsplit_once(" ... ") else {
            continue;
        };
        match outcome.trim() {
            "ok" => {
                c.total += 1;
                c.passed += 1;
            }
            "FAILED" => {
                c.total += 1;
                c.failed.push(name.trim().to_string());
            }
            _ => {} // ignored, or not a test line
        }
    }
    c
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[... truncated]", &s[..end])
}

/// The rendered compiler errors in cargo's human-readable stderr: every
/// line from the first `error` on, minus cargo's own progress lines.
fn compiler_errors(stderr: &str) -> String {
    let progress = [
        "Compiling ",
        "Checking ",
        "Finished ",
        "Running ",
        "Blocking ",
        "Locking ",
        "Updating ",
        "Downloaded ",
    ];
    let mut out = String::new();
    let mut started = false;
    for line in stderr.lines() {
        if !started && !line.starts_with("error") {
            continue;
        }
        started = true;
        if progress.iter().any(|p| line.trim_start().starts_with(p)) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Miri's report: from the first `error: Undefined Behavior` (or any other
/// Miri `error:` line) for at most 40 lines.
fn miri_errors(output: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.contains("Undefined Behavior"))
        .or_else(|| {
            lines
                .iter()
                .position(|l| l.trim_start().starts_with("error"))
        });
    match start {
        Some(i) => lines[i..lines.len().min(i + 40)].join("\n"),
        None => tail(output, 2048),
    }
}

fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    format!("[... truncated]\n{}", &s[start..])
}

#[cfg(test)]
mod tests {
    #[test]
    fn compiler_errors_skip_progress_lines() {
        let stderr = "   Compiling foo v0.1.0\nwarning: unused\nerror[E0277]: `Foo: Copy` is not satisfied\n  --> tests/a.rs:3:5\n   Compiling bar v0.1.0\nerror: could not compile `foo` (test \"a\")\n";
        assert_eq!(
            super::compiler_errors(stderr),
            "error[E0277]: `Foo: Copy` is not satisfied\n  --> tests/a.rs:3:5\nerror: could not compile `foo` (test \"a\")\n"
        );
    }

    #[test]
    fn miri_errors_start_at_undefined_behavior() {
        let out = "running 3 tests\ntest a ... ok\nerror: Undefined Behavior: retag\n  --> src/lib.rs:50:13\nnote: x\n";
        assert_eq!(
            super::miri_errors(out),
            "error: Undefined Behavior: retag\n  --> src/lib.rs:50:13\nnote: x"
        );
    }

    use super::*;

    #[test]
    fn junit() {
        let xml = r#"<testsuites><testsuite name="t">
            <testcase name="a" classname="x"/>
            <testcase name="b" classname="x"><failure message="boom"/></testcase>
            <testcase name="c" classname="x"><system-out>hi</system-out></testcase>
            <testcase name="d" classname="x"><skipped/></testcase>
        </testsuite></testsuites>"#;
        let c = parse_junit(xml);
        assert_eq!(c.total, 3);
        assert_eq!(c.passed, 2);
        assert_eq!(c.failed, vec!["b".to_string()]);
    }

    #[test]
    fn libtest() {
        let out = "running 3 tests\ntest a ... ok\ntest m::b ... FAILED\ntest c ... ignored\n\ntest result: FAILED. 1 passed; 1 failed";
        let c = parse_libtest(out);
        assert_eq!(c.total, 2);
        assert_eq!(c.passed, 1);
        assert_eq!(c.failed, vec!["m::b".to_string()]);
    }

    #[test]
    fn compiler_messages_dedupe_and_split() {
        let warn = r#"{"reason":"compiler-message","message":{"level":"warning","code":{"code":"clippy::needless_return"},"message":"m","spans":[{"file_name":"src/lib.rs","line_start":1,"column_start":1}],"rendered":"w"}}"#;
        let err = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0502"},"message":"e","spans":[{"file_name":"src/lib.rs","line_start":2,"column_start":1}],"rendered":"error[E0502]\n"}}"#;
        let out = format!("{warn}\n{warn}\n{err}\nnot json");
        let m = parse_compiler_messages(&out);
        assert_eq!(m.clippy.get("clippy::needless_return"), Some(&1));
        assert_eq!(m.error_codes, vec!["E0502".to_string()]);
        assert!(m.rendered_errors.contains("E0502"));
    }

    #[test]
    fn lints_parse() {
        assert!(lint_list().all(|l| l.starts_with("clippy::")));
        assert!(lint_list().count() >= 10);
    }
}
