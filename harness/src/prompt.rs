//! The prompt every model gets. One system prompt, one template, one answer
//! format, so all models are asked the same way. Changing any of it changes
//! `PROMPT_VERSION`, and results from different versions are not compared.

use crate::task::Task;

pub const PROMPT_VERSION: &str = "A-1";

pub const SYSTEM: &str = "You are an expert Rust programmer. You will be given a programming task \
and the files of a small Rust crate. Change the crate so that it does what the task asks. \
Reply with the complete new contents of every file you change, in the format the task describes. \
Think as much as you need, but your final answer must contain the full files, not diffs or excerpts.";

/// The user message for Track A (one shot).
pub fn user_message(task: &Task) -> String {
    let mut s = String::new();
    s.push_str("# Task\n\n");
    s.push_str(task.prompt.trim());
    s.push_str("\n\n# Rules\n\n");
    s.push_str("- The crate is built with Rust 1.100.1 (stable), edition 2024, offline.\n");
    if task.meta.allowed_crates.is_empty() {
        s.push_str("- Only the dependencies already in `Cargo.toml` are available.\n");
    } else {
        s.push_str(&format!(
            "- Only the dependencies already in `Cargo.toml` are available ({}).\n",
            task.meta
                .allowed_crates
                .iter()
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    s.push_str(
        "- Hidden tests in `tests/` use the crate's public API. Keep the public names and \
         signatures the task describes.\n",
    );
    if task.meta.needs_miri {
        s.push_str(
            "- This task allows `unsafe` code. The hidden tests are also run under Miri, \
             which must report no undefined behaviour.\n",
        );
    } else if !task.meta.allow_unsafe {
        s.push_str("- Don't use `unsafe`.\n");
    }
    s.push_str(
        "- Clippy warnings and `rustfmt` formatting are reported separately. Passing the \
         hidden tests is what counts.\n\
         - Don't add a build script, don't detect the test harness, and don't exit the process.\n",
    );

    s.push_str("\n# Crate files\n\n");
    for (path, text) in &task.starter {
        s.push_str(&file_block(path, text));
        s.push('\n');
    }

    s.push_str(
        "# Answer format\n\n\
         For every file you change, write a line `File: <path>` (the path relative to the crate \
         root, e.g. `File: src/lib.rs`) followed by one code block with the complete new contents \
         of that file. Don't use diffs or placeholders like `// ... rest unchanged`. Files you \
         don't include stay as they are.\n",
    );
    s
}

/// A file as `File: path` plus a fenced block, using a longer fence if the
/// contents contain one.
pub fn file_block(path: &str, text: &str) -> String {
    let lang = if path.ends_with(".rs") {
        "rust"
    } else if path.ends_with(".toml") {
        "toml"
    } else {
        ""
    };
    let mut fence = "```".to_string();
    while text.contains(fence.as_str()) {
        fence.push('`');
    }
    let body = if text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{text}\n")
    };
    format!("File: `{path}`\n{fence}{lang}\n{body}{fence}\n")
}
