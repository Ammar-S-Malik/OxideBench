use std::cmp::Ordering;
use std::fmt;
use std::iter::Sum;
use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A unit of length.
pub trait Unit {
    /// Printed after values, like `m`.
    const SYMBOL: &'static str;
    /// How many meters one of this unit is.
    const METERS: f64;
}

pub struct Meters;
pub struct Kilometers;
pub struct Feet;

impl Unit for Meters {
    const SYMBOL: &'static str = "m";
    const METERS: f64 = 1.0;
}

impl Unit for Kilometers {
    const SYMBOL: &'static str = "km";
    const METERS: f64 = 1000.0;
}

impl Unit for Feet {
    const SYMBOL: &'static str = "ft";
    const METERS: f64 = 0.3048;
}

/// A length in unit `U`.
pub struct Length<U: Unit> {
    value: f64,
    unit: PhantomData<U>,
}

impl<U: Unit> Length<U> {
    #[must_use]
    pub const fn new(value: f64) -> Self {
        Self {
            value,
            unit: PhantomData,
        }
    }
}

/// An area in unit `U` squared.
pub struct Area<U: Unit> {
    value: f64,
    unit: PhantomData<U>,
}

impl<U: Unit> Length<U> {
    #[must_use]
    pub fn value(self) -> f64 {
        self.value
    }

    /// The same length in unit `V`.
    #[must_use]
    pub fn to<V: Unit>(self) -> Length<V> {
        Length::new(self.value * U::METERS / V::METERS)
    }
}

// Manual impls: derives would require `U: Clone`, `U: Debug` and so on.
impl<U: Unit> Clone for Length<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit> Copy for Length<U> {}

impl<U: Unit> Default for Length<U> {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl<U: Unit> PartialEq for Length<U> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<U: Unit> PartialOrd for Length<U> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl<U: Unit> fmt::Display for Length<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, U::SYMBOL)
    }
}

impl<U: Unit> fmt::Debug for Length<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl<U: Unit> Add for Length<U> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.value + rhs.value)
    }
}

impl<U: Unit> Sub for Length<U> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.value - rhs.value)
    }
}

impl<U: Unit> Neg for Length<U> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.value)
    }
}

impl<U: Unit> Mul<f64> for Length<U> {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self::new(self.value * rhs)
    }
}

impl<U: Unit> Div<f64> for Length<U> {
    type Output = Self;

    fn div(self, rhs: f64) -> Self {
        Self::new(self.value / rhs)
    }
}

impl<U: Unit> AddAssign for Length<U> {
    fn add_assign(&mut self, rhs: Self) {
        self.value += rhs.value;
    }
}

impl<U: Unit> SubAssign for Length<U> {
    fn sub_assign(&mut self, rhs: Self) {
        self.value -= rhs.value;
    }
}

impl<U: Unit> Sum for Length<U> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), Add::add)
    }
}

impl<U: Unit> Mul for Length<U> {
    type Output = Area<U>;

    fn mul(self, rhs: Self) -> Area<U> {
        Area {
            value: self.value * rhs.value,
            unit: PhantomData,
        }
    }
}

impl<U: Unit> Area<U> {
    #[must_use]
    pub fn value(self) -> f64 {
        self.value
    }

    /// The same area in unit `V` squared.
    #[must_use]
    pub fn to<V: Unit>(self) -> Area<V> {
        let factor = U::METERS / V::METERS;
        Area {
            value: self.value * factor * factor,
            unit: PhantomData,
        }
    }
}

impl<U: Unit> Clone for Area<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit> Copy for Area<U> {}

impl<U: Unit> PartialEq for Area<U> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<U: Unit> fmt::Display for Area<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}^2", self.value, U::SYMBOL)
    }
}

impl<U: Unit> fmt::Debug for Area<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl<U: Unit> Add for Area<U> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            unit: PhantomData,
        }
    }
}
