// OXIDEBENCH-CANARY-d64e3241b5460296b3b594684420d9cf
use rate_limiter::{ManualClock, RateLimiter, TokenBucket};

#[test]
fn bucket_starts_full_and_caps() {
    let mut b = TokenBucket::new(5, 1, 0);
    assert_eq!(b.available(0), 5);
    assert_eq!(b.available(60_000), 5);
    assert!(b.try_take(5, 60_000));
    assert_eq!(b.available(60_000), 0);
}

#[test]
fn refill_keeps_fractions() {
    let mut b = TokenBucket::new(10, 2, 0);
    assert!(b.try_take(10, 0));
    assert_eq!(b.available(1_500), 3);
    assert_eq!(b.available(1_700), 3);
    assert_eq!(b.available(2_000), 4);
    let mut slow = TokenBucket::new(3, 3, 0);
    assert!(slow.try_take(3, 0));
    for t in 1..=333 {
        slow.refill(t);
    }
    assert_eq!(slow.available(334), 1);
}

#[test]
fn refused_take_costs_nothing() {
    let mut b = TokenBucket::new(4, 1, 0);
    assert!(b.try_take(3, 0));
    assert!(!b.try_take(2, 0));
    assert_eq!(b.available(0), 1);
    assert!(b.try_take(1, 0));
}

#[test]
fn time_going_backwards() {
    let mut b = TokenBucket::new(4, 1, 10_000);
    assert!(b.try_take(4, 10_000));
    assert_eq!(b.available(5_000), 0);
    assert_eq!(b.available(11_000), 1);
}

#[test]
fn wait_rounds_up() {
    let mut b = TokenBucket::new(5, 3, 0);
    assert!(b.try_take(5, 0));
    assert_eq!(b.wait_ms(1, 0), Some(334));
    assert_eq!(b.available(333), 0);
    assert_eq!(b.available(334), 1);
    assert_eq!(b.wait_ms(1, 334), Some(0));
    assert_eq!(b.wait_ms(6, 334), None);
    let mut never = TokenBucket::new(2, 0, 0);
    assert!(never.try_take(2, 0));
    assert_eq!(never.wait_ms(1, 0), None);
}

#[test]
fn limiter_per_key() {
    let clock = ManualClock::new(1_000);
    let mut l = RateLimiter::new(&clock, 3, 1);
    assert!(l.try_acquire("ana", 1));
    assert!(l.try_acquire("ana", 2));
    assert!(!l.try_acquire("ana", 1));
    assert!(l.try_acquire("bo", 3));
    assert_eq!(l.keys(), 2);
    assert_eq!(l.retry_after_ms("ana", 2), Some(2_000));
    clock.advance(1_000);
    assert_eq!(l.available("ana"), 1);
    assert_eq!(l.available("cy"), 3);
    clock.advance(10_000);
    assert_eq!(l.available("ana"), 3);
    assert!(!l.try_acquire("ana", 4));
    assert_eq!(l.available("ana"), 3);
}
