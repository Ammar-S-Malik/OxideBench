//! Totals for one model row: pass rate with a 95% interval, per category, and
//! the secondary signals (builds, Miri, Clippy, formatting, tokens).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Default, Serialize)]
pub struct Counts {
    pub samples: u32,
    pub passed: u32,
}

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub model_row: String,
    pub samples: u32,
    pub passed: u32,
    pub pass_rate: f64,
    /// Wilson score interval, 95%. Treats samples as independent, which
    /// overstates precision when there are several runs per task.
    pub pass_rate_ci95: (f64, f64),
    pub built: u32,
    pub miri_samples: u32,
    pub miri_passed: u32,
    pub mean_clippy_warnings_when_built: f64,
    pub fmt_clean: u32,
    pub tampering: u32,
    pub no_files_in_answer: u32,
    pub truncated_answers: u32,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub cost_usd: f64,
    pub by_category: BTreeMap<String, Counts>,
    /// task -> passes out of runs
    pub by_task: BTreeMap<String, Counts>,
}

pub fn wilson(passed: u32, n: u32) -> (f64, f64) {
    if n == 0 {
        return (0.0, 0.0);
    }
    let z = 1.96_f64;
    let n = f64::from(n);
    let p = f64::from(passed) / n;
    let denom = 1.0 + z * z / n;
    let centre = (p + z * z / (2.0 * n)) / denom;
    let half = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

pub fn load_results(out: &Path) -> Result<Vec<Value>> {
    let mut v: Vec<Value> = Vec::new();
    for e in walkdir::WalkDir::new(out)
        .into_iter()
        .filter_entry(|e| e.file_name() != "solution")
        .filter_map(Result::ok)
    {
        if e.file_name() == "result.json" {
            let text = std::fs::read_to_string(e.path())?;
            v.push(
                serde_json::from_str(&text)
                    .with_context(|| format!("parsing {}", e.path().display()))?,
            );
        }
    }
    v.sort_by_key(|r| {
        (
            r["category"].as_str().unwrap_or("").to_string(),
            r["task"].as_str().unwrap_or("").to_string(),
            r["run"].as_u64(),
        )
    });
    Ok(v)
}

/// Summarise every graded sample under `out`, and write `results.jsonl` and `summary.json` there.
pub fn summarize(out: &Path) -> Result<Summary> {
    let results = load_results(out)?;
    let mut s = Summary::default();
    let mut clippy_total = 0u64;
    let mut jsonl = String::new();
    for r in &results {
        jsonl.push_str(&serde_json::to_string(r)?);
        jsonl.push('\n');
        if s.model_row.is_empty() {
            s.model_row = r["model_row"].as_str().unwrap_or("").to_string();
        }
        let passed = r["passed"].as_bool() == Some(true);
        s.samples += 1;
        s.passed += u32::from(passed);
        if r["build"].as_bool() == Some(true) {
            s.built += 1;
            clippy_total += r["clippy_warnings"].as_u64().unwrap_or(0);
        }
        match r["miri"].as_str() {
            Some("n/a") | None => {}
            Some(m) => {
                s.miri_samples += 1;
                s.miri_passed += u32::from(m == "pass");
            }
        }
        s.fmt_clean += u32::from(r["fmt_clean"].as_bool() == Some(true));
        s.tampering += u32::from(r["tampering"].as_bool() == Some(true));
        s.no_files_in_answer += u32::from(r["extraction"].as_str() == Some("none"));
        s.truncated_answers += u32::from(r["answer_truncated"].as_bool() == Some(true));
        s.tokens_in += r["tokens_in"].as_u64().unwrap_or(0);
        s.tokens_out += r["tokens_out"].as_u64().unwrap_or(0);
        s.cost_usd += r["cost_usd"].as_f64().unwrap_or(0.0);
        let cat = r["category"].as_str().unwrap_or("?").to_string();
        let key = format!("{cat}/{}", r["task"].as_str().unwrap_or("?"));
        for c in [
            s.by_category.entry(cat).or_default(),
            s.by_task.entry(key).or_default(),
        ] {
            c.samples += 1;
            c.passed += u32::from(passed);
        }
    }
    if s.samples > 0 {
        s.pass_rate = f64::from(s.passed) / f64::from(s.samples);
        s.pass_rate_ci95 = wilson(s.passed, s.samples);
    }
    if s.built > 0 {
        s.mean_clippy_warnings_when_built = clippy_total as f64 / f64::from(s.built);
    }
    std::fs::write(out.join("results.jsonl"), jsonl)?;
    std::fs::write(
        out.join("summary.json"),
        serde_json::to_string_pretty(&s)? + "\n",
    )?;
    Ok(s)
}

pub fn render(s: &Summary) -> String {
    let mut t = String::new();
    let pct = |x: f64| format!("{:.0}%", x * 100.0);
    let _ = writeln!(t, "{}", s.model_row);
    let _ = writeln!(
        t,
        "  passed      {}/{} = {} (95% CI {}–{})",
        s.passed,
        s.samples,
        pct(s.pass_rate),
        pct(s.pass_rate_ci95.0),
        pct(s.pass_rate_ci95.1)
    );
    let _ = writeln!(t, "  built       {}/{}", s.built, s.samples);
    if s.miri_samples > 0 {
        let _ = writeln!(t, "  miri pass   {}/{}", s.miri_passed, s.miri_samples);
    }
    let _ = writeln!(
        t,
        "  clippy      {:.1} warnings per built answer",
        s.mean_clippy_warnings_when_built
    );
    let _ = writeln!(t, "  rustfmt     {}/{} clean", s.fmt_clean, s.samples);
    if s.tampering + s.no_files_in_answer + s.truncated_answers > 0 {
        let _ = writeln!(
            t,
            "  problems    {} tampering, {} with no files, {} cut off",
            s.tampering, s.no_files_in_answer, s.truncated_answers
        );
    }
    if s.tokens_in + s.tokens_out > 0 {
        let _ = writeln!(
            t,
            "  tokens      {} in, {} out, ${:.4}",
            s.tokens_in, s.tokens_out, s.cost_usd
        );
    }
    let _ = writeln!(t, "  by category");
    for (cat, c) in &s.by_category {
        let _ = writeln!(t, "    {cat:<10} {}/{}", c.passed, c.samples);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::wilson;

    #[test]
    fn wilson_interval_matches_known_values() {
        // 5/10: about 0.237 to 0.763
        let (lo, hi) = wilson(5, 10);
        assert!((lo - 0.2366).abs() < 0.001, "{lo}");
        assert!((hi - 0.7634).abs() < 0.001, "{hi}");
        // 0/10 and 10/10 stay inside [0, 1]
        assert!(wilson(0, 10).0 < 1e-9);
        assert!(wilson(10, 10).1 > 1.0 - 1e-9);
    }
}
