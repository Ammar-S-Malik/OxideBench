# Matrix operators with const generics

`src/lib.rs` defines `Matrix<T, R, C>`, an `R` x `C` matrix with the size in
the type, and a `Scalar` trait implemented for `i32`, `i64`, `f32` and
`f64`. Add the following. Keep the existing items as they are. Standard
library only, no `unsafe`, no extra crates.

**Methods** (for `T: Scalar` unless noted):
- `Matrix::zero()`: every cell `T::ZERO`.
- `transpose(&self) -> Matrix<T, C, R>`.
- `map(&self, f) -> Matrix<U, R, C>`: applies `f` to each cell; `U` can be
  any type.
- For square matrices (`Matrix<T, N, N>`) only: `identity()`, `trace()` (sum
  of the diagonal), and `pow(&self, n: u32)` (`n` products of the matrix,
  `pow(0)` is the identity), using O(log n) multiplications.

**Traits:**
- `From<[[T; C]; R]>`, and `Index<(usize, usize)>` / `IndexMut` taking
  `(row, column)`.
- `+` and `-` between two matrices of the same shape, both for owned values
  and for references (`&a + &b`), and `+=`.
- Unary `-` when `T` also implements `Neg<Output = T>`.
- Matrix product `a * b` for an `R` x `K` matrix times a `K` x `C` matrix,
  giving `R` x `C`, both owned and by reference. Shapes that don't fit must
  not compile.
- Scalar product with the number on either side: `m * k` for any
  `T: Scalar`, and `k * m` for `k` of type `i32`, `i64`, `f32` or `f64`.
- `Sum` over an iterator of matrices and over an iterator of `&Matrix`
  (the empty sum is `zero()`).

All operators must also be usable through generic bounds such as
`M: Add<Output = M>` or `A: Mul<B>`.
