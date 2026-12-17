use std::ops::{Add, Mul, Sub};

/// Numbers a [`Matrix`] can hold.
pub trait Scalar:
    Copy + PartialEq + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
}

macro_rules! scalar {
    ($($t:ty => $zero:expr, $one:expr;)*) => {
        $(impl Scalar for $t {
            const ZERO: Self = $zero;
            const ONE: Self = $one;
        })*
    };
}

scalar! {
    i32 => 0, 1;
    i64 => 0, 1;
    f32 => 0.0, 1.0;
    f64 => 0.0, 1.0;
}

/// A fixed-size `R` x `C` matrix stored row by row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix<T, const R: usize, const C: usize> {
    rows: [[T; C]; R],
}

impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
    #[must_use]
    pub const fn from_rows(rows: [[T; C]; R]) -> Self {
        Self { rows }
    }

    #[must_use]
    pub const fn rows(&self) -> &[[T; C]; R] {
        &self.rows
    }
}
