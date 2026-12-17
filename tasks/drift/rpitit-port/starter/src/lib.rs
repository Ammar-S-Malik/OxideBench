//! Data sources with ids and values.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

/// Something that lists ids and fetches the value for an id.
pub trait Source {
    fn name(&self) -> String;

    fn ids(&self) -> Box<dyn Iterator<Item = u32> + '_>;

    fn fetch(&self, id: u32) -> Pin<Box<dyn Future<Output = Option<String>> + '_>>;
}

/// Values stored in a list; the id is the position.
pub struct VecSource {
    pub values: Vec<String>,
}

impl Source for VecSource {
    fn name(&self) -> String {
        format!("vec({})", self.values.len())
    }

    fn ids(&self) -> Box<dyn Iterator<Item = u32> + '_> {
        Box::new((0..self.values.len()).filter_map(|i| u32::try_from(i).ok()))
    }

    fn fetch(&self, id: u32) -> Pin<Box<dyn Future<Output = Option<String>> + '_>> {
        Box::pin(async move { self.values.get(id as usize).cloned() })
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

    fn ids(&self) -> Box<dyn Iterator<Item = u32> + '_> {
        Box::new(self.values.keys().copied())
    }

    fn fetch(&self, id: u32) -> Pin<Box<dyn Future<Output = Option<String>> + '_>> {
        Box::pin(async move { self.values.get(&id).cloned() })
    }
}

/// How many ids the source has.
#[must_use]
pub fn total_ids(source: &dyn Source) -> usize {
    source.ids().count()
}

/// Every `(id, value)` pair, in id order, skipping ids with no value.
pub async fn fetch_all(source: &dyn Source) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for id in source.ids() {
        if let Some(v) = source.fetch(id).await {
            out.push((id, v));
        }
    }
    out
}

/// The first value containing `needle`.
pub async fn first_match(source: &dyn Source, needle: &str) -> Option<String> {
    for id in source.ids() {
        if let Some(v) = source.fetch(id).await
            && v.contains(needle)
        {
            return Some(v);
        }
    }
    None
}
