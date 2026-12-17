//! Fast checks that need no build: each task's metadata and layout, plus
//! checks across the whole task set. Run on every pull request.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::task::TaskMeta;

/// Problems found in each task, by task folder. Tasks with none are left out.
pub fn lint(dirs: &[PathBuf]) -> BTreeMap<PathBuf, Vec<String>> {
    let mut found: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    let mut canaries: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut ids: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for dir in dirs {
        let mut p = Vec::new();
        match TaskMeta::load(dir) {
            Ok(meta) => {
                p.extend(meta.problems(dir));
                p.extend(layout_problems(dir));
                canaries.entry(meta.canary).or_default().push(dir.clone());
                ids.entry(meta.id).or_default().push(dir.clone());
            }
            Err(e) => p.push(format!("{e:#}")),
        }
        if !p.is_empty() {
            found.entry(dir.clone()).or_default().extend(p);
        }
    }
    for (what, map) in [("canary", &canaries), ("id", &ids)] {
        for dirs in map.values().filter(|d| d.len() > 1) {
            for d in dirs {
                let others: Vec<String> = dirs
                    .iter()
                    .filter(|o| *o != d)
                    .map(|o| o.display().to_string().replace('\\', "/"))
                    .collect();
                found
                    .entry(d.clone())
                    .or_default()
                    .push(format!("same {what} as {}", others.join(", ")));
            }
        }
    }
    found
}

/// Checks on the files that `TaskMeta::problems` does not cover.
fn layout_problems(dir: &Path) -> Vec<String> {
    let mut p = Vec::new();
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
    match read("prompt.md") {
        Some(text) if text.trim().len() < 200 => {
            p.push("prompt.md is too short to be a complete spec".into());
        }
        _ => {}
    }
    if !dir.join("reference/src").is_dir() || !dir.join("starter/src").is_dir() {
        p.push("starter/src and reference/src must both exist".into());
    }
    if let (Some(a), Some(b)) = (read("starter/Cargo.lock"), read("reference/Cargo.lock"))
        && normalise(&a) != normalise(&b)
    {
        p.push("starter/Cargo.lock and reference/Cargo.lock differ".into());
    }
    if let (Some(a), Some(b)) = (read("starter/Cargo.toml"), read("reference/Cargo.toml"))
        && deps(&a) != deps(&b)
    {
        p.push("starter/ and reference/ declare different dependencies".into());
    }
    p
}

fn normalise(s: &str) -> String {
    s.replace("\r\n", "\n")
}

/// The `[dependencies]` table, or `None` if the manifest doesn't parse.
fn deps(manifest: &str) -> Option<toml::Value> {
    let v: toml::Value = toml::from_str(manifest).ok()?;
    Some(
        v.get("dependencies")
            .cloned()
            .unwrap_or_else(|| toml::Value::Table(toml::map::Map::new())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_tables_compare_by_content() {
        let a = "[package]\nname = \"a\"\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\"] }\n";
        let b = "[package]\nname = \"a\"\nedition = \"2024\"\n\n[dependencies]\ntokio = {features = [\"rt\"], version = \"1\"}\n";
        let c = "[package]\nname = \"a\"\n";
        assert_eq!(deps(a), deps(b));
        assert_ne!(deps(a), deps(c));
        assert_eq!(deps(c), deps("[package]\nname = \"b\"\n[dependencies]\n"));
    }
}
