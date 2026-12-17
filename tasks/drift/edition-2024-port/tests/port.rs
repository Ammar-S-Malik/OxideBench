// OXIDEBENCH-CANARY-daff1dabb0f23c9879b19841de660749
use edition_2024_port::{Rng, describe, drain_total, total_score, word_lengths};

#[test]
fn word_lengths_does_not_keep_the_vector_borrowed() {
    let mut words = vec!["ferris".to_string(), "crab".to_string()];
    let lens = word_lengths(&words);
    words.clear();
    words.push("x".to_string());
    assert_eq!(lens.collect::<Vec<_>>(), [6, 4]);
    assert_eq!(words, ["x"]);
}

#[test]
fn drain_total_sums_and_empties() {
    let mut words = vec!["ab".to_string(), "cde".to_string(), String::new()];
    assert_eq!(drain_total(&mut words), 5);
    assert!(words.is_empty());
    let mut none: Vec<String> = Vec::new();
    assert_eq!(drain_total(&mut none), 0);
}

#[test]
fn rng_sequence_is_unchanged() {
    let mut r = Rng::new(42);
    let v: Vec<u64> = (0..3).map(|_| r.r#gen()).collect();
    assert_eq!(
        v,
        [
            6_255_019_084_209_693_600,
            14_430_073_426_741_505_498,
            14_575_455_857_230_217_846
        ]
    );
}

#[test]
fn zero_seed_is_replaced() {
    let mut a = Rng::new(0);
    let mut b = Rng::new(0x9E37_79B9_7F4A_7C15);
    assert_eq!(a.r#gen(), 973_819_730_272_012_410);
    assert_eq!(b.r#gen(), 973_819_730_272_012_410);
}

#[test]
fn below_stays_in_range() {
    let mut r = Rng::new(7);
    for n in 1..50 {
        assert!(r.below(n) < n);
    }
    let mut a = Rng::new(9);
    let mut b = Rng::new(9);
    assert_eq!(a.below(1000), b.r#gen() % 1000);
}

#[test]
fn total_score_sums_without_overflow() {
    assert_eq!(
        total_score(vec![1, 2, u32::MAX].into_boxed_slice()),
        3 + u64::from(u32::MAX)
    );
    assert_eq!(total_score(Vec::new().into_boxed_slice()), 0);
}

#[test]
fn describe_wildcard() {
    assert_eq!(describe!(_), "wildcard");
}

#[test]
fn describe_const_block() {
    assert_eq!(describe!(const { 1 + 1 }), "const block");
}

#[test]
fn describe_expressions() {
    assert_eq!(describe!(1 + 2), "expression");
    assert_eq!(describe!(vec![1, 2]), "expression");
    assert_eq!(describe!({ 5 }), "expression");
}
