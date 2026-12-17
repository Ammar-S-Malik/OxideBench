//! A single token bucket.

/// Tokens are counted in thousandths so partial refills aren't lost.
const MILLI: u64 = 1000;

/// Holds up to `capacity` tokens and refills `per_second` tokens each
/// second, continuously (a third of a second refills a third as many).
#[derive(Debug, Clone)]
pub struct TokenBucket {
    capacity: u64,
    per_second: u64,
    milli_tokens: u64,
    last_ms: u64,
}

impl TokenBucket {
    /// A full bucket, as of `now_ms`.
    #[must_use]
    pub fn new(capacity: u64, per_second: u64, now_ms: u64) -> Self {
        Self {
            capacity,
            per_second,
            milli_tokens: capacity * MILLI,
            last_ms: now_ms,
        }
    }

    /// Adds the tokens earned since the last refill, never above capacity.
    /// Time going backwards adds nothing.
    pub fn refill(&mut self, now_ms: u64) {
        let elapsed = now_ms.saturating_sub(self.last_ms);
        self.last_ms = self.last_ms.max(now_ms);
        let earned = elapsed.saturating_mul(self.per_second);
        self.milli_tokens = (self.milli_tokens + earned).min(self.capacity * MILLI);
    }

    /// Whole tokens available right now (after refilling).
    pub fn available(&mut self, now_ms: u64) -> u64 {
        self.refill(now_ms);
        self.milli_tokens / MILLI
    }

    /// Takes `n` tokens if there are that many; otherwise takes nothing.
    pub fn try_take(&mut self, n: u64, now_ms: u64) -> bool {
        self.refill(now_ms);
        if self.milli_tokens >= n * MILLI {
            self.milli_tokens -= n * MILLI;
            true
        } else {
            false
        }
    }

    /// Milliseconds until `n` tokens are available, rounded up; 0 if they
    /// already are. `None` if `n` is more than the capacity or nothing
    /// refills.
    pub fn wait_ms(&mut self, n: u64, now_ms: u64) -> Option<u64> {
        self.refill(now_ms);
        let need = (n * MILLI).saturating_sub(self.milli_tokens);
        if need == 0 {
            return Some(0);
        }
        if n > self.capacity || self.per_second == 0 {
            return None;
        }
        Some(need.div_ceil(self.per_second))
    }
}
