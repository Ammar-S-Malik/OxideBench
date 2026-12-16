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
    let mut best: Option<(&String, u64)> = None;
    for (name, &total) in &s.by_customer {
        if best.is_none_or(|(_, b)| total > b) {
            best = Some((name, total));
        }
    }
    s.top_customer = best.map(|(name, _)| name.clone());
    s
}

#[must_use]
pub fn format_cents(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
