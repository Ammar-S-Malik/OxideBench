/// A type with an identity value and an associative way to combine two values.
pub trait Monoid: Sized {
    /// The identity: `x.combine(empty())` and `empty().combine(x)` both equal `x`.
    fn empty() -> Self;
    #[must_use]
    fn combine(self, other: Self) -> Self;
}

/// The largest value seen, or `None` if there were none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Max<T>(pub Option<T>);

pub fn concat_all<M: Monoid, I: IntoIterator<Item = M>>(items: I) -> M {
    let _ = items;
    todo!()
}

// TODO: the `MonoidExt` extension trait, the `Summarize` trait and
// `summarize_all`, plus the `Monoid` impls listed in the task.
