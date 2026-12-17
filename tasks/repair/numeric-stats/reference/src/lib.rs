//! Statistics over any numeric type, through a small `Number` trait.

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;
use std::iter::Sum;
use std::ops::{Add, Div, Mul, Sub};

/// What the statistics need from a number.
pub trait Number:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Sum
{
    const ZERO: Self;
    fn from_usize(n: usize) -> Self;
    fn to_f64(self) -> f64;
}

macro_rules! number {
    ($($t:ty),*) => { $(
        impl Number for $t {
            const ZERO: Self = 0 as $t;
            fn from_usize(n: usize) -> Self {
                n as $t
            }
            fn to_f64(self) -> f64 {
                self as f64
            }
        }
    )* };
}

number!(i32, i64, u32, u64, f32, f64);

/// The arithmetic mean, in the number's own type (integer division for
/// integers). `None` for an empty slice.
pub fn mean<T: Number>(xs: &[T]) -> Option<T> {
    if xs.is_empty() {
        return None;
    }
    let total: T = xs.iter().copied().sum();
    Some(total / T::from_usize(xs.len()))
}

/// The smallest and largest values. `None` for an empty slice; values that
/// don't compare (NaN) are skipped.
pub fn min_max<T: Number>(xs: &[T]) -> Option<(T, T)> {
    let mut it = xs.iter().copied().filter(|x| x.partial_cmp(x).is_some());
    let first = it.next()?;
    Some(it.fold((first, first), |(lo, hi), x| {
        (if x < lo { x } else { lo }, if x > hi { x } else { hi })
    }))
}

/// Population variance as `f64`. `None` for an empty slice.
pub fn variance<T: Number>(xs: &[T]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    let n = xs.len() as f64;
    let m = xs.iter().map(|x| x.to_f64()).sum::<f64>() / n;
    Some(xs.iter().map(|x| (x.to_f64() - m).powi(2)).sum::<f64>() / n)
}

/// The median: the middle value, or the mean of the two middle values.
/// `None` for an empty slice or one containing values that don't compare.
pub fn median<T: Number>(xs: &[T]) -> Option<T> {
    let mut v = xs.to_vec();
    if v.is_empty() || v.iter().any(|x| x.partial_cmp(x).is_none()) {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).expect("checked above"));
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid])
    } else {
        Some((v[mid - 1] + v[mid]) / T::from_usize(2))
    }
}

/// Counts of each distinct key, most common first, ties by first
/// appearance.
pub fn frequencies<K, I>(items: I) -> Vec<(K, usize)>
where
    I: IntoIterator<Item = K>,
    K: Hash + Eq + Clone,
{
    let mut counts: HashMap<K, (usize, usize)> = HashMap::new();
    for (i, k) in items.into_iter().enumerate() {
        counts.entry(k).or_insert((0, i)).0 += 1;
    }
    let mut out: Vec<(K, usize, usize)> = counts
        .into_iter()
        .map(|(k, (n, first))| (k, n, first))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    out.into_iter().map(|(k, n, _)| (k, n)).collect()
}

/// Groups values by a key and returns each group's mean, sorted by key.
pub fn mean_by<T, K, F>(items: &[T], key: F) -> Vec<(K, f64)>
where
    T: Copy,
    K: Ord + Clone,
    F: Fn(&T) -> (K, f64),
{
    let mut groups: Vec<(K, f64, usize)> = Vec::new();
    for item in items {
        let (k, v) = key(item);
        match groups.iter_mut().find(|g| g.0 == k) {
            Some(g) => {
                g.1 += v;
                g.2 += 1;
            }
            None => groups.push((k, v, 1)),
        }
    }
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    groups
        .into_iter()
        .map(|(k, total, n)| (k, total / n as f64))
        .collect()
}

/// A one-line summary like `n=3 mean=2 min=1 max=3`.
pub fn summary<T: Number + Display>(xs: &[T]) -> String {
    match (mean(xs), min_max(xs)) {
        (Some(m), Some((lo, hi))) => format!("n={} mean={m} min={lo} max={hi}", xs.len()),
        _ => "n=0".to_string(),
    }
}
