# Fix generic summary helpers that don't compile

`src/lib.rs` holds generic helpers for summarising data. It doesn't compile.
Make it compile and behave as each doc comment says. Keep every function's
name and parameters; you may change generic bounds, and the return types
must stay as written. Standard library only, no `unsafe`, no extra crates.

The helpers must work for the types callers use with them: `mean` must
accept any integer up to 32 bits as well as `f32` and `f64` and compute in
`f64`; the other helpers must work with floating-point values, including
NaN, where their doc comments say so. More errors may appear once these
are fixed.

The compiler says:

```text
warning: unused import: `std::hash::Hash`
 --> src/lib.rs:5:5
  |
5 | use std::hash::Hash;
  |     ^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::ops::Add`
 --> src/lib.rs:6:5
  |
6 | use std::ops::Add;
  |     ^^^^^^^^^^^^^

error[E0599]: the method `entry` exists for struct `HashMap<K, V>`, but its trait bounds were not satisfied
  --> src/lib.rs:21:24
   |
21 |         let slot = out.entry(k).or_default();
   |                        ^^^^^ method cannot be called on `HashMap<K, V>` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `K: Hash`
help: consider restricting the type parameter to satisfy the trait bound
   |
17 |     V: Copy, K: Hash
   |              +++++++

error[E0599]: the method `cmp` exists for reference `&K`, but its trait bounds were not satisfied
  --> src/lib.rs:36:71
   |
36 |     entries.sort_by(|(ka, va), (kb, vb)| rank(va, vb).then_with(|| ka.cmp(&kb)));
   |                                                                       ^^^ method cannot be called on `&K` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `K: Ord`
           which is required by `&K: Ord`
           `&K: Iterator`
           which is required by `&mut &K: Iterator`
           `K: Iterator`
           which is required by `&mut K: Iterator`
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following traits define an item `cmp`, perhaps you need to restrict type parameter `K` with one of them:
   |
32 |     K: Clone + Iterator,
   |              ++++++++++
32 |     K: Clone + Ord,
   |              +++++

error[E0308]: mismatched types
  --> src/lib.rs:62:20
   |
62 |     let sum: f64 = sum;
   |              ---   ^^^ expected `f64`, found `f32`
   |              |
   |              expected due to this
   |
help: you can convert an `f32` to an `f64`
   |
62 |     let sum: f64 = sum.into();
   |                       +++++++

error[E0308]: mismatched types
  --> src/lib.rs:73:5
   |
68 | pub fn histogram<T: Ord>(items: &[T]) -> BTreeMap<T, usize> {
   |                  -                       ------------------ expected `BTreeMap<T, usize>` because of return type
   |                  |
   |                  expected this type parameter
...
71 |         *out.entry(item.clone()).or_insert(0) += 1;
   |          ---       ------------ this argument has type `&T`...
   |          |
   |          ... which causes `out` to have type `BTreeMap<&T, {integer}>`
72 |     }
73 |     out
   |     ^^^ expected `BTreeMap<T, usize>`, found `BTreeMap<&T, {integer}>`
   |
   = note: expected struct `BTreeMap<_, usize>`
              found struct `BTreeMap<&_, {integer}>`

error[E0308]: `?` operator has incompatible types
  --> src/lib.rs:79:5
   |
77 | pub fn parse_all<T: FromStr>(s: &str) -> Result<Vec<T>, T::Err> {
   |                                          ---------------------- expected `Result<Vec<T>, <T as FromStr>::Err>` because of return type
78 |     let words = s.split_whitespace().map(str::parse);
79 |     words.collect::<Result<Vec<_>, _>>().map_err(|e| e)?
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<Vec<T>, <T as FromStr>::Err>`, found `Vec<_>`
   |
   = note: `?` operator cannot convert from `Vec<_>` to `Result<Vec<T>, <T as FromStr>::Err>`
   = note: expected enum `Result<Vec<T>, <T as FromStr>::Err>`
            found struct `Vec<_>`
help: try wrapping the expression in `Ok`
   |
79 |     Ok(words.collect::<Result<Vec<_>, _>>().map_err(|e| e)?)
   |     +++                                                    +

error[E0599]: the method `partial_cmp` exists for reference `&T`, but its trait bounds were not satisfied
  --> src/lib.rs:86:17
   |
86 |         if item.partial_cmp(item).is_none() {
   |                 ^^^^^^^^^^^ method cannot be called on `&T` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `T: PartialOrd<_>`
           which is required by `&T: PartialOrd<&_>`
           `&T: Iterator`
           which is required by `&mut &T: Iterator`
           `T: Iterator`
           which is required by `&mut T: Iterator`
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following traits define an item `partial_cmp`, perhaps you need to restrict type parameter `T` with one of them:
   |
83 | pub fn largest<T: Iterator>(items: &[T]) -> Option<&T> {
   |                 ++++++++++
83 | pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
   |                 ++++++++++++

error[E0369]: binary operation `>` cannot be applied to type `&T`
  --> src/lib.rs:89:37
   |
89 |         if best.is_none_or(|b| item > b) {
   |                                ---- ^ - &T
   |                                |
   |                                &T
   |
help: consider restricting type parameter `T` with trait `PartialOrd`
   |
83 | pub fn largest<T: std::cmp::PartialOrd>(items: &[T]) -> Option<&T> {
   |                 ++++++++++++++++++++++

Some errors have detailed explanations: E0308, E0369, E0599.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `generic-stats` (lib) due to 7 previous errors; 2 warnings emitted
```
