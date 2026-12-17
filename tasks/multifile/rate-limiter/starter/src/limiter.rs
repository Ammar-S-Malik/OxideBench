//! One bucket per key.

use std::collections::HashMap;

use crate::bucket::TokenBucket;
use crate::clock::Clock;

/// Limits each key to bursts of `capacity` requests, refilled at
/// `per_second`.
#[derive(Debug)]
pub struct RateLimiter<C: Clock> {
    clock: C,
    capacity: u64,
    per_second: u64,
    buckets: HashMap<String, TokenBucket>,
}

impl<C: Clock> RateLimiter<C> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        Self {
            clock,
            capacity,
            per_second,
            buckets: HashMap::new(),
        }
    }

    fn bucket(&mut self, key: &str) -> &mut TokenBucket {
        let now = self.clock.now_ms();
        let (capacity, per_second) = (self.capacity, self.per_second);
        self.buckets.entry(key.to_owned()).or_insert_with(|| {
            let mut b = TokenBucket::new(capacity, per_second, now);
            b.try_take(capacity, now);
            b
        })
    }

    /// Takes `n` tokens from `key`'s bucket if it has them. A key seen for
    /// the first time starts with a full bucket.
    pub fn try_acquire(&mut self, key: &str, n: u64) -> bool {
        let now = self.clock.now_ms();
        self.bucket(key).try_take(n, now)
    }

    /// Whole tokens `key` has right now.
    pub fn available(&mut self, key: &str) -> u64 {
        let now = self.clock.now_ms();
        self.bucket(key).available(now)
    }

    /// Milliseconds until `key` could acquire `n` tokens, rounded up.
    pub fn retry_after_ms(&mut self, key: &str, n: u64) -> Option<u64> {
        let now = self.clock.now_ms();
        self.bucket(key).wait_ms(n, now)
    }

    /// Number of keys seen so far.
    #[must_use]
    pub fn keys(&self) -> usize {
        self.buckets.len()
    }
}
