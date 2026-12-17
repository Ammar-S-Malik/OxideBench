//! A small stock-keeping inventory.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub qty: u32,
    pub tags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Inventory {
    items: Vec<Item>,
    log: Vec<String>,
}

impl Inventory {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn record(&mut self, entry: String) {
        self.log.push(entry);
    }

    fn position(&self, name: &str) -> Option<usize> {
        self.items.iter().position(|i| i.name == name)
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.name == name)
    }

    /// Adds `qty` to an existing item, or creates it, and returns it.
    pub fn add(&mut self, name: &str, qty: u32) -> &mut Item {
        self.record(format!("add {name} {qty}"));
        if let Some(i) = self.position(name) {
            self.items[i].qty += qty;
            return &mut self.items[i];
        }
        let name = name.to_string();
        self.items.push(Item {
            name,
            qty,
            tags: Vec::new(),
        });
        self.items.last_mut().expect("just pushed")
    }

    /// Adds `amount` to every item with fewer than `threshold` units, and
    /// returns their names in order.
    pub fn restock_low(&mut self, threshold: u32, amount: u32) -> Vec<String> {
        let mut restocked = Vec::new();
        for item in &mut self.items {
            if item.qty < threshold {
                item.qty += amount;
                restocked.push(item.name.clone());
            }
        }
        for name in &restocked {
            self.record(format!("restock {name} {amount}"));
        }
        restocked
    }

    /// Renames an item. Fails if `old` is missing or `new` is taken.
    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        if self.get(new).is_some() {
            return false;
        }
        let Some(i) = self.position(old) else {
            return false;
        };
        self.items[i].name = new.to_string();
        self.record(format!("rename {old} {new}"));
        true
    }

    /// Removes and returns every item with `tag`, in order.
    pub fn take_tagged(&mut self, tag: &str) -> Vec<Item> {
        let (taken, kept): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items)
            .into_iter()
            .partition(|i| i.tags.iter().any(|t| t == tag));
        self.items = kept;
        taken
    }

    /// Moves `n` units from one item to another.
    ///
    /// # Errors
    /// If either item is missing, they are the same, or `from` has fewer
    /// than `n` units.
    pub fn transfer(&mut self, from: &str, to: &str, n: u32) -> Result<(), String> {
        let a = self.position(from).ok_or(format!("no item {from}"))?;
        let b = self.position(to).ok_or(format!("no item {to}"))?;
        let [src, dst] = self
            .items
            .get_disjoint_mut([a, b])
            .map_err(|_| "same item".to_string())?;
        if src.qty < n {
            return Err(format!("only {} {from}", src.qty));
        }
        src.qty -= n;
        dst.qty += n;
        self.record(format!("transfer {n} {from} {to}"));
        Ok(())
    }

    pub fn tag_all(&mut self, tag: &str) {
        for item in &mut self.items {
            if !item.tags.iter().any(|t| t == tag) {
                item.tags.push(tag.to_string());
            }
        }
    }

    /// `name=qty` pairs joined by `, `, in insertion order.
    #[must_use]
    pub fn summary(&self) -> String {
        let parts: Vec<String> = self
            .items
            .iter()
            .map(|i| format!("{}={}", i.name, i.qty))
            .collect();
        parts.join(", ")
    }

    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.items.iter().map(|i| i.name.as_str()).collect()
    }

    #[must_use]
    pub fn log(&self) -> &[String] {
        &self.log
    }
}
