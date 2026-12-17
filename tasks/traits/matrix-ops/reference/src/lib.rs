use std::iter::Sum;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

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

impl<T: Scalar, const R: usize, const C: usize> Matrix<T, R, C> {
    #[must_use]
    pub fn zero() -> Self {
        Self::from_rows([[T::ZERO; C]; R])
    }

    #[must_use]
    pub fn transpose(&self) -> Matrix<T, C, R> {
        Matrix::from_rows(std::array::from_fn(|c| {
            std::array::from_fn(|r| self.rows[r][c])
        }))
    }

    #[must_use]
    pub fn map<U, F: FnMut(T) -> U>(&self, mut f: F) -> Matrix<U, R, C> {
        Matrix::from_rows(std::array::from_fn(|r| {
            std::array::from_fn(|c| f(self.rows[r][c]))
        }))
    }
}

impl<T: Scalar, const N: usize> Matrix<T, N, N> {
    #[must_use]
    pub fn identity() -> Self {
        Self::from_rows(std::array::from_fn(|r| {
            std::array::from_fn(|c| if r == c { T::ONE } else { T::ZERO })
        }))
    }

    #[must_use]
    pub fn pow(&self, mut n: u32) -> Self {
        let mut base = *self;
        let mut acc = Self::identity();
        while n > 0 {
            if n & 1 == 1 {
                acc = matmul(&acc, &base);
            }
            base = matmul(&base, &base);
            n >>= 1;
        }
        acc
    }

    #[must_use]
    pub fn trace(&self) -> T {
        (0..N).fold(T::ZERO, |acc, i| acc + self.rows[i][i])
    }
}

impl<T, const R: usize, const C: usize> From<[[T; C]; R]> for Matrix<T, R, C> {
    fn from(rows: [[T; C]; R]) -> Self {
        Self::from_rows(rows)
    }
}

impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
    type Output = T;

    fn index(&self, (r, c): (usize, usize)) -> &T {
        &self.rows[r][c]
    }
}

impl<T, const R: usize, const C: usize> IndexMut<(usize, usize)> for Matrix<T, R, C> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        &mut self.rows[r][c]
    }
}

fn zip<T: Scalar, const R: usize, const C: usize>(
    a: &Matrix<T, R, C>,
    b: &Matrix<T, R, C>,
    f: impl Fn(T, T) -> T,
) -> Matrix<T, R, C> {
    Matrix::from_rows(std::array::from_fn(|r| {
        std::array::from_fn(|c| f(a.rows[r][c], b.rows[r][c]))
    }))
}

fn matmul<T: Scalar, const R: usize, const K: usize, const C: usize>(
    a: &Matrix<T, R, K>,
    b: &Matrix<T, K, C>,
) -> Matrix<T, R, C> {
    Matrix::from_rows(std::array::from_fn(|r| {
        std::array::from_fn(|c| (0..K).fold(T::ZERO, |acc, k| acc + a.rows[r][k] * b.rows[k][c]))
    }))
}

impl<T: Scalar, const R: usize, const C: usize> Add for &Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;

    fn add(self, rhs: Self) -> Matrix<T, R, C> {
        zip(self, rhs, |a, b| a + b)
    }
}

impl<T: Scalar, const R: usize, const C: usize> Add for Matrix<T, R, C> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        zip(&self, &rhs, |a, b| a + b)
    }
}

impl<T: Scalar, const R: usize, const C: usize> Sub for &Matrix<T, R, C> {
    type Output = Matrix<T, R, C>;

    fn sub(self, rhs: Self) -> Matrix<T, R, C> {
        zip(self, rhs, |a, b| a - b)
    }
}

impl<T: Scalar, const R: usize, const C: usize> Sub for Matrix<T, R, C> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        zip(&self, &rhs, |a, b| a - b)
    }
}

impl<T: Scalar, const R: usize, const C: usize> AddAssign for Matrix<T, R, C> {
    fn add_assign(&mut self, rhs: Self) {
        *self = zip(self, &rhs, |a, b| a + b);
    }
}

impl<T: Scalar + Neg<Output = T>, const R: usize, const C: usize> Neg for Matrix<T, R, C> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(|x| -x)
    }
}

impl<T: Scalar, const R: usize, const K: usize, const C: usize> Mul<&Matrix<T, K, C>>
    for &Matrix<T, R, K>
{
    type Output = Matrix<T, R, C>;

    fn mul(self, rhs: &Matrix<T, K, C>) -> Matrix<T, R, C> {
        matmul(self, rhs)
    }
}

impl<T: Scalar, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>>
    for Matrix<T, R, K>
{
    type Output = Matrix<T, R, C>;

    fn mul(self, rhs: Matrix<T, K, C>) -> Matrix<T, R, C> {
        matmul(&self, &rhs)
    }
}

impl<T: Scalar, const R: usize, const C: usize> Mul<T> for Matrix<T, R, C> {
    type Output = Self;

    fn mul(self, k: T) -> Self {
        self.map(|x| x * k)
    }
}

macro_rules! scalar_times_matrix {
    ($($t:ty),*) => {
        $(impl<const R: usize, const C: usize> Mul<Matrix<$t, R, C>> for $t {
            type Output = Matrix<$t, R, C>;

            fn mul(self, m: Matrix<$t, R, C>) -> Matrix<$t, R, C> {
                m.map(|x| self * x)
            }
        })*
    };
}

scalar_times_matrix!(i32, i64, f32, f64);

impl<T: Scalar, const R: usize, const C: usize> Sum for Matrix<T, R, C> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, m| acc + m)
    }
}

impl<'a, T: Scalar, const R: usize, const C: usize> Sum<&'a Self> for Matrix<T, R, C> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, m| acc + *m)
    }
}
