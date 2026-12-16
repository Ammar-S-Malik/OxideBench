# Fix the order pipeline

This crate reads orders from CSV text, prices them and summarizes the result.
It is split across `src/parse.rs`, `src/pricing.rs` and `src/report.rs`. Users
have reported the bugs below. Find and fix them, wherever they are. Keep every
public name and signature.

**Bug reports**

1. "Lines with spaces around the commas, like `7, ana , A1, 2, 150`, are
   rejected."
2. "Error messages point at the wrong line. Line numbers should start at 1,
   counting every line of the input, including blank and comment lines."
3. "Ordering exactly 10 of something doesn't get the bulk discount."
4. "Tax looks too high on discounted orders, and it's sometimes a cent off."
5. "When two customers spent the same, the report names the wrong top customer."
6. "Amounts like 1205 cents show up as `$12.5`."

**How it is supposed to work**

- Input: one order per line, `id,customer,sku,quantity,unit_price_cents`.
  Fields may have spaces around them. Blank lines and lines starting with `#`
  (after leading spaces) are skipped. A line with the wrong number of fields or
  an unparsable number is an error: `ParseError { line, reason }` with a
  1-based line number. An empty customer name is an error too.
- Pricing, all in whole cents: `subtotal = quantity × unit price`. Orders of
  10 or more units get 10% off the subtotal, rounded down to the cent. Tax is
  8.25% of the discounted amount, rounded half up to the cent.
  `total = discounted amount + tax`.
- Report: number of orders, grand total, total per customer, and the top
  customer by total. On a tie the alphabetically first name wins.
  `format_cents` writes dollars with two decimals: `1205` → `$12.05`.
