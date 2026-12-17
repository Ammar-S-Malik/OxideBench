# A `units!` macro

Write the `macro_rules!` macro `units!` in `src/lib.rs`, exported with
`#[macro_export]`. No proc macros, no external crates, no `unsafe`. The
macro may be called at module level, possibly several times in different
modules, and must work when only `units!` is in scope.

Input: zero or more quantities, each listing one or more units (a trailing
comma is allowed):

```rust
units! {
    quantity Length {
        Meter: "m" = 1.0,
        Kilometer: "km" = 1000.0,
        Foot: "ft" = 0.3048,
    }
    quantity Time { Second: "s" = 1.0, Minute: "min" = 60.0 }
}
```

The factor says how many base measures one unit is (the base is whatever
unit has factor 1.0; it doesn't have to be listed first).

For each **unit**, generate:

- `pub struct Unit(pub f64)` deriving `Debug, Clone, Copy, PartialEq,
  PartialOrd`;
- associated constants `SYMBOL: &'static str` and `FACTOR: f64`, and
  `fn to_base(self) -> f64` (value times factor);
- `Add` and `Sub` with the same unit, and `Mul<f64>`, all returning the
  unit;
- `Display` as the `f64`'s own `Display`, a space, then the symbol
  (`Kilometer(2.5)` shows `2.5 km`);
- `From` conversions in **both** directions between it and every other unit
  of the same quantity (value × from-factor ÷ to-factor). No conversions
  between units of different quantities.

For each **quantity**, generate `pub struct Quantity;` (deriving `Debug,
Clone, Copy, PartialEq, Eq`) with:

- `SYMBOLS: &'static [&'static str]`, the unit symbols in declaration order;
- `fn parse(s: &str) -> Option<f64>`: reads `"<number> <symbol>"` (whitespace
  around and between the two parts is allowed, nothing else) and returns the
  number times that unit's factor; `None` for anything else, including a
  symbol of another quantity.
