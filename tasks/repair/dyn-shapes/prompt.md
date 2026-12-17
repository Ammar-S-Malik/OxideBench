# Make the shapes compile as trait objects

`src/lib.rs` defines a `Shape` trait, two shapes, and functions that work on
`Box<dyn Shape>`. It doesn't compile. Make it compile and keep the documented
behaviour. Keep every public name, and keep the free functions' signatures
exactly as they are. You may change the `Shape` trait, as long as callers can
still:

- store any shape as `Box<dyn Shape>` and call `area`, `name`, `describe` and
  `scaled` on it, with an `f64` factor (`shape.scaled(2.0)`);
- call `Circle::unit()` and `Rect::unit()`;
- move a `Vec<Box<dyn Shape>>` to another thread.

`describe` gives `"<name> with area <area to 2 decimals>"`. A `Rect` is named
`"square"` when its sides are equal, else `"rectangle"`. `largest` returns the
first shape with the biggest area, `None` for an empty slice.

Don't use `unsafe`. Standard library only.

The compiler reports 24 errors. The first is below; the other 23 are the same
error at each place `dyn Shape` is used.

```text
error[E0038]: the trait `Shape` is not dyn compatible
  --> src/lib.rs:44:5
   |
44 |     fn scaled<F: Into<f64>>(&self, factor: F) -> Box<dyn Shape> {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Shape` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> src/lib.rs:13:8
   |
 7 | pub trait Shape {
   |           ----- this trait is not dyn compatible...
...
13 |     fn scaled<F: Into<f64>>(&self, factor: F) -> Box<dyn Shape>;
   |        ^^^^^^ ...because method `scaled` has generic type parameters
...
16 |     fn unit() -> Self;
   |        ^^^^ ...because associated function `unit` has no `self` parameter
   = help: consider moving `scaled` to another trait
   = help: the following types implement `Shape`:
             Circle
             Rect
           consider defining an enum where each variant holds one of these types,
           implementing `Shape` for this new enum and using it instead
   = note: `Shape` may be implemented in other crates; if you want to support your users passing their own types here, you can't refer to a specific type
help: consider turning `unit` into a method by giving it a `&self` argument, so that it is accessible through the trait object's vtable
   |
16 |     fn unit(&self) -> Self;
   |             +++++
help: alternatively, consider constraining `unit` so it is explicitly marked as not applying to trait objects
   |
16 |     fn unit() -> Self where Self: Sized;
   |                       +++++++++++++++++

...
error: could not compile `dyn-shapes` (lib) due to 24 previous errors
```
