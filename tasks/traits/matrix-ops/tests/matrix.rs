// OXIDEBENCH-CANARY-bf32142ff46c388f707c401694f9c4ac
use std::ops::{Add, Mul};

use matrix_ops::{Matrix, Scalar};

fn m2(a: [[i32; 2]; 2]) -> Matrix<i32, 2, 2> {
    Matrix::from_rows(a)
}

#[test]
fn indexing_and_from() {
    let mut m: Matrix<i64, 2, 3> = [[1, 2, 3], [4, 5, 6]].into();
    assert_eq!(m[(1, 2)], 6);
    m[(0, 0)] = 10;
    assert_eq!(m.rows(), &[[10, 2, 3], [4, 5, 6]]);
}

#[test]
fn zero_identity_trace() {
    assert_eq!(Matrix::<i32, 2, 3>::zero().rows(), &[[0; 3]; 2]);
    let id = Matrix::<f64, 3, 3>::identity();
    assert_eq!(
        id.rows(),
        &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    );
    assert!((id.trace() - 3.0).abs() < f64::EPSILON);
}

#[test]
fn add_sub_owned_and_borrowed() {
    let a = m2([[1, 2], [3, 4]]);
    let b = m2([[10, 20], [30, 40]]);
    assert_eq!((a + b).rows(), &[[11, 22], [33, 44]]);
    assert_eq!((&b - &a).rows(), &[[9, 18], [27, 36]]);
    assert_eq!((b - a).rows(), &[[9, 18], [27, 36]]);
    let mut c = a;
    c += b;
    c += a;
    assert_eq!(c.rows(), &[[12, 24], [36, 48]]);
    assert_eq!((&a + &a).rows(), &[[2, 4], [6, 8]]);
}

#[test]
fn product_of_different_shapes() {
    let a: Matrix<i32, 2, 3> = Matrix::from_rows([[1, 2, 3], [4, 5, 6]]);
    let b: Matrix<i32, 3, 2> = Matrix::from_rows([[7, 8], [9, 10], [11, 12]]);
    let ab: Matrix<i32, 2, 2> = &a * &b;
    assert_eq!(ab.rows(), &[[58, 64], [139, 154]]);
    let ba: Matrix<i32, 3, 3> = b * a;
    assert_eq!(ba.rows(), &[[39, 54, 69], [49, 68, 87], [59, 82, 105]]);
    let v: Matrix<i32, 3, 1> = Matrix::from_rows([[1], [0], [-1]]);
    assert_eq!((a * v).rows(), &[[-2], [-2]]);
}

#[test]
fn scalar_on_either_side() {
    let a = m2([[1, -2], [3, 4]]);
    assert_eq!((a * 3).rows(), &[[3, -6], [9, 12]]);
    assert_eq!((3 * a).rows(), &[[3, -6], [9, 12]]);
    let f: Matrix<f32, 1, 2> = Matrix::from_rows([[0.5, 1.5]]);
    assert_eq!((2.0 * f).rows(), &[[1.0, 3.0]]);
    let g: Matrix<i64, 1, 1> = Matrix::from_rows([[7]]);
    assert_eq!((2_i64 * g)[(0, 0)], 14);
    assert_eq!((2.0_f64 * Matrix::<f64, 1, 1>::identity())[(0, 0)], 2.0);
}

#[test]
fn negation_transpose_map() {
    let a: Matrix<i32, 2, 3> = Matrix::from_rows([[1, 2, 3], [4, 5, 6]]);
    assert_eq!((-a).rows(), &[[-1, -2, -3], [-4, -5, -6]]);
    let t: Matrix<i32, 3, 2> = a.transpose();
    assert_eq!(t.rows(), &[[1, 4], [2, 5], [3, 6]]);
    let s: Matrix<String, 2, 3> = a.map(|x| x.to_string());
    assert_eq!(s.rows()[1][2], "6");
}

#[test]
fn power_of_square_matrix() {
    let fib = m2([[1, 1], [1, 0]]);
    assert_eq!(fib.pow(0), Matrix::identity());
    assert_eq!(fib.pow(1), fib);
    assert_eq!(fib.pow(10).rows(), &[[89, 55], [55, 34]]);
    let big: Matrix<i64, 2, 2> = Matrix::from_rows([[1, 1], [1, 0]]);
    assert_eq!(big.pow(50)[(0, 1)], 12_586_269_025);
}

#[test]
fn sums_of_owned_and_borrowed() {
    let ms = [
        m2([[1, 0], [0, 1]]),
        m2([[2, 2], [2, 2]]),
        m2([[0, 3], [0, 0]]),
    ];
    let by_ref: Matrix<i32, 2, 2> = ms.iter().sum();
    assert_eq!(by_ref.rows(), &[[3, 5], [2, 3]]);
    let owned: Matrix<i32, 2, 2> = ms.into_iter().sum();
    assert_eq!(owned, by_ref);
    let none: Matrix<i32, 2, 2> = std::iter::empty::<Matrix<i32, 2, 2>>().sum();
    assert_eq!(none, Matrix::zero());
}

fn double<M: Add<Output = M> + Copy>(m: M) -> M {
    m + m
}

fn apply<A, B>(a: A, b: B) -> <A as Mul<B>>::Output
where
    A: Mul<B>,
{
    a * b
}

#[test]
fn usable_through_generic_bounds() {
    let a = m2([[1, 2], [3, 4]]);
    assert_eq!(double(a).rows(), &[[2, 4], [6, 8]]);
    let id = Matrix::<i32, 2, 2>::identity();
    assert_eq!(apply(&a, &id), a);
    assert_eq!(apply(a, 2), a * 2);
}

#[test]
fn works_for_every_scalar() {
    fn check<T: Scalar + std::fmt::Debug>() {
        let id = Matrix::<T, 2, 2>::identity();
        assert_eq!(&id * &id, id);
        assert_eq!(id - id, Matrix::zero());
    }
    check::<i32>();
    check::<i64>();
    check::<f32>();
    check::<f64>();
}
