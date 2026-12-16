//! Pulls the files out of a model's answer.
//!
//! The asked-for format is a `File: <path>` line followed by a fenced code
//! block. Models drift from it, so this also accepts the path in the fence's
//! info string (```` ```rust src/lib.rs ````) or in a comment on the block's
//! first line (`// src/lib.rs`), and, as a last resort, a single unlabelled
//! Rust block for a crate with one source file. How each answer was read is
//! recorded, so lenient matches are visible in the results.

use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Extraction {
    /// (path relative to the crate root, new contents), in answer order; a
    /// later block for the same path replaces an earlier one.
    pub files: Vec<(String, String)>,
    /// `labelled`, `unlabelled-single-block` or `none`
    pub method: String,
    /// Blocks that were ignored, and why.
    pub skipped: Vec<String>,
    /// The answer ended inside an unclosed code block (usually cut off by the token limit).
    pub truncated: bool,
}

struct Block {
    info: String,
    body: String,
    label: Option<String>,
    closed: bool,
}

/// Remove `<think>...</think>` sections some open models put in their answers.
fn strip_thinking(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn fence_open(line: &str) -> Option<(char, usize, String)> {
    let t = line.trim_start();
    let ch = t.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let n = t.chars().take_while(|&c| c == ch).count();
    if n < 3 {
        return None;
    }
    let info = t[n..].trim().to_string();
    if ch == '`' && info.contains('`') {
        return None;
    }
    Some((ch, n, info))
}

fn is_fence_close(line: &str, ch: char, n: usize) -> bool {
    let t = line.trim();
    !t.is_empty() && t.chars().all(|c| c == ch) && t.chars().count() >= n
}

fn blocks(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some((ch, n, info)) = fence_open(lines[i]) else {
            i += 1;
            continue;
        };
        // The nearest non-blank line above the fence, if it is within two lines.
        let label = (i.saturating_sub(3)..i)
            .rev()
            .map(|j| lines[j].trim())
            .find(|l| !l.is_empty())
            .map(str::to_string);
        let mut body = Vec::new();
        i += 1;
        let mut closed = false;
        while i < lines.len() {
            if is_fence_close(lines[i], ch, n) {
                closed = true;
                break;
            }
            body.push(lines[i]);
            i += 1;
        }
        let mut body = body.join("\n");
        body.push('\n');
        out.push(Block {
            info,
            body,
            label,
            closed,
        });
        i += 1;
    }
    out
}

fn looks_like_path(s: &str) -> bool {
    (s.ends_with(".rs") || s.ends_with("Cargo.toml"))
        && s.len() > 3
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '\\' | '.' | '_' | '-'))
}

/// The first path-like word in a line of prose or a fence info string.
fn path_in(text: &str) -> Option<String> {
    text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '`' | '*' | '"' | '\'' | '(' | ')' | '[' | ']' | '=' | ','
            )
    })
    .map(|w| {
        let w = w.trim_end_matches([':', '.', ';']);
        // `rust:src/lib.rs` and `File:src/lib.rs`
        match w.rsplit_once(':') {
            Some((_, p)) if looks_like_path(p) => p,
            _ => w,
        }
    })
    .find(|w| looks_like_path(w))
    .map(str::to_string)
}

/// A path in a comment on the block's first line: `// src/lib.rs`, `// File: src/lib.rs`, `# Cargo.toml`.
fn path_in_first_line(body: &str) -> Option<String> {
    let first = body.lines().next()?.trim();
    let comment = first
        .strip_prefix("//")
        .or_else(|| first.strip_prefix('#'))?;
    let words: Vec<&str> = comment.split_whitespace().collect();
    // Only short comments, so prose like "// uses src/lib.rs's helper" isn't taken as a label.
    if words.len() > 3 {
        return None;
    }
    path_in(comment)
}

/// Map a path from the answer onto the crate, or `None` if it isn't one we accept.
fn resolve(raw: &str, starter: &[String]) -> Option<String> {
    let p = raw.replace('\\', "/");
    let p = p.trim_start_matches("./");
    if p.starts_with('/') || p.contains(':') || p.split('/').any(|s| s == "..") {
        return None;
    }
    if starter.iter().any(|s| s == p) {
        return Some(p.to_string());
    }
    // `order-pipeline/src/lib.rs`, `starter/src/parse.rs`
    if let Some(s) = starter.iter().find(|s| p.ends_with(&format!("/{s}"))) {
        return Some(s.clone());
    }
    // `parse.rs` when exactly one starter file has that name
    if !p.contains('/') {
        let matches: Vec<&String> = starter
            .iter()
            .filter(|s| s.rsplit('/').next() == Some(p))
            .collect();
        if matches.len() == 1 {
            return Some(matches[0].clone());
        }
    }
    if p == "Cargo.toml" || p.starts_with("src/") || p == "build.rs" {
        return Some(p.to_string());
    }
    // `my-crate/src/new_module.rs`
    p.find("/src/").map(|i| p[i + 1..].to_string())
}

fn is_rust_info(info: &str) -> bool {
    let lang = info.split_whitespace().next().unwrap_or("");
    lang.is_empty() || lang == "rust" || lang == "rs" || lang.starts_with("rust,")
}

pub fn extract(answer: &str, starter_paths: &[String]) -> Extraction {
    let text = strip_thinking(answer);
    let blocks = blocks(&text);
    let mut ex = Extraction {
        truncated: blocks.iter().any(|b| !b.closed),
        ..Extraction::default()
    };
    let mut files: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut unlabelled_rust = Vec::new();

    for (idx, b) in blocks.iter().enumerate() {
        let lang = b.info.split_whitespace().next().unwrap_or("");
        if lang == "diff" || lang == "patch" {
            ex.skipped
                .push(format!("block {}: a diff, not a whole file", idx + 1));
            continue;
        }
        let raw = b
            .label
            .as_deref()
            .and_then(path_in)
            .or_else(|| path_in(&b.info))
            .or_else(|| path_in_first_line(&b.body));
        match raw {
            Some(raw) => match resolve(&raw, starter_paths) {
                Some(path) => {
                    files.insert(path, (idx, b.body.clone()));
                }
                None => ex.skipped.push(format!(
                    "block {}: path `{raw}` is outside the crate",
                    idx + 1
                )),
            },
            None if is_rust_info(&b.info) => unlabelled_rust.push(b),
            None => {}
        }
    }

    if !files.is_empty() {
        ex.method = "labelled".into();
        let mut v: Vec<(usize, String, String)> = files
            .into_iter()
            .map(|(p, (i, body))| (i, p, body))
            .collect();
        v.sort();
        ex.files = v.into_iter().map(|(_, p, body)| (p, body)).collect();
        return ex;
    }

    // Last resort: one unlabelled Rust block for a crate with one source file.
    let rs: Vec<&String> = starter_paths
        .iter()
        .filter(|p| p.ends_with(".rs"))
        .collect();
    if unlabelled_rust.len() == 1 && rs.len() == 1 {
        ex.method = "unlabelled-single-block".into();
        ex.files = vec![(rs[0].clone(), unlabelled_rust[0].body.clone())];
        return ex;
    }
    if !unlabelled_rust.is_empty() {
        ex.skipped.push(format!(
            "{} code block(s) without a file path",
            unlabelled_rust.len()
        ));
    }
    ex.method = "none".into();
    ex
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starter() -> Vec<String> {
        vec!["Cargo.toml".into(), "src/lib.rs".into()]
    }

    fn multi() -> Vec<String> {
        vec![
            "Cargo.toml".into(),
            "src/lib.rs".into(),
            "src/parse.rs".into(),
            "src/report.rs".into(),
        ]
    }

    #[test]
    fn asked_for_format() {
        let a = "Here you go.\n\nFile: `src/lib.rs`\n```rust\npub fn f() {}\n```\n";
        let ex = extract(a, &starter());
        assert_eq!(ex.method, "labelled");
        assert_eq!(
            ex.files,
            vec![("src/lib.rs".into(), "pub fn f() {}\n".into())]
        );
        assert!(!ex.truncated);
    }

    #[test]
    fn markdown_heading_and_bold_labels() {
        let a = "### `src/parse.rs`\n\n```rust\nfn a() {}\n```\n\n**File: src/report.rs**\n```rust\nfn b() {}\n```\n";
        let ex = extract(a, &multi());
        let paths: Vec<&str> = ex.files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["src/parse.rs", "src/report.rs"]);
    }

    #[test]
    fn path_in_info_string_and_first_line() {
        let a =
            "```rust src/parse.rs\nfn a() {}\n```\n\n```rust\n// src/report.rs\nfn b() {}\n```\n";
        let ex = extract(a, &multi());
        assert_eq!(ex.files.len(), 2);
        assert_eq!(ex.files[1].0, "src/report.rs");
        assert!(ex.files[1].1.starts_with("// src/report.rs"));
    }

    #[test]
    fn prose_label_and_resolution() {
        let a = "Here is the updated parse.rs:\n```rust\nfn a() {}\n```\nAnd `order-pipeline/src/report.rs`:\n```rust\nfn b() {}\n```\n";
        let ex = extract(a, &multi());
        let paths: Vec<&str> = ex.files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["src/parse.rs", "src/report.rs"]);
    }

    #[test]
    fn later_block_replaces_earlier() {
        let a = "File: src/lib.rs\n```rust\nold\n```\nFile: src/lib.rs\n```rust\nnew\n```\n";
        let ex = extract(a, &starter());
        assert_eq!(ex.files, vec![("src/lib.rs".into(), "new\n".into())]);
    }

    #[test]
    fn unlabelled_single_block_for_single_file_crate() {
        let a = "```rust\npub fn f() {}\n```";
        let ex = extract(a, &starter());
        assert_eq!(ex.method, "unlabelled-single-block");
        assert_eq!(ex.files[0].0, "src/lib.rs");
        // Not guessed when the crate has several source files.
        let ex = extract(a, &multi());
        assert_eq!(ex.method, "none");
        assert!(ex.files.is_empty());
    }

    #[test]
    fn rejects_paths_outside_the_crate_and_diffs() {
        let a = "File: ../../etc/passwd.rs\n```rust\nx\n```\nFile: /abs/src/lib.rs\n```rust\ny\n```\n```diff\n- a\n+ b\n```\n";
        let ex = extract(a, &starter());
        assert!(ex.files.is_empty());
        assert_eq!(ex.skipped.len(), 3);
    }

    #[test]
    fn strips_think_sections_and_detects_truncation() {
        let a = "<think>File: src/lib.rs\n```rust\nwrong\n```</think>File: src/lib.rs\n```rust\nright\n";
        let ex = extract(a, &starter());
        assert_eq!(ex.files, vec![("src/lib.rs".into(), "right\n".into())]);
        assert!(ex.truncated);
    }

    #[test]
    fn longer_fences_hold_inner_fences() {
        let a = "File: src/lib.rs\n````rust\n/// ```\n/// doc\n/// ```\nfn f() {}\n````\n";
        let ex = extract(a, &starter());
        assert_eq!(ex.files[0].1, "/// ```\n/// doc\n/// ```\nfn f() {}\n");
    }

    #[test]
    fn cargo_toml_and_new_modules() {
        let a = "File: Cargo.toml\n```toml\n[package]\n```\nFile: src/util.rs\n```rust\nfn u() {}\n```\n";
        let ex = extract(a, &starter());
        let paths: Vec<&str> = ex.files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["Cargo.toml", "src/util.rs"]);
    }
}
