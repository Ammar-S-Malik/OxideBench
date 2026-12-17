// OXIDEBENCH-CANARY-982cb68a5496c165c0cda86c5ca5b352
use std::collections::HashMap;
use std::slice::GetDisjointMutError;

use disjoint_mut::{
    Job, drain_negative, merge_scores, pairs, rotate_three, take_expired, transfer, word_checksum,
};

#[test]
fn transfer_moves_money() {
    let mut b = vec![100, 50, 0];
    assert_eq!(transfer(&mut b, 0, 2, 30), Ok(()));
    assert_eq!(transfer(&mut b, 1, 0, 50), Ok(()));
    assert_eq!(b, [120, 0, 30]);
}

#[test]
fn transfer_errors_change_nothing() {
    let mut b = vec![10, 20];
    assert_eq!(
        transfer(&mut b, 1, 1, 5),
        Err(GetDisjointMutError::OverlappingIndices)
    );
    assert_eq!(
        transfer(&mut b, 0, 2, 5),
        Err(GetDisjointMutError::IndexOutOfBounds)
    );
    assert_eq!(b, [10, 20]);
}

#[test]
fn rotate_three_entries() {
    let mut v: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
    assert_eq!(rotate_three(&mut v, [0, 1, 3]), Ok(()));
    assert_eq!(v, ["d", "a", "c", "b"]);
    assert_eq!(
        rotate_three(&mut v, [2, 0, 2]),
        Err(GetDisjointMutError::OverlappingIndices)
    );
    assert_eq!(
        rotate_three(&mut v, [0, 1, 9]),
        Err(GetDisjointMutError::IndexOutOfBounds)
    );
    assert_eq!(v, ["d", "a", "c", "b"]);
}

#[test]
fn merge_scores_by_name() {
    let mut s: HashMap<String, u32> = [("ann", 5), ("bob", 7)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    assert!(merge_scores(&mut s, "ann", "bob"));
    assert_eq!((s["ann"], s["bob"]), (0, 12));
    assert!(!merge_scores(&mut s, "bob", "bob"));
    assert!(!merge_scores(&mut s, "bob", "cid"));
    assert!(!merge_scores(&mut s, "cid", "ann"));
    assert_eq!((s["ann"], s["bob"]), (0, 12));
}

#[test]
fn pairs_view_without_copying() {
    let bytes = [1u8, 2, 3, 4, 5];
    let p: &[[u8; 2]] = pairs(&bytes);
    assert_eq!(p, &[[1, 2], [3, 4]]);
    assert_eq!(
        p.as_ptr().cast::<u8>(),
        bytes.as_ptr(),
        "must borrow, not copy"
    );
    assert!(pairs(&[9]).is_empty());
}

#[test]
fn checksum_of_words() {
    let bytes = [1u8, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 7, 8];
    let (sum, rest) = word_checksum(&bytes);
    assert_eq!(sum, 0, "1 + u32::MAX wraps to 0");
    assert_eq!(rest, &[7, 8]);
    assert_eq!(rest.as_ptr(), bytes[8..].as_ptr());
    assert_eq!(word_checksum(&[2, 1, 0, 0]), (258, &[][..]));
}

fn jobs() -> Vec<Job> {
    [("a", 5), ("b", 20), ("c", 1), ("d", 9), ("e", 30)]
        .into_iter()
        .map(|(n, d)| Job {
            name: n.to_string(),
            deadline: d,
        })
        .collect()
}

#[test]
fn take_expired_removes_in_order() {
    let mut j = jobs();
    let gone: Vec<String> = take_expired(&mut j, 10).map(|j| j.name).collect();
    assert_eq!(gone, ["a", "c", "d"]);
    let left: Vec<&str> = j.iter().map(|j| j.name.as_str()).collect();
    assert_eq!(left, ["b", "e"]);
}

#[test]
fn take_expired_is_lazy() {
    let mut j = jobs();
    let first = take_expired(&mut j, 10).next().unwrap();
    assert_eq!(first.name, "a");
    let left: Vec<&str> = j.iter().map(|j| j.name.as_str()).collect();
    assert_eq!(left, ["b", "c", "d", "e"], "unvisited jobs stay");
    assert_eq!(take_expired(&mut j, 0).count(), 0);
    assert_eq!(j.len(), 4);
}

#[test]
fn drain_negative_entries() {
    let mut m: HashMap<String, i64> = [("x", -1), ("y", 2), ("a", -5), ("z", 0)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    assert_eq!(
        drain_negative(&mut m),
        [("a".to_string(), -5), ("x".to_string(), -1)]
    );
    let mut keys: Vec<&String> = m.keys().collect();
    keys.sort();
    assert_eq!(keys, ["y", "z"]);
    assert!(drain_negative(&mut m).is_empty());
}
