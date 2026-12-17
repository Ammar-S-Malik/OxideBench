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
        if let Some(item) = self.items.iter_mut().find(|i| i.name == name) {
            item.qty += qty;
            self.record(format!("add {name} {qty}"));
            return item;
        }
        let name = name.to_string();
        self.items.push(Item {
            name,
            qty,
            tags: Vec::new(),
        });
        self.record(format!("add {name} {qty}"));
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
                self.record(format!("restock {} {amount}", item.name));
            }
        }
        restocked
    }

    /// Renames an item. Fails if `old` is missing or `new` is taken.
    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        let Some(item) = self.items.iter_mut().find(|i| i.name == old) else {
            return false;
        };
        if self.get(new).is_some() {
            return false;
        }
        item.name = new.to_string();
        self.record(format!("rename {old} {new}"));
        true
    }

    /// Removes and returns every item with `tag`, in order.
    pub fn take_tagged(&mut self, tag: &str) -> Vec<Item> {
        let mut taken = Vec::new();
        for (i, item) in self.items.iter().enumerate() {
            if item.tags.iter().any(|t| t == tag) {
                taken.push(self.items.remove(i));
            }
        }
        taken
    }

    /// Moves `n` units from one item to another.
    ///
    /// # Errors
    /// If either item is missing, they are the same, or `from` has fewer
    /// than `n` units.
    pub fn transfer(&mut self, from: &str, to: &str, n: u32) -> Result<(), String> {
        if from == to {
            return Err("same item".to_string());
        }
        let src = self
            .items
            .iter_mut()
            .find(|i| i.name == from)
            .ok_or(format!("no item {from}"))?;
        let dst = self
            .items
            .iter_mut()
            .find(|i| i.name == to)
            .ok_or(format!("no item {to}"))?;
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
                item.tags.push(tag);
            }
        }
    }

    /// `name=qty` pairs joined by `, `, in insertion order.
    #[must_use]
    pub fn summary(&self) -> String {
        let parts: Vec<String> = self
            .items
            .iter()
            .map(|i| {
                let name = i.name;
                format!("{name}={}", i.qty)
            })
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
