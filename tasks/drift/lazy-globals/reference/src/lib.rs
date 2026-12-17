//! Unit conversion with process-wide state.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, OnceLock};

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub precision: u32,
    pub strict: bool,
}

/// Metres per unit.
pub static UNITS: LazyLock<HashMap<&'static str, f64>> = LazyLock::new(|| {
    HashMap::from([
        ("m", 1.0),
        ("km", 1000.0),
        ("cm", 0.01),
        ("in", 0.0254),
        ("ft", 0.3048),
        ("mi", 1609.344),
    ])
});

pub static CONFIG: OnceLock<Config> = OnceLock::new();

pub static CALLS: AtomicU64 = AtomicU64::new(0);

/// Sets the configuration once. Later calls give the value back.
///
/// # Errors
/// If the configuration was already set.
pub fn set_config(config: Config) -> Result<(), Config> {
    CONFIG.set(config)
}

/// The configuration, if it has been set.
pub fn config() -> Option<&'static Config> {
    CONFIG.get()
}

/// Converts `value` from one unit to another. Unknown units give `None`.
/// With a configuration, the result is rounded to `precision` decimals; in
/// strict mode, negative values give `None`.
pub fn convert(value: f64, from: &str, to: &str) -> Option<f64> {
    CALLS.fetch_add(1, Ordering::Relaxed);
    let cfg = config();
    if cfg.is_some_and(|c| c.strict) && value < 0.0 {
        return None;
    }
    let metres = value * UNITS.get(from)?;
    let out = metres / UNITS.get(to)?;
    Some(match cfg {
        Some(c) => {
            let k = 10f64.powi(i32::try_from(c.precision).unwrap_or(i32::MAX));
            (out * k).round() / k
        }
        None => out,
    })
}

/// How many times `convert` has been called, from any thread.
pub fn calls() -> u64 {
    CALLS.load(Ordering::Relaxed)
}

/// Every known unit name, sorted.
pub fn unit_names() -> Vec<&'static str> {
    let mut names: Vec<_> = UNITS.keys().copied().collect();
    names.sort_unstable();
    names
}
