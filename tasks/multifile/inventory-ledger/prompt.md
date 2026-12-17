# Fix the inventory ledger

This crate tracks stock and average cost per SKU and prints a report. It is
split across `src/money.rs`, `src/ledger.rs` and `src/report.rs`. Users have
reported the bugs below. Find and fix them, wherever they are. Keep every
public name and signature.

**Bug reports**

1. "Typing `12.5` gives $12.05 instead of $12.50."
2. "A refund of fifty cents prints as `0.-50`."
3. "Average costs are sometimes a cent too low."
4. "I can't ship the last units of a SKU."
5. "The report lists the cheapest stock first."
6. "Sold-out SKUs still show up in the report."

**How it is supposed to work**

- `Money` is a whole number of cents. It parses an optional `-`, digits, and
  optionally `.` followed by one or two digits (`7`, `12.5`, `12.05`,
  `-3.10`); anything else is a `BadAmount`. It displays with two decimals and
  a leading `-` when negative: `12.50`, `-0.50`.
- `Ledger::receive(sku, qty, unit_cost)` adds units (costs are never
  negative). The SKU's average cost becomes the average cost over every unit
  held, rounded half up to the cent: 1 unit at 1.00 plus 2 at 2.00 averages
  1.666… → 1.67.
- `Ledger::ship(sku, qty)` removes units and returns what's left. It fails,
  changing nothing, with `UnknownSku` or with `Insufficient { sku, have, want }`
  when the SKU has fewer than `qty` units. The average cost doesn't change.
- `Ledger::value(sku)` is quantity × average cost.
- `render` writes one line per SKU that has stock,
  `<sku>: <qty> @ <avg cost> = <value>`, highest value first, ties by SKU
  name, then `total: <sum of values>`. Every line ends with a newline.
