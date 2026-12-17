// OXIDEBENCH-CANARY-414ad4226ce138670ef4b7e8b13c17ca
use typed_units::{Area, Feet, Kilometers, Length, Meters, Unit};

/// A unit with no derives at all.
struct Furlong;

impl Unit for Furlong {
    const SYMBOL: &'static str = "fur";
    const METERS: f64 = 201.168;
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn needs_traits<
    T: Copy + Clone + std::fmt::Debug + std::fmt::Display + PartialEq + PartialOrd + Default,
>() {
}
fn area_traits<T: Copy + Clone + std::fmt::Debug + std::fmt::Display + PartialEq>() {}

#[test]
fn traits_without_bounds_on_the_unit() {
    needs_traits::<Length<Furlong>>();
    needs_traits::<Length<Meters>>();
    area_traits::<Area<Furlong>>();
    let a = Length::<Furlong>::new(1.0);
    let b = a;
    assert_eq!(a, b);
    assert_eq!(Length::<Furlong>::default().value(), 0.0);
}

#[test]
fn arithmetic() {
    let mut x = Length::<Meters>::new(3.0);
    let y = Length::<Meters>::new(1.5);
    assert_eq!((x + y).value(), 4.5);
    assert_eq!((x - y).value(), 1.5);
    assert_eq!((-x).value(), -3.0);
    assert_eq!((x * 2.0).value(), 6.0);
    assert_eq!((x / 4.0).value(), 0.75);
    x += y;
    assert_eq!(x.value(), 4.5);
    x -= y * 3.0;
    assert_eq!(x.value(), 0.0);
    assert!(y < Length::new(2.0));
    let total: Length<Meters> = [1.0, 2.0, 3.5].into_iter().map(Length::new).sum();
    assert_eq!(total.value(), 6.5);
}

#[test]
fn conversions() {
    let k = Length::<Kilometers>::new(1.5);
    assert!(close(k.to::<Meters>().value(), 1500.0));
    let f = Length::<Feet>::new(10.0);
    assert!(close(f.to::<Meters>().value(), 3.048));
    let fur = Length::<Meters>::new(201.168).to::<Furlong>();
    assert!(close(fur.value(), 1.0));
    assert!(close(k.to::<Feet>().to::<Kilometers>().value(), 1.5));
}

#[test]
fn areas() {
    let w = Length::<Meters>::new(2.0);
    let h = Length::<Meters>::new(3.0);
    let a: Area<Meters> = w * h;
    assert_eq!(a.value(), 6.0);
    assert_eq!((a + a).value(), 12.0);
    assert!(close(
        Length::<Kilometers>::new(1.0)
            .mul_self()
            .to::<Meters>()
            .value(),
        1_000_000.0
    ));
    assert!(close(
        (Length::<Feet>::new(1.0) * Length::new(1.0))
            .to::<Meters>()
            .value(),
        0.092_903_04
    ));
}

trait MulSelf {
    type Out;
    fn mul_self(self) -> Self::Out;
}

impl<U: Unit> MulSelf for Length<U> {
    type Out = Area<U>;
    fn mul_self(self) -> Area<U> {
        self * self
    }
}

#[test]
fn display_and_debug() {
    assert_eq!(Length::<Kilometers>::new(2.5).to_string(), "2.5 km");
    assert_eq!(format!("{:?}", Length::<Furlong>::new(3.0)), "3 fur");
    assert_eq!(
        (Length::<Meters>::new(2.0) * Length::new(3.0)).to_string(),
        "6 m^2"
    );
    assert_eq!(
        format!("{:?}", Length::<Feet>::new(1.0) * Length::new(2.0)),
        "2 ft^2"
    );
}

#[test]
fn const_new() {
    const MARATHON: Length<Kilometers> = Length::new(42.195);
    assert_eq!(MARATHON.value(), 42.195);
}
