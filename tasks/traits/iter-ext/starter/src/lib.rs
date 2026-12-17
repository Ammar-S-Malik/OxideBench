use std::iter::Fuse;

/// Extra adapters for every iterator.
pub trait IterExt: Iterator + Sized {
    fn chunked(self, n: usize) -> Chunked<Self>;

    fn interleave<J>(self, other: J) -> Interleave<Self, J::IntoIter>
    where
        J: IntoIterator<Item = Self::Item>;

    fn dedup_by_key<K, F>(self, key: F) -> DedupByKey<Self, F, K>
    where
        K: PartialEq,
        F: FnMut(&Self::Item) -> K;
}

pub struct Chunked<I> {
    iter: I,
    n: usize,
}

pub struct Interleave<I, J> {
    a: Fuse<I>,
    b: Fuse<J>,
}

pub struct DedupByKey<I, F, K> {
    iter: I,
    key: F,
    last: Option<K>,
}

impl<I: Iterator> Iterator for Chunked<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        let _ = (&mut self.iter, self.n);
        todo!()
    }
}

impl<I: Iterator, J: Iterator<Item = I::Item>> Iterator for Interleave<I, J> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let _ = (&mut self.a, &mut self.b);
        todo!()
    }
}

impl<I: Iterator, F: FnMut(&I::Item) -> K, K: PartialEq> Iterator for DedupByKey<I, F, K> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let _ = (&mut self.iter, &mut self.key, &mut self.last);
        todo!()
    }
}
