//! Generic helpers for summarising data.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::ops::Add;
use std::str::FromStr;

/// Sums `value(item)` per `key(item)`.
pub fn sum_by_key<T, K, V>(
    items: &[T],
    key: impl Fn(&T) -> K,
    value: impl Fn(&T) -> V,
) -> HashMap<K, V>
where
    K: Eq,
    V: Copy,
{
    let mut out: HashMap<K, V> = HashMap::new();
    for (k, v) in items.iter().map(move |item| (key(item), value(item))) {
        let slot = out.entry(k).or_default();
        *slot = *slot + v;
    }
    out
}

/// The `n` entries with the largest values, largest first; ties by key,
/// smallest first. Values that aren't comparable with themselves (NaN)
/// come after every other value.
pub fn top_n<K, V>(map: &HashMap<K, V>, n: usize) -> Vec<(K, V)>
where
    K: Clone,
    V: Copy + PartialOrd,
{
    let mut entries: Vec<(K, V)> = map.iter().map(|(k, v)| (k.clone(), *v)).collect();
    entries.sort_by(|(ka, va), (kb, vb)| rank(va, vb).then_with(|| ka.cmp(&kb)));
    entries.truncate(n);
    entries
}

/// Orders larger values first and incomparable values last.
fn rank<V: PartialOrd>(a: &V, b: &V) -> Ordering {
    let a_ok = a.partial_cmp(a).is_some();
    let b_ok = b.partial_cmp(b).is_some();
    match (a_ok, b_ok) {
        (true, true) => b.partial_cmp(a).unwrap(),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => Ordering::Equal,
    }
}

/// The mean, or `None` for no items.
pub fn mean<I>(items: I) -> Option<f64>
where
    I: IntoIterator,
    I::Item: Into<f32>,
{
    let (sum, count) = items
        .into_iter()
        .fold((0.0, 0u32), |(s, c), x| (s + x.into(), c + 1));
    let sum: f64 = sum;
    (count > 0).then(|| sum / f64::from(count))
}

/// How often each item occurs, in sorted order.
#[must_use]
pub fn histogram<T: Ord>(items: &[T]) -> BTreeMap<T, usize> {
    let mut out = BTreeMap::new();
    for item in items {
        *out.entry(item.clone()).or_insert(0) += 1;
    }
    out
}

/// Parses every whitespace-separated word, stopping at the first error.
pub fn parse_all<T: FromStr>(s: &str) -> Result<Vec<T>, T::Err> {
    let words = s.split_whitespace().map(str::parse);
    words.collect::<Result<Vec<_>, _>>().map_err(|e| e)?
}

/// The largest item; the first one on ties. Incomparable items are skipped.
pub fn largest<T>(items: &[T]) -> Option<&T> {
    let mut best: Option<&T> = None;
    for item in items {
        if item.partial_cmp(item).is_none() {
            continue;
        }
        if best.is_none_or(|b| item > b) {
            best = Some(item);
        }
    }
    best
}
