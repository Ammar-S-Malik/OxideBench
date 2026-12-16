# Monoids, blanket impls and associated types

`src/lib.rs` defines a `Monoid` trait (a type with an identity value and an
associative `combine`). Implement it and the helpers around it.

Implement `Monoid` for:

| Type | `empty()` | `a.combine(b)` |
|---|---|---|
| `i64` | `0` | `a + b` |
| `String` | `""` | `a` followed by `b` |
| `Vec<T>` for any `T` | `[]` | `a`'s items, then `b`'s |
| `Option<M>` for any `M: Monoid` | `None` | `Some(x.combine(y))` if both are `Some`; otherwise whichever is `Some`; `None` if neither |
| `(A, B)` for any `A: Monoid, B: Monoid` | `(A::empty(), B::empty())` | combine element-wise |
| `Max<T>` for any `T: Ord` | `Max(None)` | the larger of the two values; `Max(None)` is the identity |

Then implement:

- `concat_all(items)`: combines any `IntoIterator` of a monoid, left to right,
  starting from `empty()`.
- `MonoidExt`: an extension trait with a provided method `fold_monoid(self)`
  that combines every item of an iterator. Add a blanket impl so **every**
  `Iterator` has it (it is only callable when the item type is a `Monoid`).
- `Summarize`: a trait with an associated type `Summary: Monoid` and a method
  `summarize(&self) -> Self::Summary`.
- `summarize_all(items: &[T]) -> T::Summary`: summarizes each item and combines
  the results in order.

Keep the existing names and signatures. Use only the standard library and no
`unsafe`.
