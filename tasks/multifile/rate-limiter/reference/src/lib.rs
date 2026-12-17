//! Token-bucket rate limiting per key, with an injectable clock.

pub mod bucket;
pub mod clock;
pub mod limiter;

pub use bucket::TokenBucket;
pub use clock::{Clock, ManualClock};
pub use limiter::RateLimiter;
