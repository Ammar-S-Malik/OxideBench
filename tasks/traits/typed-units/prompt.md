# Lengths with units in the type

Finish `src/lib.rs`: `Length<U>` and `Area<U>` carry their unit as a type
parameter, so lengths in different units can't be mixed by accident. A unit
is any type implementing `Unit` (the tests define their own units). Standard
library only, no `unsafe`. Keep the `Unit` trait and the three unit types as
they are.

For every unit `U`, `Length<U>` must:

- have `const fn new(value: f64)` and `value(self) -> f64`;
- implement `Copy`, `Clone`, `Debug`, `Display`, `PartialEq`, `PartialOrd`,
  `Default` (zero) and `Sum` **without requiring anything of `U`** beyond
  `Unit` (unit types are usually plain marker structs with no derives);
- convert with `to::<V>()`, going through meters: `value * U::METERS / V::METERS`;
- support `+` and `-` with another `Length<U>`, `-` (negation), `* f64`,
  `/ f64`, and `+=`, `-=`. Adding lengths of different units must not
  compile;
- multiply with another `Length<U>` to give `Area<U>`.

`Area<U>` has `value(self)`, `to::<V>()` (scaling by the square of the
conversion factor), `+` with another `Area<U>`, and the same `Copy`, `Clone`,
`Debug`, `Display` and `PartialEq` impls without bounds on `U`.

`Display` writes the value with `{}` formatting, a space and the unit's
symbol: `2.5 km`, and `6 m^2` for an area. `Debug` writes the same as
`Display`.
