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

impl Monoid for i64 {
    fn empty() -> Self {
        0
    }
    fn combine(self, other: Self) -> Self {
        self + other
    }
}

impl Monoid for String {
    fn empty() -> Self {
        String::new()
    }
    fn combine(mut self, other: Self) -> Self {
        self.push_str(&other);
        self
    }
}

impl<T> Monoid for Vec<T> {
    fn empty() -> Self {
        Vec::new()
    }
    fn combine(mut self, mut other: Self) -> Self {
        self.append(&mut other);
        self
    }
}

impl<M: Monoid> Monoid for Option<M> {
    fn empty() -> Self {
        None
    }
    fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Some(a), Some(b)) => Some(a.combine(b)),
            (a, None) => a,
            (None, b) => b,
        }
    }
}

impl<A: Monoid, B: Monoid> Monoid for (A, B) {
    fn empty() -> Self {
        (A::empty(), B::empty())
    }
    fn combine(self, other: Self) -> Self {
        (self.0.combine(other.0), self.1.combine(other.1))
    }
}

impl<T: Ord> Monoid for Max<T> {
    fn empty() -> Self {
        Max(None)
    }
    fn combine(self, other: Self) -> Self {
        match (self.0, other.0) {
            (Some(a), Some(b)) => Max(Some(a.max(b))),
            (a, b) => Max(a.or(b)),
        }
    }
}

pub fn concat_all<M: Monoid, I: IntoIterator<Item = M>>(items: I) -> M {
    items.into_iter().fold(M::empty(), M::combine)
}

/// Adds `fold_monoid` to every iterator.
pub trait MonoidExt: Iterator {
    /// Combines every item, left to right, starting from `empty()`.
    fn fold_monoid(self) -> Self::Item
    where
        Self: Sized,
        Self::Item: Monoid,
    {
        self.fold(<Self::Item as Monoid>::empty(), Monoid::combine)
    }
}

impl<I: Iterator> MonoidExt for I {}

/// Something that can be reduced to a monoid value.
pub trait Summarize {
    type Summary: Monoid;
    fn summarize(&self) -> Self::Summary;
}

pub fn summarize_all<T: Summarize>(items: &[T]) -> T::Summary {
    items.iter().map(T::summarize).fold_monoid()
}
