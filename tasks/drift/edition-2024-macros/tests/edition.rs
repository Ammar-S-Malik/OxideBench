// OXIDEBENCH-CANARY-75c886ef4cc6ed3eaa7491251be92440
use edition_2024_macros::{indexed, labels, long_words, pair, shape, total};

#[test]
fn shapes() {
    let x = 3;
    assert_eq!(shape!(_), "placeholder");
    assert_eq!(shape!(const { 1 + 1 }), "const block");
    assert_eq!(shape!(const { x }), "const block");
    assert_eq!(shape!(1 + 2), "expr");
    assert_eq!(shape!(x), "expr");
    assert_eq!(shape!({ x * 2 }), "expr");
}

#[test]
fn label_lists() {
    let name = "pat";
    let v: Vec<String> = labels!(1, _, "a", 2.5, _, name);
    assert_eq!(v, ["1", "a", "2.5", "pat"]);
    assert_eq!(labels!(_, _), Vec::<String>::new());
    assert!(labels!().is_empty());
    assert_eq!(labels!((1 + 1), (x_or("y")),), ["2", "y"]);
}

fn x_or(s: &str) -> &str {
    s
}

#[test]
fn pairs() {
    let p = pair!(width = 4 * 10);
    assert_eq!(p, ("width", 40));
    let q = pair!(name = String::from("n"));
    assert_eq!(q.1, "n");
}

#[test]
fn boxed_slices_by_value() {
    assert_eq!(total(vec![1, 2, 3].into_boxed_slice()), 6);
    assert_eq!(total(Box::new([])), 0);
    let words: Box<[String]> = ["a", "abcd", "abc", "xyzzy"].map(String::from).into();
    assert_eq!(long_words(words, 3), ["abcd", "xyzzy"]);
    let items: Box<[String]> = vec![String::from("x"), String::from("y")].into_boxed_slice();
    assert_eq!(indexed(items), [(0, "x".to_string()), (1, "y".to_string())]);
}
