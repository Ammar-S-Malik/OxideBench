// OXIDEBENCH-CANARY-faf83a6daf90b774dc9a1589f10f8180
use std::collections::HashMap;

use generic_stats::{histogram, largest, mean, parse_all, sum_by_key, top_n};

#[test]
fn sums_per_key() {
    let sales = [("ann", 3u32), ("bob", 5), ("ann", 4)];
    let by = sum_by_key(&sales, |s| s.0, |s| s.1);
    assert_eq!(by.len(), 2);
    assert_eq!(by["ann"], 7);
    assert_eq!(by["bob"], 5);
    let lens = sum_by_key(&["aa", "b", "cc"], |w| w.len(), |_| 1.5f64);
    assert_eq!(lens[&2], 3.0);
}

#[test]
fn top_entries() {
    let m: HashMap<&str, i32> = [("a", 3), ("b", 9), ("c", 3), ("d", 1)].into();
    assert_eq!(top_n(&m, 3), [("b", 9), ("a", 3), ("c", 3)]);
    assert_eq!(top_n(&m, 10).len(), 4);
    assert!(top_n(&m, 0).is_empty());
}

#[test]
fn nan_values_sort_last() {
    let m: HashMap<String, f64> = [
        ("x".into(), f64::NAN),
        ("y".into(), 2.0),
        ("z".into(), 7.5),
        ("w".into(), f64::NAN),
    ]
    .into();
    let top = top_n(&m, 4);
    assert_eq!(top[0], ("z".to_owned(), 7.5));
    assert_eq!(top[1], ("y".to_owned(), 2.0));
    assert_eq!(top[2].0, "w");
    assert_eq!(top[3].0, "x");
    assert!(top[2].1.is_nan());
}

#[test]
fn means() {
    assert_eq!(mean([1u8, 2, 3, 4]), Some(2.5));
    assert_eq!(mean(vec![0.5f64, 1.5]), Some(1.0));
    assert_eq!(mean(Vec::<i32>::new()), None);
    assert_eq!(mean([i32::MAX, i32::MAX]), Some(f64::from(i32::MAX)));
}

#[test]
fn histograms() {
    let h = histogram(&["b", "a", "b", "c", "b"]);
    assert_eq!(
        h.into_iter().collect::<Vec<_>>(),
        [("a", 1), ("b", 3), ("c", 1)]
    );
    let words = vec![String::from("x"), String::from("x")];
    assert_eq!(histogram(&words)[&String::from("x")], 2);
}

#[test]
fn parsing() {
    assert_eq!(parse_all::<u16>(" 1 20  300 "), Ok(vec![1, 20, 300]));
    assert!(parse_all::<u8>("1 300 x").is_err());
    assert_eq!(parse_all::<f32>(""), Ok(vec![]));
}

#[test]
fn largest_items() {
    assert_eq!(largest(&[3, 9, 2, 9]), Some(&9));
    assert_eq!(largest(&[f64::NAN, 1.0, f64::NAN, 4.0, 2.0]), Some(&4.0));
    assert_eq!(largest::<f32>(&[f32::NAN]), None);
    assert_eq!(largest::<u8>(&[]), None);
    let words = ["pear", "apple", "zoo", "zoo"];
    let w = largest(&words).unwrap();
    assert!(std::ptr::eq(w, &words[2]));
}
