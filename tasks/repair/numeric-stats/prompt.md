# Make the statistics library compile

`src/lib.rs` computes statistics over any numeric type through a `Number`
trait, but it doesn't compile. Make it compile and behave as its doc
comments say. Keep every public name, function signature and the `Number`
trait's items; you may add supertraits and trait bounds and fix the
implementations. Standard library only, no `unsafe`. The functions must work
for `i32`, `i64`, `u32`, `u64`, `f32` and `f64`; `frequencies` for any
hashable key (such as `&str`); `mean_by` for any ordered key.

The compiler says:

```text
warning: unused import: `std::fmt::Display`
 --> src/lib.rs:4:5
  |
4 | use std::fmt::Display;
  |     ^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::hash::Hash`
 --> src/lib.rs:5:5
  |
5 | use std::hash::Hash;
  |     ^^^^^^^^^^^^^^^

error[E0277]: the size for values of type `Self` cannot be known at compilation time
  --> src/lib.rs:11:18
   |
11 |     PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
   |                  ^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
   |
note: required by an implicit `Sized` bound in `Add`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:76:0
help: consider further restricting `Self`
   |
11 |     PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Sized
   |                                                                                                    +++++++

error[E0277]: the size for values of type `Self` cannot be known at compilation time
  --> src/lib.rs:11:18
   |
11 |     PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
   |                  ^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
   |
note: required by an implicit `Sized` bound in `Add`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:76:0
help: consider further restricting `Self`
   |
14 |     fn from_usize(n: usize) -> Self where Self: Sized;
   |                                     +++++++++++++++++

error[E0277]: the size for values of type `Self` cannot be known at compilation time
  --> src/lib.rs:11:18
   |
11 |     PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
   |                  ^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
   |
note: required by an implicit `Sized` bound in `Add`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:76:0
help: consider further restricting `Self`
   |
15 |     fn to_f64(self) -> f64 where Self: Sized;
   |                            +++++++++++++++++

error[E0308]: mismatched types
  --> src/lib.rs:21:32
   |
18 | macro_rules! number {
...
21 |             const ZERO: Self = 0;
   |                         ----   ^ expected `f32`, found integer
   |                         |
   |                         expected because of the type of the associated constant
...
32 | number!(i32, i64, u32, u64, f32, f64);
   | ------------------------------------- in this macro invocation
   |
help: use a float literal
   |
21 |             const ZERO: Self = 0.0;
   |                                 ++

error[E0308]: mismatched types
  --> src/lib.rs:21:32
   |
18 | macro_rules! number {
...
21 |             const ZERO: Self = 0;
   |                         ----   ^ expected `f64`, found integer
   |                         |
   |                         expected because of the type of the associated constant
...
32 | number!(i32, i64, u32, u64, f32, f64);
   | ------------------------------------- in this macro invocation
   |
help: use a float literal
   |
21 |             const ZERO: Self = 0.0;
   |                                 ++

error[E0277]: the trait bound `T: Copy` is not satisfied
  --> src/lib.rs:40:30
   |
40 |     let total: T = xs.iter().copied().sum();
   |                              ^^^^^^ the trait `Copy` is not implemented for `T`
   |
note: required by a bound in `copied`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3517:4
help: consider further restricting type parameter `T` with trait `Copy`
   |
36 | pub fn mean<T: Number + std::marker::Copy>(xs: &[T]) -> Option<T> {
   |                       +++++++++++++++++++

error[E0599]: `Copied<std::slice::Iter<'_, T>>` is not an iterator
  --> src/lib.rs:40:39
   |
40 |     let total: T = xs.iter().copied().sum();
   |                                       ^^^
   |                                       |
   |                                       this is an associated function, not a method
   |                                       `Copied<std::slice::Iter<'_, T>>` is not an iterator
   |
   = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
note: the candidate is defined in the trait `Sum`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/accum.rs:22:4
   = note: the following trait bounds were not satisfied:
           `Copied<std::slice::Iter<'_, T>>: Iterator`
           which is required by `&mut Copied<std::slice::Iter<'_, T>>: Iterator`
help: use associated function syntax instead
   |
40 -     let total: T = xs.iter().copied().sum();
40 +     let total: T = Copied::<std::slice::Iter<'_, T>>::sum();
   |

error[E0277]: the trait bound `T: Copy` is not satisfied
  --> src/lib.rs:47:28
   |
47 |     let mut it = xs.iter().copied().filter(|x| x.partial_cmp(x).is_some());
   |                            ^^^^^^ the trait `Copy` is not implemented for `T`
   |
note: required by a bound in `copied`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3517:4
help: consider further restricting type parameter `T` with trait `Copy`
   |
46 | pub fn min_max<T: Number + std::marker::Copy>(xs: &[T]) -> Option<(T, T)> {
   |                          +++++++++++++++++++

error[E0599]: `Copied<std::slice::Iter<'_, T>>` is not an iterator
  --> src/lib.rs:47:37
   |
47 |     let mut it = xs.iter().copied().filter(|x| x.partial_cmp(x).is_some());
   |                                     ^^^^^^ `Copied<std::slice::Iter<'_, T>>` is not an iterator
   |
   = note: the following trait bounds were not satisfied:
           `Copied<std::slice::Iter<'_, T>>: Iterator`
           which is required by `&mut Copied<std::slice::Iter<'_, T>>: Iterator`

error[E0277]: the trait bound `T: Clone` is not satisfied
  --> src/lib.rs:67:20
   |
67 |     let mut v = xs.to_vec();
   |                    ^^^^^^ the trait `Clone` is not implemented for `T`
   |
note: required by a bound in `slice::<impl [T]>::to_vec`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/slice.rs:372:4
help: consider further restricting type parameter `T` with trait `Clone`
   |
66 | pub fn median<T: PartialOrd + std::clone::Clone>(xs: &[T]) -> Option<T> {
   |                             +++++++++++++++++++

error[E0369]: cannot add `T` to `T`
  --> src/lib.rs:76:26
   |
76 |         Some((v[mid - 1] + v[mid]) / T::from_usize(2))
   |               ---------- ^ ------ T
   |               |
   |               T
   |
help: consider further restricting type parameter `T` with trait `Add`
   |
66 | pub fn median<T: PartialOrd + std::ops::Add>(xs: &[T]) -> Option<T> {
   |                             +++++++++++++++

error[E0599]: no associated function or constant named `from_usize` found for type parameter `T` in the current scope
  --> src/lib.rs:76:41
   |
66 | pub fn median<T: PartialOrd>(xs: &[T]) -> Option<T> {
   |               - associated function or constant `from_usize` not found for this type parameter
...
76 |         Some((v[mid - 1] + v[mid]) / T::from_usize(2))
   |                                         ^^^^^^^^^^ associated function or constant not found in `T`
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `from_usize`, perhaps you need to restrict type parameter `T` with it:
   |
66 | pub fn median<T: PartialOrd + Number>(xs: &[T]) -> Option<T> {
   |                             ++++++++

error[E0599]: the method `entry` exists for struct `HashMap<K, (usize, usize)>`, but its trait bounds were not satisfied
  --> src/lib.rs:89:16
   |
89 |         counts.entry(k).or_insert((0, i)).0 += 1;
   |                ^^^^^ method cannot be called on `HashMap<K, (usize, usize)>` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `K: Hash`
help: consider restricting the type parameter to satisfy the trait bound
   |
85 |     K: Eq + Clone, K: Hash
   |                    +++++++

error[E0599]: no method named `cmp` found for type parameter `K` in the current scope
   --> src/lib.rs:117:31
    |
100 | pub fn mean_by<T, K, F>(items: &[T], key: F) -> Vec<(K, f64)>
    |                   - method `cmp` not found for this type parameter
...
117 |     groups.sort_by(|a, b| a.0.cmp(&b.0));
    |                               ^^^ method cannot be called on `K` due to unsatisfied trait bounds
    |
    = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following traits define an item `cmp`, perhaps you need to restrict type parameter `K` with one of them:
    |
103 |     K: PartialEq + Clone + Iterator,
    |                          ++++++++++
103 |     K: PartialEq + Clone + Ord,
    |                          +++++

error[E0277]: `T` doesn't implement `std::fmt::Display`
   --> src/lib.rs:127:57
    |
127 |         (Some(m), Some((lo, hi))) => format!("n={} mean={m} min={lo} max={hi}", xs.len()),
    |                                                         ^^^ `T` cannot be formatted with the default formatter
    |
    = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider further restricting type parameter `T` with trait `Display`
    |
125 | pub fn summary<T: Number + std::fmt::Display>(xs: &[T]) -> String {
    |                          +++++++++++++++++++

error[E0507]: cannot move out of `*x` which is behind a shared reference
  --> src/lib.rs:60:31
   |
60 |     let m = xs.iter().map(|x| x.to_f64()).sum::<f64>() / n;
   |                               ^ -------- `*x` moved due to this method call
   |                               |
   |                               move occurs because `*x` has type `T`, which does not implement the `Copy` trait
   |
note: `Number::to_f64` takes ownership of the receiver `self`, which moves `*x`
  --> src/lib.rs:15:15
   |
15 |     fn to_f64(self) -> f64;
   |               ^^^^
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:55:17
   |
55 | pub fn variance<T: Number>(xs: &[T]) -> Option<f64> {
   |                 ^ consider constraining this type parameter with `Clone`
...
60 |     let m = xs.iter().map(|x| x.to_f64()).sum::<f64>() / n;
   |                               - you could clone this value

error[E0507]: cannot move out of `*x` which is behind a shared reference
  --> src/lib.rs:61:29
   |
61 |     Some(xs.iter().map(|x| (x.to_f64() - m).powi(2)).sum::<f64>() / n)
   |                             ^ -------- `*x` moved due to this method call
   |                             |
   |                             move occurs because `*x` has type `T`, which does not implement the `Copy` trait
   |
note: `Number::to_f64` takes ownership of the receiver `self`, which moves `*x`
  --> src/lib.rs:15:15
   |
15 |     fn to_f64(self) -> f64;
   |               ^^^^
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:55:17
   |
55 | pub fn variance<T: Number>(xs: &[T]) -> Option<f64> {
   |                 ^ consider constraining this type parameter with `Clone`
...
61 |     Some(xs.iter().map(|x| (x.to_f64() - m).powi(2)).sum::<f64>() / n)
   |                             - you could clone this value

Some errors have detailed explanations: E0277, E0308, E0369, E0507, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `numeric-stats` (lib) due to 17 previous errors; 2 warnings emitted
```
