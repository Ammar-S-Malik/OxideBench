//! Data sources with ids and values.

use std::collections::BTreeMap;

/// Something that lists ids and fetches the value for an id.
pub trait Source {
    fn name(&self) -> String;

    fn ids(&self) -> impl Iterator<Item = u32> + '_;

    #[allow(async_fn_in_trait)]
    async fn fetch(&self, id: u32) -> Option<String>;
}

/// Values stored in a list; the id is the position.
pub struct VecSource {
    pub values: Vec<String>,
}

impl Source for VecSource {
    fn name(&self) -> String {
        format!("vec({})", self.values.len())
    }

    fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.values.len()).filter_map(|i| u32::try_from(i).ok())
    }

    async fn fetch(&self, id: u32) -> Option<String> {
        self.values.get(id as usize).cloned()
    }
}

/// Values stored by id; ids come in increasing order.
pub struct MapSource {
    pub values: BTreeMap<u32, String>,
}

impl Source for MapSource {
    fn name(&self) -> String {
        format!("map({})", self.values.len())
    }

    fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.values.keys().copied()
    }

    async fn fetch(&self, id: u32) -> Option<String> {
        self.values.get(&id).cloned()
    }
}

/// How many ids the source has.
#[must_use]
pub fn total_ids<S: Source>(source: &S) -> usize {
    source.ids().count()
}

/// Every `(id, value)` pair, in id order, skipping ids with no value.
pub async fn fetch_all<S: Source>(source: &S) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for id in source.ids() {
        if let Some(v) = source.fetch(id).await {
            out.push((id, v));
        }
    }
    out
}

/// The first value containing `needle`.
pub async fn first_match<S: Source>(source: &S, needle: &str) -> Option<String> {
    for id in source.ids() {
        if let Some(v) = source.fetch(id).await
            && v.contains(needle)
        {
            return Some(v);
        }
    }
    None
}
