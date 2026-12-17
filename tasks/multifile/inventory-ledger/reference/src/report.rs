//! A plain-text stock report.

use std::fmt::Write as _;

use crate::ledger::Ledger;
use crate::money::Money;

/// One line per SKU that has stock, `<sku>: <qty> @ <avg cost> = <value>`,
/// sorted by value (highest first) and then by SKU. Sold-out SKUs are left
/// out. A last line gives `total: <sum of values>`.
#[must_use]
pub fn render(ledger: &Ledger) -> String {
    let mut rows: Vec<(&str, u32, Money, Money)> = ledger
        .skus()
        .filter(|(_, s)| s.quantity > 0)
        .map(|(sku, s)| (sku, s.quantity, s.avg_cost, ledger.value(sku)))
        .collect();
    rows.sort_by(|a, b| b.3.cmp(&a.3).then(a.0.cmp(b.0)));
    let mut out = String::new();
    let mut total = 0;
    for (sku, qty, avg, value) in rows {
        let _ = writeln!(out, "{sku}: {qty} @ {avg} = {value}");
        total += value.0;
    }
    let _ = writeln!(out, "total: {}", Money(total));
    out
}
