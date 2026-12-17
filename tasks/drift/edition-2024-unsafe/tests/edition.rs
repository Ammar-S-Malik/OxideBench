// OXIDEBENCH-CANARY-5ea9a00fdf19b0b98cb124d25b5ab4f3
use edition_2024_unsafe::{
    c_abs, check_all, events, mode, oxb_double, parse_or_default, record, set_mode,
};

#[test]
fn records_events_in_order() {
    let before = events().len();
    let n = record("start");
    assert_eq!(n, before + 1);
    record("stop");
    let all = events();
    assert_eq!(&all[all.len() - 2..], ["start", "stop"]);
}

#[test]
fn records_from_many_threads() {
    let handles: Vec<_> = (0..8)
        .map(|i| std::thread::spawn(move || record(&format!("t{i}"))))
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let all = events();
    for i in 0..8 {
        assert!(all.contains(&format!("t{i}")));
    }
}

#[test]
fn c_library_abs() {
    assert_eq!(c_abs(-5), 5);
    assert_eq!(c_abs(7), 7);
}

#[test]
fn exported_function() {
    assert_eq!(oxb_double(21), 42);
    let f: extern "C" fn(i32) -> i32 = oxb_double;
    assert_eq!(f(-3), -6);
}

#[test]
fn mode_round_trip() {
    set_mode("fast");
    assert_eq!(mode().as_deref(), Some("fast"));
}

#[test]
fn parsing() {
    assert_eq!(parse_or_default::<u8>(""), Ok(0));
    assert_eq!(parse_or_default::<i32>("-4"), Ok(-4));
    assert_eq!(check_all(&["1", "", "255"]), Ok(3));
    assert_eq!(
        check_all(&["1", "256"]),
        Err("bad value: \"256\"".to_owned())
    );
    assert_eq!(check_all(&["x"]), Err("bad value: \"x\"".to_owned()));
    assert_eq!(check_all(&[]), Ok(0));
}
