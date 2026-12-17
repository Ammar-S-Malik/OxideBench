//! Stock levels and average costs.

use std::collections::BTreeMap;
use std::fmt;

use crate::money::Money;

/// What the ledger holds for one SKU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stock {
    pub quantity: u32,
    pub avg_cost: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    UnknownSku(String),
    Insufficient { sku: String, have: u32, want: u32 },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSku(sku) => write!(f, "unknown SKU {sku}"),
            Self::Insufficient { sku, have, want } => {
                write!(f, "only {have} of {sku}, wanted {want}")
            }
        }
    }
}

impl std::error::Error for LedgerError {}

/// Stock per SKU.
#[derive(Debug, Default)]
pub struct Ledger {
    items: BTreeMap<String, Stock>,
}

/// `n / d` rounded half up, for `n >= 0` and `d > 0`.
fn div_round_half_up(n: i64, d: i64) -> i64 {
    (2 * n + d) / (2 * d)
}

impl Ledger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Receives `qty` units costing `unit_cost` each (not negative). The
    /// average cost becomes the average over all units held, rounded half up
    /// to the cent.
    pub fn receive(&mut self, sku: &str, qty: u32, unit_cost: Money) {
        let stock = self.items.entry(sku.to_owned()).or_default();
        let new_qty = stock.quantity + qty;
        if new_qty == 0 {
            return;
        }
        let total = i64::from(stock.quantity) * stock.avg_cost.0 + i64::from(qty) * unit_cost.0;
        stock.avg_cost = Money(div_round_half_up(total, i64::from(new_qty)));
        stock.quantity = new_qty;
    }

    /// Ships `qty` units and returns what is left. Fails, changing nothing,
    /// if the SKU is unknown or has fewer than `qty` units. Shipping doesn't
    /// change the average cost.
    pub fn ship(&mut self, sku: &str, qty: u32) -> Result<Stock, LedgerError> {
        let stock = self
            .items
            .get_mut(sku)
            .ok_or_else(|| LedgerError::UnknownSku(sku.to_owned()))?;
        if qty > stock.quantity {
            return Err(LedgerError::Insufficient {
                sku: sku.to_owned(),
                have: stock.quantity,
                want: qty,
            });
        }
        stock.quantity -= qty;
        Ok(*stock)
    }

    #[must_use]
    pub fn stock(&self, sku: &str) -> Option<Stock> {
        self.items.get(sku).copied()
    }

    /// Quantity times average cost; zero for an unknown SKU.
    #[must_use]
    pub fn value(&self, sku: &str) -> Money {
        self.stock(sku)
            .map_or(Money(0), |s| Money(i64::from(s.quantity) * s.avg_cost.0))
    }

    /// Every SKU the ledger has seen, in name order.
    pub fn skus(&self) -> impl Iterator<Item = (&str, Stock)> {
        self.items.iter().map(|(k, v)| (k.as_str(), *v))
    }
}
