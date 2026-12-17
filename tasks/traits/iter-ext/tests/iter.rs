// OXIDEBENCH-CANARY-f019100a4568e7dfb8d3c0e40820511a
use std::iter::FusedIterator;

use iter_ext::IterExt;

fn exact<T: ExactSizeIterator>(_: &T) {}
fn fused<T: FusedIterator>(_: &T) {}
fn cloneable<T: Clone>(_: &T) {}

#[test]
fn chunks_forward() {
    let v: Vec<Vec<i32>> = (1..=7).chunked(3).collect();
    assert_eq!(v, [vec![1, 2, 3], vec![4, 5, 6], vec![7]]);
    let even: Vec<Vec<i32>> = (1..=4).chunked(2).collect();
    assert_eq!(even, [vec![1, 2], vec![3, 4]]);
    assert_eq!(std::iter::empty::<u8>().chunked(2).next(), None);
    let words = ["a", "b", "c"].into_iter().filter(|_| true).chunked(5);
    assert_eq!(words.size_hint(), (0, Some(1)));
}

#[test]
#[should_panic]
fn chunk_size_zero_panics() {
    let _ = (1..3).chunked(0);
}

#[test]
fn chunks_exact_size() {
    let c = (0..10).chunked(4);
    exact(&c);
    assert_eq!(c.len(), 3);
    assert_eq!(c.size_hint(), (3, Some(3)));
}

#[test]
fn chunks_backward_keep_their_shape() {
    let back: Vec<Vec<i32>> = (1..8).chunked(3).rev().collect();
    assert_eq!(back, [vec![7], vec![4, 5, 6], vec![1, 2, 3]]);
    let mut c = (1..9).chunked(3);
    assert_eq!(c.next(), Some(vec![1, 2, 3]));
    assert_eq!(c.next_back(), Some(vec![7, 8]));
    assert_eq!(c.next_back(), Some(vec![4, 5, 6]));
    assert_eq!(c.next(), None);
    assert_eq!(c.next_back(), None);
    let mut d = (1..7).chunked(2);
    assert_eq!(d.next_back(), Some(vec![5, 6]));
    assert_eq!(d.len(), 2);
}

#[test]
fn interleaving() {
    let v: Vec<i32> = [1, 3, 5].into_iter().interleave([2, 4]).collect();
    assert_eq!(v, [1, 2, 3, 4, 5]);
    let w: Vec<i32> = [1].into_iter().interleave(vec![2, 4, 6, 8]).collect();
    assert_eq!(w, [1, 2, 4, 6, 8]);
    let e: Vec<i32> = std::iter::empty().interleave([9, 8]).collect();
    assert_eq!(e, [9, 8]);
    let it = (0..3).interleave(10..15);
    assert_eq!(it.size_hint(), (8, Some(8)));
    let unbounded = (0..).interleave(0..2);
    assert_eq!(unbounded.size_hint(), (usize::MAX, None));
}

/// Yields `Some`, then `None`, then `Some` again: not fused.
struct Flaky(u32);

impl Iterator for Flaky {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.0 += 1;
        if self.0 == 2 { None } else { Some(self.0) }
    }
}

#[test]
fn interleave_is_fused() {
    let mut it = Flaky(0).interleave(Flaky(10));
    fused(&it);
    let mut seen = Vec::new();
    for _ in 0..20 {
        match it.next() {
            Some(x) => seen.push(x),
            None => break,
        }
    }
    assert_eq!(
        seen,
        [
            1, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29
        ]
    );
    let mut short = [1].into_iter().interleave([2]);
    assert_eq!(short.next(), Some(1));
    assert_eq!(short.next(), Some(2));
    assert_eq!(short.next(), None);
    assert_eq!(short.next(), None);
}

#[test]
fn dedup_consecutive_keys() {
    let words = [
        "apple",
        "avocado",
        "banana",
        "blueberry",
        "apricot",
        "cherry",
    ];
    let firsts: Vec<&str> = words
        .into_iter()
        .dedup_by_key(|w| w.as_bytes()[0])
        .collect();
    assert_eq!(firsts, ["apple", "banana", "apricot", "cherry"]);
    let nums: Vec<i32> = [1, 1, 2, 2, 2, 1]
        .into_iter()
        .dedup_by_key(|x| *x)
        .collect();
    assert_eq!(nums, [1, 2, 1]);
    let d = (0..10).dedup_by_key(|x| x / 3);
    assert_eq!(d.size_hint(), (1, Some(10)));
    assert_eq!(d.count(), 4);
    assert_eq!(
        std::iter::empty::<u8>().dedup_by_key(|x| *x).size_hint(),
        (0, Some(0))
    );
}

#[test]
fn adapters_are_clone() {
    let c = (0..5).chunked(2);
    cloneable(&c);
    let i = (0..2).interleave(5..7);
    cloneable(&i);
    let key = |x: &i32| *x / 2;
    let d = (0..6).dedup_by_key(key);
    cloneable(&d);
    let mut d2 = d.clone();
    assert_eq!(d2.next(), Some(0));
    assert_eq!(d.count(), 3);
}

#[test]
fn works_on_any_iterator() {
    let s = "a-b-c"
        .split('-')
        .interleave(["1", "2"])
        .collect::<String>();
    assert_eq!(s, "a1b2c");
}
