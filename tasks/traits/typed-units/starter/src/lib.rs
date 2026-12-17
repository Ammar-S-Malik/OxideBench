use std::marker::PhantomData;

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
