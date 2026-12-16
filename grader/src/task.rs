//! Task metadata (`task.toml`) and the checks every task must meet.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// Categories a task may belong to. `warmup` is for tasks adapted from freely
/// licensed sets that models have likely seen; it is reported separately.
pub const CATEGORIES: &[&str] = &[
    "ownership",
    "traits",
    "multifile",
    "async",
    "unsafe",
    "macros",
    "repair",
    "drift",
    "warmup",
];

pub const CANARY_PREFIX: &str = "OXIDEBENCH-CANARY-";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskMeta {
    pub id: String,
    pub category: String,
    /// When the task's key material appeared (YYYY-MM-DD). Used for the
    /// "newer than the model's training cutoff" filter.
    pub date: String,
    /// `original`, or where it was adapted from.
    pub source: String,
    pub difficulty: String,
    #[serde(default)]
    pub needs_miri: bool,
    #[serde(default)]
    pub allow_unsafe: bool,
    /// Crates (by package name) a solution may depend on beyond what the
    /// starter already uses.
    #[serde(default)]
    pub allowed_crates: Vec<String>,
    pub canary: String,
    /// True if an AI tool helped draft the task. A person still reviews it.
    /// Shown on the results site; the grader itself does not use it.
    #[allow(dead_code)]
    #[serde(default)]
    pub ai_assisted: bool,
    #[serde(default)]
    pub timeouts: Timeouts,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Timeouts {
    pub build_secs: u64,
    pub test_secs: u64,
    pub miri_secs: u64,
    pub clippy_secs: u64,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            build_secs: 300,
            test_secs: 120,
            miri_secs: 900,
            clippy_secs: 300,
        }
    }
}

impl Timeouts {
    pub fn total_secs(&self) -> u64 {
        // build, tests, miri, clippy, plus fmt and slack
        self.build_secs + self.test_secs + self.miri_secs + self.clippy_secs + 60
    }
}

impl TaskMeta {
    pub fn load(task_dir: &Path) -> Result<Self> {
        let path = task_dir.join("task.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    /// Problems with the task's metadata and layout. Empty means it is well formed.
    pub fn problems(&self, task_dir: &Path) -> Vec<String> {
        let mut p = Vec::new();
        let dir_name = task_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if self.id != dir_name {
            p.push(format!(
                "id `{}` does not match folder name `{dir_name}`",
                self.id
            ));
        }
        if !CATEGORIES.contains(&self.category.as_str()) {
            p.push(format!("unknown category `{}`", self.category));
        }
        if let Some(parent) = task_dir.parent().and_then(|d| d.file_name()) {
            if parent.to_string_lossy() != self.category {
                p.push(format!(
                    "task is in folder `{}` but its category is `{}`",
                    parent.to_string_lossy(),
                    self.category
                ));
            }
        }
        if self.source.trim().is_empty() {
            p.push("source is empty (use `original` or name where it was adapted from)".into());
        }
        if !is_iso_date(&self.date) {
            p.push(format!("date `{}` is not YYYY-MM-DD", self.date));
        }
        if !["easy", "medium", "hard"].contains(&self.difficulty.as_str()) {
            p.push(format!(
                "difficulty `{}` is not easy/medium/hard",
                self.difficulty
            ));
        }
        if !self.canary.starts_with(CANARY_PREFIX) || self.canary.len() < CANARY_PREFIX.len() + 16 {
            p.push("canary must be OXIDEBENCH-CANARY- followed by a random id".into());
        }
        if self.needs_miri && !self.allow_unsafe {
            p.push("needs_miri is set but allow_unsafe is not".into());
        }
        for f in [
            "prompt.md",
            "starter/Cargo.toml",
            "starter/Cargo.lock",
            "reference/Cargo.toml",
        ] {
            if !task_dir.join(f).is_file() {
                p.push(format!("missing {f}"));
            }
        }
        let tests = task_dir.join("tests");
        let mut test_files = 0;
        if let Ok(rd) = std::fs::read_dir(&tests) {
            for e in rd.flatten() {
                let path = e.path();
                if path.extension().is_some_and(|x| x == "rs") {
                    test_files += 1;
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    if !text.contains(&self.canary) {
                        p.push(format!(
                            "tests/{} does not contain the task's canary string",
                            e.file_name().to_string_lossy()
                        ));
                    }
                }
            }
        }
        if test_files == 0 {
            p.push("tests/ has no .rs files".into());
        }
        if task_dir.join("starter/tests").exists() || task_dir.join("reference/tests").exists() {
            p.push(
                "starter/ and reference/ must not contain tests/ (hidden tests live in tests/)"
                    .into(),
            );
        }
        p
    }
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert!(is_iso_date("2026-12-16"));
        assert!(!is_iso_date("2026-1-16"));
        assert!(!is_iso_date("16/12/2026"));
    }
}
