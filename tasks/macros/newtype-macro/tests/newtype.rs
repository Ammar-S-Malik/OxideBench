// OXIDEBENCH-CANARY-bdd001f6a5441cb0b9deb06bf9a5d60a
use newtype_macro::newtype;

newtype! {
    /// Distance in metres.
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
    pub struct Meters(pub f64): Add, Sub, Neg, Mul<f64>, Div<f64>, Display("{:.1} m"), From, FromStr, Sum;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    struct Count(u32): Add, Mul, Div, Display, From, Deref, Sum,;

    #[derive(Debug, Clone, PartialEq)]
    pub(crate) struct Name(String): Deref, AsRef, Display("<{}>"), From, FromStr;

    #[derive(Debug, PartialEq)]
    struct Plain(i8);
}

mod inner {
    use newtype_macro::newtype;
    newtype! {
        #[derive(Debug)]
        pub struct Id(pub u64): Display;
    }
}

#[test]
fn arithmetic() {
    let a = Meters(1.5) + Meters(2.0);
    assert_eq!(a, Meters(3.5));
    assert_eq!(a - Meters(0.5), Meters(3.0));
    assert_eq!(-a, Meters(-3.5));
    assert_eq!(a * 2.0, Meters(7.0));
    assert_eq!(a / 2.0, Meters(1.75));
    let mut m = Meters::default();
    m += Meters(1.0);
    m -= Meters(0.25);
    assert_eq!(m, Meters(0.75));
    assert_eq!(Count(6) * Count(7), Count(42));
    assert_eq!(Count(7) / Count(2), Count(3));
    let mut c = Count(1);
    c += Count(2);
    assert_eq!(c, Count(3));
}

#[test]
fn formatting_and_parsing() {
    assert_eq!(Meters(2.25).to_string(), "2.2 m");
    assert_eq!(format!("{}", Count(9)), "9");
    assert_eq!(
        format!("{:>4}", Count(9)),
        "   9",
        "plain Display forwards flags"
    );
    assert_eq!(Name("ann".into()).to_string(), "<ann>");
    assert_eq!("4.5".parse::<Meters>(), Ok(Meters(4.5)));
    assert!("four".parse::<Meters>().is_err());
    let _: std::num::ParseFloatError = "x".parse::<Meters>().unwrap_err();
    assert_eq!("bob".parse::<Name>(), Ok(Name("bob".into())));
    assert_eq!(inner::Id(7).to_string(), "7");
}

#[test]
fn conversions_and_deref() {
    let m: Meters = 3.0.into();
    let back: f64 = m.into();
    assert_eq!(back, 3.0);
    let n = Name::from(String::from("carol"));
    assert_eq!(n.len(), 5, "Deref gives String's methods");
    assert!(n.starts_with("car"));
    let s: &String = n.as_ref();
    assert_eq!(s, "carol");
    let raw: String = n.into();
    assert_eq!(raw, "carol");
    let c = Count::from(5);
    assert_eq!(*c + 1, 6);
    assert_eq!(u32::from(c), 5);
}

#[test]
fn sums() {
    let total: Meters = [Meters(1.0), Meters(2.5), Meters(0.5)].into_iter().sum();
    assert_eq!(total, Meters(4.0));
    let none: Count = std::iter::empty().sum();
    assert_eq!(none, Count(0));
}

#[test]
fn bare_newtypes_get_nothing_extra() {
    assert_eq!(Plain(3), Plain(3));
    assert_eq!(Plain(-1).0, -1);
}
