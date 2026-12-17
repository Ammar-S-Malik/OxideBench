// OXIDEBENCH-CANARY-25bc16cbc2ff16b743555f4f74447624
use std::fmt;

use enum_dispatch::enum_dispatch;

pub trait Shape {
    fn area(&self) -> f64;
    fn scale(&mut self, k: f64);
    fn describe(&self, prefix: &str, precise: bool) -> String;
    fn touch(&self);
}

#[derive(Debug, Clone, PartialEq)]
pub struct Circle {
    r: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Square {
    side: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.r * self.r
    }
    fn scale(&mut self, k: f64) {
        self.r *= k;
    }
    fn describe(&self, prefix: &str, precise: bool) -> String {
        if precise {
            format!("{prefix}circle r={}", self.r)
        } else {
            format!("{prefix}circle")
        }
    }
    fn touch(&self) {}
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn scale(&mut self, k: f64) {
        self.side *= k;
    }
    fn describe(&self, prefix: &str, _precise: bool) -> String {
        format!("{prefix}square")
    }
    fn touch(&self) {}
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
    fn scale(&mut self, k: f64) {
        self.0 *= k;
        self.1 *= k;
    }
    fn describe(&self, prefix: &str, _precise: bool) -> String {
        format!("{prefix}rect")
    }
    fn touch(&self) {}
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(o {})", self.r)
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[] {}", self.side)
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}x{}]", self.0, self.1)
    }
}

mod counter {
    pub trait Counter {
        fn bump(&mut self, by: u32) -> u32;
    }
}

impl counter::Counter for Circle {
    fn bump(&mut self, by: u32) -> u32 {
        by
    }
}
impl counter::Counter for Square {
    fn bump(&mut self, by: u32) -> u32 {
        by * 2
    }
}
impl counter::Counter for Rect {
    fn bump(&mut self, by: u32) -> u32 {
        by * 3
    }
}

enum_dispatch! {
    /// Any shape, without `dyn`.
    #[derive(Debug, Clone, PartialEq)]
    pub enum AnyShape {
        Circle(Circle),
        /// Squares.
        Square(Square),
        Rect(Rect),
    }

    impl Shape {
        fn area(&self) -> f64;
        fn scale(&mut self, k: f64);
        fn describe(&self, prefix: &str, precise: bool,) -> String;
        fn touch(&self);
    }

    impl std::fmt::Display {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
    }

    impl counter::Counter {
        fn bump(&mut self, by: u32) -> u32;
    }
}

mod private {
    use super::{Circle, Square};
    enum_dispatch::enum_dispatch! {
        enum Pair {
            A(Circle),
            B(Square)
        }
    }

    pub fn names() -> [&'static str; 2] {
        [
            Pair::from(Circle { r: 1.0 }).variant_name(),
            Pair::B(Square { side: 1.0 }).variant_name(),
        ]
    }
}

fn shapes() -> Vec<AnyShape> {
    vec![
        Circle { r: 1.0 }.into(),
        AnyShape::from(Square { side: 2.0 }),
        AnyShape::Rect(Rect(2.0, 3.0)),
    ]
}

#[test]
fn dispatches_shared_methods() {
    let s = shapes();
    let areas: Vec<f64> = s.iter().map(Shape::area).collect();
    assert_eq!(areas, [3.0, 4.0, 6.0]);
    assert_eq!(s[0].describe("a ", true), "a circle r=1");
    assert_eq!(s[1].describe("a ", true), "a square");
    s[2].touch();
}

#[test]
fn dispatches_mut_methods() {
    let mut s = shapes();
    for x in &mut s {
        x.scale(2.0);
    }
    assert_eq!(s[0], AnyShape::Circle(Circle { r: 2.0 }));
    assert_eq!(s[2].area(), 24.0);
    let bumps: Vec<u32> = s.iter_mut().map(|x| counter::Counter::bump(x, 5)).collect();
    assert_eq!(bumps, [5, 10, 15]);
}

#[test]
fn dispatches_std_traits_by_path() {
    let text: Vec<String> = shapes().iter().map(ToString::to_string).collect();
    assert_eq!(text, ["(o 1)", "[] 2", "[2x3]"]);
}

#[test]
fn works_through_generic_bounds() {
    fn total<S: Shape>(items: &[S]) -> f64 {
        items.iter().map(Shape::area).sum()
    }
    assert_eq!(total(&shapes()), 13.0);
}

#[test]
fn variant_names() {
    let names: Vec<&str> = shapes().iter().map(AnyShape::variant_name).collect();
    assert_eq!(names, ["Circle", "Square", "Rect"]);
    assert_eq!(private::names(), ["A", "B"]);
}

#[test]
fn try_from_gives_back_the_inner_value_or_the_enum() {
    let s = shapes();
    let c = Circle::try_from(s[0].clone());
    assert_eq!(c, Ok(Circle { r: 1.0 }));
    let not = Circle::try_from(s[1].clone());
    assert_eq!(not, Err(AnyShape::Square(Square { side: 2.0 })));
    let r: Result<Rect, _> = s[2].clone().try_into();
    assert_eq!(r.unwrap().1, 3.0);
}

#[test]
fn derives_are_kept() {
    let s = shapes();
    let copy = s.clone();
    assert_eq!(s, copy);
    assert!(format!("{:?}", s[1]).starts_with("Square("));
}
