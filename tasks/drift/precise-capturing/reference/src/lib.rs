//! A small catalogue whose query methods return iterators and closures.
//! Since Rust 2024, an `impl Trait` return type captures every lifetime in
//! scope unless a `use<..>` bound says otherwise.

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub name: String,
    pub price_cents: u64,
    pub tags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Catalog {
    items: Vec<Item>,
}

impl Catalog {
    #[must_use]
    pub fn new(items: Vec<Item>) -> Self {
        Self { items }
    }

    /// Names starting with `prefix`. The iterator borrows the catalogue
    /// only, so `prefix` may be dropped while it is in use.
    pub fn names_with_prefix<'a>(
        &'a self,
        prefix: &str,
    ) -> impl Iterator<Item = &'a str> + use<'a> {
        let prefix = prefix.to_lowercase();
        self.items
            .iter()
            .filter(move |i| i.name.to_lowercase().starts_with(&prefix))
            .map(|i| i.name.as_str())
    }

    /// Ids of items carrying every tag in `tags`, in catalogue order.
    pub fn ids_tagged<'a>(&'a self, tags: &[&str]) -> impl Iterator<Item = u32> + use<'a> {
        let wanted: Vec<String> = tags.iter().map(|t| (*t).to_string()).collect();
        self.items
            .iter()
            .filter(move |i| wanted.iter().all(|w| i.tags.contains(w)))
            .map(|i| i.id)
    }

    /// A function that prices an id with `discount_percent` off, which
    /// keeps working after the catalogue is gone.
    pub fn price_list(&self, discount_percent: u64) -> impl Fn(u32) -> Option<u64> + use<> {
        let prices: Vec<(u32, u64)> = self.items.iter().map(|i| (i.id, i.price_cents)).collect();
        move |id| {
            prices
                .iter()
                .find(|(i, _)| *i == id)
                .map(|(_, p)| p * (100 - discount_percent) / 100)
        }
    }

    /// Owned copies of the items in `[min, max]` cents, cheapest first.
    pub fn in_price_range(&self, min: u64, max: u64) -> impl Iterator<Item = Item> + use<> {
        let mut found: Vec<Item> = self
            .items
            .iter()
            .filter(|i| (min..=max).contains(&i.price_cents))
            .cloned()
            .collect();
        found.sort_by_key(|i| i.price_cents);
        found.into_iter()
    }
}

/// Splits `line` on `sep`, trimming fields. The fields borrow `line`; `sep`
/// may be dropped while the iterator is in use.
pub fn fields<'a>(line: &'a str, sep: &str) -> impl Iterator<Item = &'a str> + use<'a> {
    let sep = sep.to_string();
    let mut rest = Some(line);
    std::iter::from_fn(move || {
        let r = rest?;
        let Some((head, tail)) = r.split_once(sep.as_str()) else {
            rest = None;
            return Some(r.trim());
        };
        rest = Some(tail);
        Some(head.trim())
    })
}
