//! Loading tasks: metadata, the prompt and the starter crate's files.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

/// The fields of `task.toml` the harness needs. The grader validates the rest.
#[derive(Debug, Deserialize)]
pub struct Meta {
    pub id: String,
    pub category: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default)]
    pub allowed_crates: Vec<String>,
    #[serde(default)]
    pub needs_miri: bool,
    #[serde(default)]
    pub allow_unsafe: bool,
}

pub struct Task {
    pub dir: PathBuf,
    pub meta: Meta,
    pub prompt: String,
    /// Starter files the model sees, as (relative path, contents). `Cargo.lock`
    /// is left out: it is long and the model may not change it.
    pub starter: Vec<(String, String)>,
}

impl Task {
    pub fn load(dir: &Path) -> Result<Task> {
        let toml_path = dir.join("task.toml");
        let text = std::fs::read_to_string(&toml_path)
            .with_context(|| format!("reading {}", toml_path.display()))?;
        let meta: Meta =
            toml::from_str(&text).with_context(|| format!("parsing {}", toml_path.display()))?;
        let prompt = std::fs::read_to_string(dir.join("prompt.md"))
            .with_context(|| format!("reading prompt.md in {}", dir.display()))?;
        let starter = read_files(&dir.join("starter"))?
            .into_iter()
            .filter(|(p, _)| p != "Cargo.lock")
            .collect();
        Ok(Task {
            dir: dir.to_path_buf(),
            meta,
            prompt,
            starter,
        })
    }

    /// `category/id`, used in output paths and progress lines.
    pub fn key(&self) -> String {
        format!("{}/{}", self.meta.category, self.meta.id)
    }
}

/// Every file under `root` (skipping `target/`), as (relative path with `/`, contents).
pub fn read_files(root: &Path) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target")
    {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(entry.path())
            .with_context(|| format!("reading {}", entry.path().display()))?;
        out.push((rel, text));
    }
    out.sort();
    Ok(out)
}

/// Task folders under each path (a path may itself be a task folder).
pub fn find_tasks(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for path in paths {
        if path.join("task.toml").is_file() {
            dirs.push(path.clone());
            continue;
        }
        let before = dirs.len();
        for e in walkdir::WalkDir::new(path)
            .max_depth(3)
            .into_iter()
            .filter_map(Result::ok)
        {
            if e.file_name() == "task.toml" {
                if let Some(p) = e.path().parent() {
                    dirs.push(p.to_path_buf());
                }
            }
        }
        if dirs.len() == before {
            anyhow::bail!("no task.toml found under {}", path.display());
        }
    }
    dirs.sort();
    dirs.dedup();
    Ok(dirs)
}

/// Copy a crate folder, skipping `target/`.
pub fn copy_crate(from: &Path, to: &Path) -> Result<()> {
    for entry in walkdir::WalkDir::new(from)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target")
    {
        let entry = entry?;
        let rel = entry.path().strip_prefix(from)?;
        let dest = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else if entry.file_type().is_file() {
            std::fs::copy(entry.path(), &dest)
                .with_context(|| format!("copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}
