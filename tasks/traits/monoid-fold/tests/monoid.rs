// OXIDEBENCH-CANARY-20d540ec58d94f5bb3087e0e4e8dec8b
use monoid_fold::{Max, Monoid, MonoidExt, Summarize, concat_all, summarize_all};

#[test]
fn integers_and_strings() {
    assert_eq!(i64::empty(), 0);
    assert_eq!(5_i64.combine(-7), -2);
    assert_eq!(String::empty(), "");
    assert_eq!(
        String::from("ab").combine(String::from("cd")),
        String::from("abcd")
    );
}

#[test]
fn vectors_keep_order() {
    let v: Vec<u8> = vec![1, 2].combine(vec![3]);
    assert_eq!(v, vec![1, 2, 3]);
    let e: Vec<String> = Monoid::empty();
    assert!(e.is_empty());
}

#[test]
fn options() {
    assert_eq!(Some(2_i64).combine(Some(3)), Some(5));
    assert_eq!(Some(2_i64).combine(None), Some(2));
    assert_eq!(
        None.combine(Some(String::from("x"))),
        Some(String::from("x"))
    );
    assert_eq!(Option::<i64>::empty().combine(None), None);
}

#[test]
fn tuples_and_nesting() {
    let a = (1_i64, (String::from("a"), Some(vec![1_u8])));
    let b = (2_i64, (String::from("b"), None));
    assert_eq!(a.combine(b), (3, (String::from("ab"), Some(vec![1]))));
    let e: (i64, Max<u8>) = Monoid::empty();
    assert_eq!(e, (0, Max(None)));
}

#[test]
fn max() {
    assert_eq!(Max(Some(3)).combine(Max(Some(9))), Max(Some(9)));
    assert_eq!(Max(Some("b")).combine(Max(Some("a"))), Max(Some("b")));
    assert_eq!(Max(None).combine(Max(Some(1))), Max(Some(1)));
    assert_eq!(Max::<i32>::empty(), Max(None));
}

#[test]
fn concat_all_works_on_any_into_iterator() {
    let words = vec![String::from("ox"), String::from("ide")];
    assert_eq!(concat_all(words), "oxide");
    assert_eq!(concat_all([1_i64, 2, 3]), 6);
    assert_eq!(concat_all(Vec::<i64>::new()), 0);
    assert_eq!(concat_all((1..=4).map(|n| Max(Some(n)))), Max(Some(4)));
}

#[test]
fn fold_monoid_on_iterators() {
    let v: Vec<i32> = vec![vec![1], vec![], vec![2, 3]].into_iter().fold_monoid();
    assert_eq!(v, vec![1, 2, 3]);
    let s: String = "a-b-c".split('-').map(str::to_owned).fold_monoid();
    assert_eq!(s, "abc");
    assert_eq!(std::iter::empty::<i64>().fold_monoid(), 0);
}

#[test]
fn associativity_spot_check() {
    let (a, b, c) = (Some(1_i64), None, Some(4));
    assert_eq!(a.combine(b).combine(c), a.combine(b.combine(c)));
    let (x, y, z) = (Max(Some(2)), Max(None), Max(Some(7)));
    assert_eq!(x.combine(y).combine(z), x.combine(y.combine(z)));
}

struct Word(&'static str);

impl Summarize for Word {
    type Summary = (i64, Max<usize>);
    fn summarize(&self) -> Self::Summary {
        (1, Max(Some(self.0.len())))
    }
}

struct Line(&'static str);

impl Summarize for Line {
    type Summary = Vec<&'static str>;
    fn summarize(&self) -> Self::Summary {
        self.0.split_whitespace().collect()
    }
}

#[test]
fn summarize_all_uses_the_associated_type() {
    let words = [Word("rust"), Word("is"), Word("oxidised")];
    assert_eq!(summarize_all(&words), (3, Max(Some(8))));
    assert_eq!(summarize_all::<Word>(&[]), (0, Max(None)));
    let lines = [Line("a b"), Line(""), Line("c")];
    assert_eq!(summarize_all(&lines), vec!["a", "b", "c"]);
}
