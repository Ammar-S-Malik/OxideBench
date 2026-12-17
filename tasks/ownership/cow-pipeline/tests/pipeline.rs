// OXIDEBENCH-CANARY-e8e6a4775cb4b337d1f209ed2da379f1
use std::borrow::Cow;

use cow_pipeline::{Pipeline, lowercase, replace, strip_prefix, trim, truncate_chars};

fn borrowed_from(c: &Cow<'_, str>, input: &str) -> bool {
    match c {
        Cow::Borrowed(s) => {
            let (start, end) = (
                input.as_ptr() as usize,
                input.as_ptr() as usize + input.len(),
            );
            let p = s.as_ptr() as usize;
            p >= start && p + s.len() <= end
        }
        Cow::Owned(_) => false,
    }
}

#[test]
fn empty_pipeline_borrows() {
    let input = String::from("Hello");
    let out = Pipeline::new().run(&input);
    assert!(borrowed_from(&out, &input));
    assert_eq!(out, "Hello");
}

#[test]
fn borrowing_steps_keep_borrowing() {
    let p = Pipeline::new()
        .then(trim())
        .then(strip_prefix("id:"))
        .then(truncate_chars(3))
        .then(lowercase());
    let input = String::from("  id:abcdef  ");
    let out = p.run(&input);
    assert_eq!(out, "abc");
    assert!(borrowed_from(&out, &input));
}

#[test]
fn owned_once_changed() {
    let p = Pipeline::new()
        .then(trim())
        .then(lowercase())
        .then(strip_prefix("x"))
        .then(truncate_chars(2));
    let input = "  XYZW ";
    let out = p.run(input);
    assert_eq!(out, "yz");
    assert!(matches!(out, Cow::Owned(_)));
}

#[test]
fn step_constructors() {
    assert!(matches!(lowercase()("abc"), Cow::Borrowed("abc")));
    assert_eq!(lowercase()("ÀB"), "àb");
    assert!(matches!(replace("a", "b")("xyz"), Cow::Borrowed("xyz")));
    assert_eq!(replace("ab", "")("cabab d"), "c d");
    assert!(matches!(strip_prefix("no")("yes"), Cow::Borrowed("yes")));
    assert_eq!(truncate_chars(2)("héllo"), "hé");
    assert_eq!(truncate_chars(10)("ab"), "ab");
    assert_eq!(truncate_chars(0)("ab"), "");
    assert!(matches!(trim()(" a "), Cow::Borrowed("a")));
}

#[test]
#[should_panic]
fn empty_replace_panics() {
    let _ = replace("", "x");
}

#[test]
fn steps_own_their_arguments() {
    let p = {
        let prefix = String::from("pre-");
        let from = String::from("-");
        Pipeline::new()
            .then(strip_prefix(&prefix))
            .then(replace(&from, "_"))
    };
    assert_eq!(p.run("pre-a-b"), "a_b");
    let input = String::from("pre-ab");
    assert!(borrowed_from(&p.run(&input), &input));
}

#[test]
fn fields() {
    let p = Pipeline::new().then(trim()).then(lowercase());
    let input = String::from(" a , B ,c");
    let out = p.run_fields(&input, ',');
    assert_eq!(out, ["a", "b", "c"]);
    assert!(borrowed_from(&out[0], &input));
    assert!(matches!(out[1], Cow::Owned(_)));
    assert!(borrowed_from(&out[2], &input));
    assert_eq!(p.run_fields("", ';'), [""]);
}

#[test]
fn custom_closures_and_threads() {
    let p = Pipeline::new()
        .then(|s: &str| {
            if s.len() > 4 {
                Cow::Borrowed(&s[1..])
            } else {
                Cow::Borrowed(s)
            }
        })
        .then(|s: &str| Cow::Owned(format!("<{s}>")));
    assert_eq!(p.run("abcdef"), "<bcdef>");
    let p = std::sync::Arc::new(p);
    let handles: Vec<_> = (0..3)
        .map(|i| {
            let p = std::sync::Arc::clone(&p);
            std::thread::spawn(move || p.run(&"x".repeat(i + 3)).into_owned())
        })
        .collect();
    let got: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(got, ["<xxx>", "<xxxx>", "<xxxx>"]);
}
