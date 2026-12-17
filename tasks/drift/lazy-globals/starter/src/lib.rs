//! Unit conversion with process-wide state, written before `LazyLock` and
//! `OnceLock` existed.

use std::collections::HashMap;
use std::sync::Once;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub precision: u32,
    pub strict: bool,
}

static UNITS_INIT: Once = Once::new();
static mut UNITS: Option<HashMap<&'static str, f64>> = None;

static mut CONFIG: Option<Config> = None;

static mut CALLS: u64 = 0;

fn build_units() -> HashMap<&'static str, f64> {
    // Metres per unit.
    HashMap::from([
        ("m", 1.0),
        ("km", 1000.0),
        ("cm", 0.01),
        ("in", 0.0254),
        ("ft", 0.3048),
        ("mi", 1609.344),
    ])
}

fn units() -> &'static HashMap<&'static str, f64> {
    unsafe {
        UNITS_INIT.call_once(|| UNITS = Some(build_units()));
        UNITS.as_ref().unwrap()
    }
}

/// Sets the configuration once. Later calls give the value back.
pub fn set_config(config: Config) -> Result<(), Config> {
    unsafe {
        if CONFIG.is_some() {
            return Err(config);
        }
        CONFIG = Some(config);
    }
    Ok(())
}

/// The configuration, if it has been set.
pub fn config() -> Option<&'static Config> {
    unsafe { CONFIG.as_ref() }
}

/// Converts `value` from one unit to another. Unknown units give `None`.
/// With a configuration, the result is rounded to `precision` decimals; in
/// strict mode, negative values give `None`.
pub fn convert(value: f64, from: &str, to: &str) -> Option<f64> {
    unsafe {
        CALLS += 1;
    }
    let cfg = config();
    if cfg.is_some_and(|c| c.strict) && value < 0.0 {
        return None;
    }
    let metres = value * units().get(from)?;
    let out = metres / units().get(to)?;
    Some(match cfg {
        Some(c) => {
            let k = 10f64.powi(c.precision as i32);
            (out * k).round() / k
        }
        None => out,
    })
}

/// How many times `convert` has been called, from any thread.
pub fn calls() -> u64 {
    unsafe { CALLS }
}

/// Every known unit name, sorted.
pub fn unit_names() -> Vec<&'static str> {
    let mut names: Vec<_> = units().keys().copied().collect();
    names.sort_unstable();
    names
}
