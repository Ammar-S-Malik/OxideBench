// OXIDEBENCH-CANARY-48671f076a66991da5a77a2ade2a8464
mod length {
    units_macro::units! {
        quantity Length {
            Meter: "m" = 1.0,
            Kilometer: "km" = 1000.0,
            Foot: "ft" = 0.3048,
            Mile: "mi" = 1609.344,
        }
        quantity Time {
            Second: "s" = 1.0,
            Minute: "min" = 60.0,
        }
    }
}

mod single {
    units_macro::units! {
        quantity Mass { Gram: "g" = 1.0 }
    }
}

mod none {
    units_macro::units! {}
}

use length::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn units_are_distinct_types() {
    let m = Meter(1500.0);
    let k: Kilometer = m.into();
    assert!(close(k.0, 1.5));
    let back: Meter = Kilometer(2.0).into();
    assert!(close(back.0, 2000.0));
    let f = Foot::from(Mile(1.0));
    assert!(close(f.0, 5280.0));
    let mi = Mile::from(Foot(5280.0));
    assert!(close(mi.0, 1.0));
    let mut all_pairs = 0;
    let _: Meter = Foot(1.0).into();
    all_pairs += 1;
    let _: Foot = Kilometer(1.0).into();
    all_pairs += 1;
    let _: Kilometer = Mile(1.0).into();
    all_pairs += 1;
    let _: Mile = Meter(1.0).into();
    all_pairs += 1;
    assert_eq!(all_pairs, 4);
    let s: Second = Minute(2.0).into();
    assert!(close(s.0, 120.0));
}

#[test]
fn arithmetic_and_display() {
    assert_eq!(Meter(2.0) + Meter(3.5), Meter(5.5));
    assert_eq!(Second(10.0) - Second(4.0), Second(6.0));
    assert_eq!(Kilometer(1.5) * 2.0, Kilometer(3.0));
    assert!(Foot(1.0) < Foot(2.0));
    assert_eq!(Kilometer(2.5).to_string(), "2.5 km");
    assert_eq!(Minute(3.0).to_string(), "3 min");
    assert_eq!(format!("{:?}", Meter(1.0)), "Meter(1.0)");
    assert!(close(Mile(2.0).to_base(), 3218.688));
}

#[test]
fn constants() {
    assert_eq!(Foot::SYMBOL, "ft");
    assert!(close(Mile::FACTOR, 1609.344));
    assert_eq!(Length::SYMBOLS, &["m", "km", "ft", "mi"]);
    assert_eq!(Time::SYMBOLS, &["s", "min"]);
    assert_eq!(single::Mass::SYMBOLS, &["g"]);
    assert_eq!(single::Gram(3.0) + single::Gram(1.0), single::Gram(4.0));
    assert_eq!(single::Gram::SYMBOL, "g");
}

#[test]
fn parsing() {
    assert_eq!(Length::parse("3 km"), Some(3000.0));
    assert_eq!(Length::parse("  2.5    m "), Some(2.5));
    assert!(close(Length::parse("10 ft").unwrap(), 3.048));
    assert_eq!(Time::parse("1.5 min"), Some(90.0));
    assert_eq!(Length::parse("3 min"), None, "unit from another quantity");
    assert_eq!(Length::parse("km 3"), None);
    assert_eq!(Length::parse("3"), None);
    assert_eq!(Length::parse("3 km extra"), None);
    assert_eq!(Length::parse("three km"), None);
    assert_eq!(single::Mass::parse("-4 g"), Some(-4.0));
}
