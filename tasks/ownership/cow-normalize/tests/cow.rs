// OXIDEBENCH-CANARY-a5b77fb2c3e614155b1551d6ff400219
use std::borrow::Cow;

use cow_normalize::{clean, clean_all, collapse_spaces, escape_html, normalize_path};

fn borrowed_from(c: &Cow<'_, str>, input: &str) -> bool {
    matches!(c, Cow::Borrowed(b) if b.as_ptr() == input.as_ptr() && b.len() == input.len())
}

#[test]
fn collapse() {
    for s in ["", "a", "a b c", "héllo wörld"] {
        assert!(borrowed_from(&collapse_spaces(s), s), "{s:?}");
    }
    assert_eq!(collapse_spaces("  a  b\t\nc "), "a b c");
    assert_eq!(collapse_spaces("a\tb"), "a b");
    assert_eq!(collapse_spaces(" a"), "a");
    assert_eq!(collapse_spaces("a "), "a");
    assert_eq!(collapse_spaces("   "), "");
    assert_eq!(collapse_spaces("x\u{a0}y"), "x y");
    assert!(matches!(collapse_spaces("a  b"), Cow::Owned(_)));
}

#[test]
fn escape() {
    for s in ["", "plain text", "a+b=c; ok"] {
        assert!(borrowed_from(&escape_html(s), s), "{s:?}");
    }
    assert_eq!(
        escape_html(r#"<a href="x">Tom & 'Jerry'</a>"#),
        "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;"
    );
    assert_eq!(escape_html("&amp;"), "&amp;amp;");
}

#[test]
fn paths() {
    for p in ["/", "a/b", "/usr/lib", "", "."] {
        assert!(borrowed_from(&normalize_path(p), p), "{p:?}");
    }
    assert_eq!(normalize_path(r"C:\Users\\ana\"), "C:/Users/ana");
    assert_eq!(normalize_path("a//b///c/"), "a/b/c");
    assert_eq!(normalize_path("//"), "/");
    assert_eq!(normalize_path(r"\"), "/");
    assert_eq!(normalize_path("a/"), "a");
}

#[test]
fn clean_combines() {
    let s = "fish & chips";
    assert_eq!(clean(s), "fish &amp; chips");
    let plain = "already clean";
    assert!(borrowed_from(&clean(plain), plain));
    let spaced = "  too   many  ";
    let c = clean(spaced);
    assert_eq!(c, "too many");
    assert!(matches!(c, Cow::Owned(_)));
    assert_eq!(clean(" <b>  x </b> "), "&lt;b&gt; x &lt;/b&gt;");
}

#[test]
fn clean_all_borrows_from_the_slice() {
    let lines = vec!["ok".to_owned(), " a  b ".to_owned(), "1 < 2".to_owned()];
    let out = clean_all(&lines);
    assert!(borrowed_from(&out[0], &lines[0]));
    assert_eq!(out, ["ok", "a b", "1 &lt; 2"]);
    let kept: Vec<Cow<str>> = {
        let cleaned = clean_all(&lines);
        cleaned
    };
    assert_eq!(kept.len(), 3);
}
