// OXIDEBENCH-CANARY-91f9bf8d03f5c4ae365f2dc85cb6f502
use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::{LazyLock, OnceLock};
use std::thread;

use lazy_globals::{CALLS, CONFIG, Config, UNITS, calls, config, convert, unit_names};

#[test]
fn statics_have_the_modern_types() {
    let _: &LazyLock<HashMap<&'static str, f64>> = &UNITS;
    let _: &OnceLock<Config> = &CONFIG;
    let _: &AtomicU64 = &CALLS;
}

#[test]
fn conversions_without_config() {
    assert!(config().is_none(), "this test binary never sets a config");
    let ft = convert(1.0, "m", "ft").unwrap();
    assert!((ft - 3.280_839_895).abs() < 1e-6);
    assert_eq!(convert(2.5, "km", "m"), Some(2500.0));
    assert_eq!(convert(-1.0, "m", "cm"), Some(-100.0));
    assert_eq!(convert(1.0, "m", "parsec"), None);
    assert_eq!(convert(1.0, "furlong", "m"), None);
}

#[test]
fn unit_table_is_shared() {
    assert_eq!(unit_names(), ["cm", "ft", "in", "km", "m", "mi"]);
    assert_eq!(UNITS.get("in"), Some(&0.0254));
    let a: *const HashMap<&str, f64> = &*UNITS;
    let b = thread::spawn(|| &*UNITS as *const HashMap<&str, f64> as usize)
        .join()
        .unwrap();
    assert_eq!(a as usize, b, "one table for the whole process");
}

#[test]
fn calls_are_counted_across_threads() {
    let before = calls();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..100 {
                    let _ = convert(1.0, "mi", "km");
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert!(calls() >= before + 800);
}
