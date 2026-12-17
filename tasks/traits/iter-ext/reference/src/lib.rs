//! Extra iterator adapters, available on every iterator.

use std::iter::{Fuse, FusedIterator};

/// Extra adapters for every iterator.
pub trait IterExt: Iterator + Sized {
    /// Groups items into `Vec`s of `n`; the last may be shorter.
    ///
    /// # Panics
    ///
    /// Panics if `n` is 0.
    fn chunked(self, n: usize) -> Chunked<Self>;

    /// Alternates items from `self` and `other`, then the rest of the longer.
    fn interleave<J>(self, other: J) -> Interleave<Self, J::IntoIter>
    where
        J: IntoIterator<Item = Self::Item>;

    /// Drops items whose key equals the previous item's key.
    fn dedup_by_key<K, F>(self, key: F) -> DedupByKey<Self, F, K>
    where
        K: PartialEq,
        F: FnMut(&Self::Item) -> K;
}

impl<I: Iterator> IterExt for I {
    fn chunked(self, n: usize) -> Chunked<Self> {
        assert!(n > 0, "chunk size must be at least 1");
        Chunked { iter: self, n }
    }

    fn interleave<J>(self, other: J) -> Interleave<Self, J::IntoIter>
    where
        J: IntoIterator<Item = Self::Item>,
    {
        Interleave {
            a: self.fuse(),
            b: other.into_iter().fuse(),
            a_next: true,
        }
    }

    fn dedup_by_key<K, F>(self, key: F) -> DedupByKey<Self, F, K>
    where
        K: PartialEq,
        F: FnMut(&Self::Item) -> K,
    {
        DedupByKey {
            iter: self,
            key,
            last: None,
        }
    }
}

/// Returned by [`IterExt::chunked`].
#[derive(Clone)]
pub struct Chunked<I> {
    iter: I,
    n: usize,
}

impl<I: Iterator> Iterator for Chunked<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        let chunk: Vec<I::Item> = self.iter.by_ref().take(self.n).collect();
        if chunk.is_empty() { None } else { Some(chunk) }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let (lo, hi) = self.iter.size_hint();
        (lo.div_ceil(self.n), hi.map(|h| h.div_ceil(self.n)))
    }
}

impl<I: ExactSizeIterator> ExactSizeIterator for Chunked<I> {}

impl<I: DoubleEndedIterator + ExactSizeIterator> DoubleEndedIterator for Chunked<I> {
    fn next_back(&mut self) -> Option<Vec<I::Item>> {
        let len = self.iter.len();
        if len == 0 {
            return None;
        }
        let size = match len % self.n {
            0 => self.n,
            short => short,
        };
        let mut chunk: Vec<I::Item> = self.iter.by_ref().rev().take(size).collect();
        chunk.reverse();
        Some(chunk)
    }
}

/// Returned by [`IterExt::interleave`].
#[derive(Clone)]
pub struct Interleave<I, J> {
    a: Fuse<I>,
    b: Fuse<J>,
    a_next: bool,
}

impl<I: Iterator, J: Iterator<Item = I::Item>> Iterator for Interleave<I, J> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let (first, second) = if self.a_next {
            (self.a.next(), None)
        } else {
            (None, self.b.next())
        };
        self.a_next = !self.a_next;
        match first.or(second) {
            Some(item) => Some(item),
            None if self.a_next => self.a.next(),
            None => self.b.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let (alo, ahi) = self.a.size_hint();
        let (blo, bhi) = self.b.size_hint();
        let hi = match (ahi, bhi) {
            (Some(x), Some(y)) => x.checked_add(y),
            _ => None,
        };
        (alo.saturating_add(blo), hi)
    }
}

impl<I: Iterator, J: Iterator<Item = I::Item>> FusedIterator for Interleave<I, J> {}

/// Returned by [`IterExt::dedup_by_key`].
#[derive(Clone)]
pub struct DedupByKey<I, F, K> {
    iter: I,
    key: F,
    last: Option<K>,
}

impl<I: Iterator, F: FnMut(&I::Item) -> K, K: PartialEq> Iterator for DedupByKey<I, F, K> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        for item in self.iter.by_ref() {
            let k = (self.key)(&item);
            if self.last.as_ref() != Some(&k) {
                self.last = Some(k);
                return Some(item);
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let (lo, hi) = self.iter.size_hint();
        (usize::from(lo > 0), hi)
    }
}
