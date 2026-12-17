//! Small helpers written for the 2021 edition, now built with edition 2024.

use std::env;
use std::sync::{Mutex, PoisonError};

static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Records an event and returns how many have been recorded.
pub fn record(event: &str) -> usize {
    let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    events.push(event.to_owned());
    events.len()
}

/// Every event recorded so far, in order.
#[must_use]
pub fn events() -> Vec<String> {
    EVENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

unsafe extern "C" {
    safe fn abs(x: i32) -> i32;
}

/// Absolute value, computed by the C library.
#[must_use]
pub fn c_abs(x: i32) -> i32 {
    abs(x)
}

/// Doubles `x`. Exported unmangled so C code can call it as `oxb_double`.
#[unsafe(no_mangle)]
pub extern "C" fn oxb_double(x: i32) -> i32 {
    x.wrapping_mul(2)
}

/// Sets `APP_MODE` for this process.
pub fn set_mode(mode: &str) {
    // SAFETY: the tests and callers of this crate don't read or write the
    // environment from other threads at the same time.
    unsafe { env::set_var("APP_MODE", mode) };
}

/// The current `APP_MODE`, if set.
#[must_use]
pub fn mode() -> Option<String> {
    env::var("APP_MODE").ok()
}

/// Parses a value, or gives the type's default for an empty string.
pub fn parse_or_default<T: Default + std::str::FromStr>(s: &str) -> Result<T, String> {
    if s.is_empty() {
        return Ok(T::default());
    }
    s.parse().map_err(|_| format!("bad value: {s:?}"))
}

/// Checks that every item parses as the type's default would (here: a `u8`
/// where empty means 0), and returns how many there were.
pub fn check_all(items: &[&str]) -> Result<usize, String> {
    for s in items {
        parse_or_default::<u8>(s)?;
    }
    Ok(items.len())
}
