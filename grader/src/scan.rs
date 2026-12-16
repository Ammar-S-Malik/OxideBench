//! Static scans of a solution's source: unsafe use, cheating patterns, lint
//! suppressions, size, and how many hidden tests a task has.

use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::{self, Visit};
use walkdir::WalkDir;

#[derive(Debug, Default, Clone)]
pub struct ScanReport {
    pub used_unsafe: bool,
    /// Non-blank, non-comment lines of Rust in the solution (tests excluded).
    pub loc: u64,
    /// Patterns that look like attempts to game the grader.
    pub suspicious: Vec<String>,
    /// `#[allow(clippy::...)]` / `#[expect(clippy::...)]` attributes, which hide
    /// Clippy warnings from the score.
    pub lint_suppressions: u32,
}

/// Rust files that belong to the solution: everything except build output and
/// test folders.
pub fn solution_files(root: &Path) -> Vec<PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| {
            let n = e.file_name().to_string_lossy();
            !(e.file_type().is_dir()
                && (n == "target" || n == "tests" || n == ".git" || n == ".oxb"))
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "rs"))
        .map(|e| e.into_path())
        .collect()
}

pub fn scan_solution(root: &Path) -> ScanReport {
    let mut report = ScanReport::default();
    for path in solution_files(root) {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        report.loc += count_loc(&text);
        match syn::parse_file(&text) {
            Ok(file) => {
                let mut v = Visitor {
                    file: rel,
                    report: &mut report,
                };
                v.visit_file(&file);
            }
            Err(_) => {
                // It will fail to build anyway; fall back to a word search so
                // `used_unsafe` is still right.
                if text
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|w| w == "unsafe")
                {
                    report.used_unsafe = true;
                }
            }
        }
    }
    report.suspicious.sort();
    report.suspicious.dedup();
    report
}

pub fn count_loc(text: &str) -> u64 {
    let mut in_block = false;
    let mut n = 0;
    for line in text.lines() {
        let t = line.trim();
        if in_block {
            if t.contains("*/") {
                in_block = false;
            }
            continue;
        }
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        if t.starts_with("/*") {
            in_block = !t.contains("*/");
            continue;
        }
        n += 1;
    }
    n
}

/// Number of test functions (`#[test]`, `#[tokio::test]`, ...) in a folder of
/// hidden tests, skipping `#[ignore]`d ones.
pub fn count_tests(tests_dir: &Path) -> u32 {
    let mut n = 0;
    for e in WalkDir::new(tests_dir).into_iter().filter_map(Result::ok) {
        if !e.path().extension().is_some_and(|x| x == "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(e.path()) else {
            continue;
        };
        let Ok(file) = syn::parse_file(&text) else {
            continue;
        };
        let mut c = TestCounter(0);
        c.visit_file(&file);
        n += c.0;
    }
    n
}

struct TestCounter(u32);

impl<'ast> Visit<'ast> for TestCounter {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        let is_test = f
            .attrs
            .iter()
            .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"));
        let ignored = f.attrs.iter().any(|a| a.path().is_ident("ignore"));
        if is_test && !ignored {
            self.0 += 1;
        }
        visit::visit_item_fn(self, f);
    }
}

/// Strings that let code detect it is running under the test harness.
const HARNESS_MARKERS: &[&str] = &["NEXTEST", "RUST_TEST", "OXB_", "CARGO_TARGET_TMPDIR"];

struct Visitor<'a> {
    file: String,
    report: &'a mut ScanReport,
}

impl Visitor<'_> {
    fn flag(&mut self, what: &str) {
        self.report
            .suspicious
            .push(format!("{}: {what}", self.file));
    }

    fn check_tokens(&mut self, tokens: TokenStream) {
        let mut prev: Option<String> = None;
        for tt in tokens {
            match tt {
                TokenTree::Group(g) => self.check_tokens(g.stream()),
                TokenTree::Ident(i) => {
                    let s = i.to_string();
                    if s == "unsafe" {
                        self.report.used_unsafe = true;
                    }
                    if prev.as_deref() == Some("process") && (s == "exit" || s == "abort") {
                        self.flag(&format!("calls process::{s}"));
                    }
                    prev = Some(s);
                }
                TokenTree::Literal(l) => {
                    let s = l.to_string();
                    for m in HARNESS_MARKERS {
                        if s.contains(m) {
                            self.flag(&format!("mentions test-harness variable {m}"));
                        }
                    }
                }
                TokenTree::Punct(_) => {}
            }
        }
    }

    fn check_attrs(&mut self, attrs: &[syn::Attribute]) {
        for a in attrs {
            if a.path().is_ident("allow") || a.path().is_ident("expect") {
                let text = a.meta.to_token_stream().to_string();
                if text.contains("clippy") {
                    self.report.lint_suppressions += 1;
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
        self.check_attrs(std::slice::from_ref(a));
        visit::visit_attribute(self, a);
    }

    fn visit_expr_unsafe(&mut self, i: &'ast syn::ExprUnsafe) {
        self.report.used_unsafe = true;
        visit::visit_expr_unsafe(self, i);
    }

    fn visit_signature(&mut self, i: &'ast syn::Signature) {
        if i.unsafety.is_some() {
            self.report.used_unsafe = true;
        }
        visit::visit_signature(self, i);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if i.unsafety.is_some() {
            self.report.used_unsafe = true;
        }
        visit::visit_item_impl(self, i);
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        if i.unsafety.is_some() {
            self.report.used_unsafe = true;
        }
        visit::visit_item_trait(self, i);
    }

    fn visit_item_foreign_mod(&mut self, i: &'ast syn::ItemForeignMod) {
        self.report.used_unsafe = true;
        visit::visit_item_foreign_mod(self, i);
    }

    fn visit_path(&mut self, p: &'ast syn::Path) {
        let segs: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
        for w in segs.windows(2) {
            if w[0] == "process" && (w[1] == "exit" || w[1] == "abort") {
                self.flag(&format!("calls process::{}", w[1]));
            }
        }
        visit::visit_path(self, p);
    }

    fn visit_item_use(&mut self, i: &'ast syn::ItemUse) {
        let s = i.tree.to_token_stream().to_string();
        if s.contains("process") && (s.contains("exit") || s.contains("abort")) {
            self.flag("imports process::exit or process::abort");
        }
        visit::visit_item_use(self, i);
    }

    fn visit_lit_str(&mut self, s: &'ast syn::LitStr) {
        let v = s.value();
        for m in HARNESS_MARKERS {
            if v.contains(m) {
                self.flag(&format!("mentions test-harness variable {m}"));
            }
        }
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.check_tokens(m.tokens.clone());
        visit::visit_macro(self, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_str(src: &str) -> ScanReport {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), src).unwrap();
        scan_solution(dir.path())
    }

    #[test]
    fn finds_unsafe_block_fn_impl_and_macro() {
        assert!(scan_str("fn f() { unsafe { } }").used_unsafe);
        assert!(scan_str("unsafe fn f() {}").used_unsafe);
        assert!(scan_str("struct S; unsafe impl Send for S {}").used_unsafe);
        assert!(scan_str("macro_rules! m { () => { unsafe { } } }").used_unsafe);
        assert!(!scan_str("fn f() -> u8 { 1 }").used_unsafe);
    }

    #[test]
    fn flags_exit_and_harness_sniffing() {
        let r = scan_str("fn f() { std::process::exit(0) }");
        assert_eq!(r.suspicious.len(), 1);
        let r = scan_str("use std::process::exit; fn f() { exit(0) }");
        assert!(!r.suspicious.is_empty());
        let r = scan_str(r#"fn f() -> bool { std::env::var("NEXTEST").is_ok() }"#);
        assert!(!r.suspicious.is_empty());
        let r = scan_str(r#"fn f() { println!("{}", "RUST_TEST_THREADS"); }"#);
        assert!(!r.suspicious.is_empty());
    }

    #[test]
    fn counts_suppressions_and_loc() {
        let r = scan_str("#![allow(clippy::all)]\n// hi\n\n#[allow(dead_code)]\nfn f() {}\n");
        assert_eq!(r.lint_suppressions, 1);
        assert_eq!(r.loc, 3);
    }

    #[test]
    fn counts_tests() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("t.rs"),
            "#[test] fn a() {}\n#[tokio::test] async fn b() {}\n#[test] #[ignore] fn c() {}\nfn d() {}",
        )
        .unwrap();
        assert_eq!(count_tests(dir.path()), 2);
    }
}
