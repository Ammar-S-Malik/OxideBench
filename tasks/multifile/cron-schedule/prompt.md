# Fix the cron scheduler

This crate parses classic five-field cron schedules and finds when they next
fire. It is split across `src/lib.rs`, `src/field.rs`, `src/schedule.rs`
and `src/time.rs`. Users have reported the bugs below. Find and fix them,
wherever they are. Keep every public name and signature. Standard library
only, no `unsafe`.

**Bug reports**

1. "`5-59/15` fires at :00, :15, :30 and :45 instead of :05, :20, :35 and
   :50."
2. "Day of week `7` should mean Sunday, but it's rejected."
3. "Month and day names only work in capitals: `jan` is rejected."
4. "`0 9 * * MON-FRI` fires on weekends too."
5. "Schedules for particular weekdays fire on the wrong day in January and
   February."
6. "`next_after(t)` returns `t` itself when the schedule fires at `t`."
7. "`@weekly` runs on Mondays."

**How it is supposed to work**

- A schedule is `minute hour day month weekday` (0–59, 0–23, 1–31, 1–12,
  0–6 with 0 = Sunday and 7 also meaning Sunday). Each field is a
  comma-separated list of `*`, `n`, `a-b` (inclusive), each optionally
  followed by `/step`; `n/step` means from `n` to the field's maximum.
  Months (`JAN`–`DEC`) and weekdays (`SUN`–`SAT`) may be given by name, in
  any case. `@yearly`/`@annually`, `@monthly`, `@weekly` (Sundays),
  `@daily`/`@midnight` and `@hourly` are shorthands for midnight on 1
  January, midnight on the 1st, midnight on Sundays, midnight, and minute 0.
- As in classic cron, when both the day and the weekday fields are
  restricted (neither starts with `*`), a day matches if either matches;
  otherwise both must match.
- `next_after(t)` is the first matching minute strictly after `t`, or
  `None` if there is none within the following 5 years. `upcoming` repeats
  it. `weekday` uses the Gregorian calendar.
