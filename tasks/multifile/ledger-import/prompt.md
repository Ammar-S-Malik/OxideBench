# Fix the bank statement importer

This crate imports bank statement lines and summarises them by month. It is
split across `src/lib.rs`, `src/money.rs`, `src/dates.rs`,
`src/categorize.rs` and `src/report.rs`. Users have reported the bugs below.
Find and fix them, wherever they are. Keep every public name and signature.

**Bug reports**

1. "`1,234.56` is rejected as a bad amount."
2. "Accounting negatives like `(45.00)` come out positive."
3. "`12.5` is read as 12.05 instead of 12.50."
4. "`29/02/2100` is accepted, but 2100 is not a leap year."
5. "My rule for `coffee` doesn't match `COFFEE BAR`."
6. "In the monthly report, January 2027 comes before December 2026."
7. "Two different purchases on the same day for the same amount are reported
   as duplicates."

**How it is supposed to work**

- `parse_amount` returns cents. It accepts an optional `-` or `+`, or
  parentheses around the whole amount for a negative; `,` as a thousands
  separator in the whole part; and up to two decimals. Anything else is
  `None`. `format_cents` prints like `-1,234.50`.
- `parse_date` accepts `YYYY-MM-DD` and `DD/MM/YYYY` (one- or two-digit
  month and day) and checks that the date exists, using the Gregorian leap
  year rules.
- `categorize` returns the category of the first rule whose needle appears in
  the description, ignoring case, or `"uncategorized"`.
- `import` reads `date;amount;description` lines (fields trimmed). Blank lines
  and lines starting with `#` are skipped. A line that repeats an earlier
  transaction exactly (same date, amount and description) is left out and
  its line number added to `duplicates`. Errors name the first bad line,
  counting every line from 1.
- `monthly_report` returns one summary per month with transactions, oldest
  first, with totals per category sorted by name and the month's net total.
