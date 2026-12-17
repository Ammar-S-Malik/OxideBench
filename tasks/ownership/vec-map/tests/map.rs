// OXIDEBENCH-CANARY-c0d9958701661a029267fe0e9d35d9dc
use std::cell::Cell;

use vec_map::VecMap;

/// A key that can't be cloned and counts comparisons.
#[derive(Debug, PartialEq, Eq)]
struct Key(&'static str);

fn sample() -> VecMap<Key, String> {
    let mut m = VecMap::new();
    m.insert(Key("a"), "apple".to_owned());
    m.insert(Key("b"), "banana".to_owned());
    m.insert(Key("c"), "cherry".to_owned());
    m
}

#[test]
fn insert_get_and_replace() {
    let mut m = sample();
    assert_eq!(m.len(), 3);
    assert_eq!(
        m.insert(Key("b"), "blueberry".into()),
        Some("banana".into())
    );
    assert_eq!(m.len(), 3);
    assert_eq!(m.get(&Key("b")).map(String::as_str), Some("blueberry"));
    m.get_mut(&Key("a")).unwrap().push('!');
    assert_eq!(m.get(&Key("a")).unwrap(), "apple!");
    assert!(m.get(&Key("z")).is_none());
    let keys: Vec<&str> = m.iter_mut().map(|(k, _)| k.0).collect();
    assert_eq!(keys, ["a", "b", "c"]);
}

#[test]
fn get_or_insert_with_calls_f_only_when_missing() {
    let mut m = sample();
    let calls = Cell::new(0);
    let v = m.get_or_insert_with(Key("a"), || {
        calls.set(calls.get() + 1);
        String::new()
    });
    v.push_str("-pie");
    assert_eq!(calls.get(), 0);
    let v = m.get_or_insert_with(Key("d"), || {
        calls.set(calls.get() + 1);
        "date".to_owned()
    });
    v.make_ascii_uppercase();
    assert_eq!(calls.get(), 1);
    assert_eq!(m.get(&Key("a")).unwrap(), "apple-pie");
    assert_eq!(m.get(&Key("d")).unwrap(), "DATE");
    assert_eq!(m.len(), 4);
}

#[test]
fn find_or_insert_takes_the_first_match() {
    let mut m: VecMap<u32, Vec<u32>> = VecMap::new();
    m.insert(4, vec![]);
    m.insert(6, vec![]);
    m.find_or_insert(|k| k % 2 == 0, 100, vec![9]).push(1);
    assert_eq!(m.get(&4), Some(&vec![1]));
    m.find_or_insert(|k| *k > 50, 7, vec![9]).push(2);
    assert_eq!(m.get(&7), Some(&vec![9, 2]));
    assert_eq!(m.len(), 3);
}

#[test]
fn two_mut() {
    let mut m = sample();
    {
        let (c, a) = m.get_two_mut(&Key("c"), &Key("a")).unwrap();
        std::mem::swap(c, a);
    }
    assert_eq!(m.get(&Key("a")).unwrap(), "cherry");
    assert_eq!(m.get(&Key("c")).unwrap(), "apple");
    let (x, y) = m.get_two_mut(&Key("a"), &Key("b")).unwrap();
    x.push('1');
    y.push('2');
    assert_eq!(m.get(&Key("a")).unwrap(), "cherry1");
    assert_eq!(m.get(&Key("b")).unwrap(), "banana2");
    assert!(m.get_two_mut(&Key("a"), &Key("a")).is_none());
    assert!(m.get_two_mut(&Key("a"), &Key("q")).is_none());
}

#[test]
fn longest() {
    let mut m = sample();
    m.longest_mut().unwrap().insert(0, '*');
    assert_eq!(m.get(&Key("b")).unwrap(), "*banana");
    let mut wide: VecMap<u8, &str> = VecMap::new();
    wide.insert(1, "ééé");
    wide.insert(2, "abcd");
    assert_eq!(*wide.longest_mut().unwrap(), "abcd");
    let mut empty: VecMap<u8, String> = VecMap::new();
    assert!(empty.longest_mut().is_none());
}

#[test]
fn remove_where_can_edit_kept_values() {
    let mut m: VecMap<u32, u32> = VecMap::new();
    for i in 1..=6 {
        m.insert(i, i * 10);
    }
    let removed = m.remove_where(|k, v| {
        *v += 1;
        k % 3 == 0
    });
    assert_eq!(removed, [(3, 31), (6, 61)]);
    let rest: Vec<(u32, u32)> = m.iter_mut().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(rest, [(1, 11), (2, 21), (4, 41), (5, 51)]);
}

#[test]
fn values_can_be_edited_through_iter_mut() {
    let mut m = sample();
    for (k, v) in m.iter_mut() {
        if k.0 != "b" {
            v.truncate(1);
        }
    }
    assert_eq!(m.get(&Key("c")).unwrap(), "c");
    assert_eq!(m.get(&Key("b")).unwrap(), "banana");
}
