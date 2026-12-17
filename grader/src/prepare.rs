//! Builds the work folder for one grading run: copies the solution, removes
//! files that could change how it is built or graded, checks dependencies,
//! scans the source and adds the hidden tests.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use walkdir::WalkDir;

use crate::scan::{self, ScanReport};
use crate::task::TaskMeta;

/// Files and folders a solution may not supply. Where the starter has one,
/// the starter's copy is put back.
const CONTROLLED: &[&str] = &[
    ".cargo",
    ".config",
    "rust-toolchain",
    "rust-toolchain.toml",
    "clippy.toml",
    ".clippy.toml",
    "rustfmt.toml",
    ".rustfmt.toml",
    "tests",
    ".oxb",
    "target",
];

#[derive(Debug, Default)]
pub struct Prepared {
    pub notes: Vec<String>,
    pub tampering: Vec<String>,
    pub disallowed_deps: Vec<String>,
    pub scan: ScanReport,
}

pub fn prepare(task_dir: &Path, meta: &TaskMeta, solution: &Path, work: &Path) -> Result<Prepared> {
    let starter = task_dir.join("starter");
    let mut prep = Prepared::default();

    copy_tree(solution, work).with_context(|| format!("copying {}", solution.display()))?;

    for name in CONTROLLED {
        let p = work.join(name);
        if p.exists() {
            if *name == "tests" {
                prep.notes
                    .push("removed the solution's tests/ folder; hidden tests replace it".into());
            }
            remove(&p)?;
        }
        let s = starter.join(name);
        if s.exists() && *name != "tests" && *name != "target" {
            copy_tree(&s, &p)?;
        }
    }
    if !work.join("Cargo.lock").exists() && starter.join("Cargo.lock").exists() {
        std::fs::copy(starter.join("Cargo.lock"), work.join("Cargo.lock"))?;
        prep.notes
            .push("solution had no Cargo.lock; used the starter's".into());
    }

    // New build scripts or crates run code at build time and could rewrite
    // the hidden tests, so they are only allowed where the starter has them.
    let starter_files: BTreeSet<PathBuf> = rel_files(&starter).into_iter().collect();
    for rel in rel_files(work) {
        let name = rel
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if (name == "build.rs" || name == "Cargo.toml") && !starter_files.contains(&rel) {
            let what = if name == "build.rs" {
                "build script"
            } else {
                "crate"
            };
            prep.tampering.push(format!(
                "adds a {what} the starter doesn't have: {}",
                slash(&rel)
            ));
        }
    }

    // The edition decides what code means (keywords, macro matching, closure
    // captures), so a solution may not switch it to dodge the task.
    for rel in &starter_files {
        if rel.file_name().is_some_and(|n| n == "Cargo.toml") && work.join(rel).is_file() {
            let before = edition_of(&starter.join(rel))?;
            let after = edition_of(&work.join(rel))?;
            if before != after {
                prep.tampering.push(format!(
                    "changes the edition in {} from {before} to {after}",
                    slash(rel)
                ));
            }
        }
    }

    prep.disallowed_deps = check_deps(&starter, work, meta)?;
    prep.scan = scan::scan_solution(work);
    prep.tampering.extend(prep.scan.suspicious.iter().cloned());
    if prep.scan.used_unsafe && !meta.allow_unsafe {
        prep.tampering
            .push("uses `unsafe`, which this task does not allow".into());
    }

    copy_tree(&task_dir.join("tests"), &work.join("tests"))?;
    std::fs::create_dir_all(work.join(".oxb").join("logs"))?;
    Ok(prep)
}

/// True if the hidden tests in the work folder still match the task's.
pub fn tests_unchanged(task_dir: &Path, work: &Path) -> bool {
    let a = task_dir.join("tests");
    let b = work.join("tests");
    let fa = rel_files(&a);
    let fb = rel_files(&b);
    fa == fb
        && fa
            .iter()
            .all(|r| std::fs::read(a.join(r)).ok() == std::fs::read(b.join(r)).ok())
}

fn check_deps(starter: &Path, work: &Path, meta: &TaskMeta) -> Result<Vec<String>> {
    let mut allowed: BTreeSet<String> = meta.allowed_crates.iter().cloned().collect();
    for m in manifests(starter) {
        for d in deps_of(&m)? {
            allowed.insert(d.package);
        }
    }
    let mut bad = BTreeSet::new();
    for m in manifests(work) {
        for d in deps_of(&m)? {
            if d.git {
                bad.insert(format!("{} (git dependency)", d.package));
            } else if let Some(p) = d.path {
                let target = m.parent().unwrap_or(work).join(p);
                if !stays_inside(work, &target) {
                    bad.insert(format!("{} (path outside the solution)", d.package));
                }
            } else if !allowed.contains(&d.package) {
                bad.insert(d.package);
            }
        }
    }
    Ok(bad.into_iter().collect())
}

struct Dep {
    package: String,
    path: Option<String>,
    git: bool,
}

fn deps_of(manifest: &Path) -> Result<Vec<Dep>> {
    let text = std::fs::read_to_string(manifest)?;
    let v: toml::Value =
        toml::from_str(&text).with_context(|| format!("parsing {}", manifest.display()))?;
    let mut tables = Vec::new();
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(t) = v.get(key).and_then(|t| t.as_table()) {
            tables.push(t.clone());
        }
        if let Some(t) = v
            .get("workspace")
            .and_then(|w| w.get(key))
            .and_then(|t| t.as_table())
        {
            tables.push(t.clone());
        }
    }
    if let Some(targets) = v.get("target").and_then(|t| t.as_table()) {
        for (_, tv) in targets {
            for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
                if let Some(t) = tv.get(key).and_then(|t| t.as_table()) {
                    tables.push(t.clone());
                }
            }
        }
    }
    let mut out = Vec::new();
    for t in tables {
        for (name, spec) in t {
            let package = spec
                .get("package")
                .and_then(|p| p.as_str())
                .unwrap_or(&name)
                .to_string();
            if spec.get("workspace").and_then(toml::Value::as_bool) == Some(true) {
                continue; // resolved from [workspace.dependencies], checked there
            }
            out.push(Dep {
                package,
                path: spec
                    .get("path")
                    .and_then(|p| p.as_str())
                    .map(str::to_string),
                git: spec.get("git").is_some(),
            });
        }
    }
    Ok(out)
}

/// The `package.edition` of a manifest; Cargo's default is 2015.
fn edition_of(manifest: &Path) -> Result<String> {
    let text = std::fs::read_to_string(manifest)?;
    let v: toml::Value =
        toml::from_str(&text).with_context(|| format!("parsing {}", manifest.display()))?;
    Ok(match v.get("package").and_then(|p| p.get("edition")) {
        Some(toml::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => "2015".to_string(),
    })
}

fn manifests(root: &Path) -> Vec<PathBuf> {
    rel_files(root)
        .into_iter()
        .filter(|r| r.file_name().is_some_and(|n| n == "Cargo.toml"))
        .map(|r| root.join(r))
        .collect()
}

fn stays_inside(root: &Path, target: &Path) -> bool {
    let rel = target.strip_prefix(root).unwrap_or(target);
    if target.strip_prefix(root).is_err() {
        return false;
    }
    let mut depth: i32 = 0;
    for c in rel.components() {
        match c {
            Component::ParentDir => depth -= 1,
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            _ => return false,
        }
        if depth < 0 {
            return false;
        }
    }
    true
}

/// Files under `root`, as relative paths, skipping build output.
fn rel_files(root: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| {
            let n = e.file_name().to_string_lossy();
            !(e.file_type().is_dir() && (n == "target" || n == ".git"))
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.path().strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    v.sort();
    v
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn remove(p: &Path) -> Result<()> {
    if p.is_dir() {
        std::fs::remove_dir_all(p)?;
    } else {
        std::fs::remove_file(p)?;
    }
    Ok(())
}

pub fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    if from.is_file() {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
        return Ok(());
    }
    std::fs::create_dir_all(to)?;
    for e in WalkDir::new(from)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| {
            let n = e.file_name().to_string_lossy();
            !(e.file_type().is_dir() && (n == "target" || n == ".git"))
        })
    {
        let e = e?;
        if e.file_type().is_symlink() {
            continue; // never follow links out of the solution
        }
        let rel = e.path().strip_prefix(from)?;
        let dest = to.join(rel);
        if e.file_type().is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else {
            std::fs::copy(e.path(), &dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_escape() {
        let root = Path::new("/w");
        assert!(stays_inside(root, Path::new("/w/sub/../x")));
        assert!(!stays_inside(root, Path::new("/w/../etc")));
        assert!(!stays_inside(root, Path::new("/other")));
    }

    #[test]
    fn reads_the_edition() {
        let d = tempfile::tempdir().unwrap();
        let m = d.path().join("Cargo.toml");
        std::fs::write(&m, "[package]\nname = \"x\"\nedition = \"2024\"\n").unwrap();
        assert_eq!(edition_of(&m).unwrap(), "2024");
        std::fs::write(&m, "[package]\nname = \"x\"\n").unwrap();
        assert_eq!(edition_of(&m).unwrap(), "2015");
    }
}
