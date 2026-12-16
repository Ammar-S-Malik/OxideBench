use std::collections::BTreeMap;

use crate::pricing::PricedOrder;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    pub orders: usize,
    pub total_cents: u64,
    pub by_customer: BTreeMap<String, u64>,
    /// Highest total; alphabetically first name on a tie.
    pub top_customer: Option<String>,
}

#[must_use]
pub fn summarize(priced: &[PricedOrder]) -> Summary {
    let mut s = Summary::default();
    for p in priced {
        s.orders += 1;
        s.total_cents += p.total_cents;
        *s.by_customer.entry(p.order.customer.clone()).or_insert(0) += p.total_cents;
    }
    s.top_customer = s
        .by_customer
        .iter()
        .max_by_key(|(_, total)| **total)
        .map(|(name, _)| name.clone());
    s
}

#[must_use]
pub fn format_cents(cents: u64) -> String {
    format!("${}.{}", cents / 100, cents % 100)
}
