// OXIDEBENCH-CANARY-91f9bf8d03f5c4ae365f2dc85cb6f502
use std::thread;

use lazy_globals::{Config, config, convert, set_config};

#[test]
fn config_is_set_once_and_applies_everywhere() {
    assert!(config().is_none());
    let raw = convert(1.0, "in", "cm").unwrap();
    assert!((raw - 2.54).abs() < 1e-9);

    let first = Config {
        precision: 1,
        strict: true,
    };
    assert_eq!(set_config(first.clone()), Ok(()));
    let second = Config {
        precision: 5,
        strict: false,
    };
    assert_eq!(set_config(second.clone()), Err(second));
    assert_eq!(config(), Some(&first));

    assert_eq!(convert(1.0, "in", "cm"), Some(2.5));
    assert_eq!(convert(-1.0, "m", "cm"), None, "strict mode");
    let from_thread = thread::spawn(|| convert(1.0, "mi", "km")).join().unwrap();
    assert_eq!(from_thread, Some(1.6));
    let r: &'static Config = config().unwrap();
    assert_eq!(r.precision, 1);
}
