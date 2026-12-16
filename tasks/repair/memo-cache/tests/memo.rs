// OXIDEBENCH-CANARY-3aa083f635c6440880eb3970d116d07e
use std::cell::Cell;

use memo_cache::Memo;

fn stars(k: u64) -> String {
    "*".repeat(usize::try_from(k).unwrap())
}

#[test]
fn get_computes_once_per_key() {
    let calls = Cell::new(0);
    let mut m = Memo::new(|k| {
        calls.set(calls.get() + 1);
        stars(k)
    });
    assert_eq!(m.get(3), "***");
    assert_eq!(m.get(3), "***");
    assert_eq!(m.get(1), "*");
    assert_eq!(calls.get(), 2);
    assert_eq!(m.misses, 2);
}

#[test]
fn get_many_keeps_order_and_duplicates() {
    let mut m = Memo::new(stars);
    m.get(2);
    let got = m.get_many(&[1, 2, 1, 0]);
    assert_eq!(got, vec!["*", "**", "*", ""]);
    assert_eq!(m.misses, 3);
}

#[test]
fn get_many_empty() {
    let mut m = Memo::new(stars);
    assert!(m.get_many(&[]).is_empty());
    assert_eq!(m.misses, 0);
}

#[test]
fn longest_prefers_a_on_ties() {
    let mut m = Memo::new(|k| format!("{}", k % 100));
    assert_eq!(m.longest(5, 42), "42");
    assert_eq!(m.longest(42, 5), "42");
    assert_eq!(m.longest(17, 23), "17");
    assert_eq!(m.longest(123, 9), "23");
    assert_eq!(m.misses, 6);
}

#[test]
fn longest_same_key() {
    let mut m = Memo::new(stars);
    assert_eq!(m.longest(4, 4), "****");
    assert_eq!(m.misses, 1);
}
