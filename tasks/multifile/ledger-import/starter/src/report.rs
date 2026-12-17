use std::collections::BTreeMap;

use crate::Txn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSummary {
    pub year: u16,
    pub month: u8,
    /// Total per category, sorted by category name.
    pub by_category: Vec<(String, i64)>,
    /// Sum of every amount in the month.
    pub net: i64,
}

/// One summary per month that has transactions, oldest first.
#[must_use]
pub fn monthly_report(txns: &[Txn]) -> Vec<MonthSummary> {
    let mut months: BTreeMap<(u8, u16), BTreeMap<&str, i64>> = BTreeMap::new();
    for t in txns {
        *months
            .entry((t.date.month, t.date.year))
            .or_default()
            .entry(t.category.as_str())
            .or_default() += t.amount_cents;
    }
    months
        .into_iter()
        .map(|((month, year), cats)| MonthSummary {
            year,
            month,
            net: cats.values().sum(),
            by_category: cats.into_iter().map(|(c, v)| (c.to_string(), v)).collect(),
        })
        .collect()
}
