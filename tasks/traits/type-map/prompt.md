# A type-keyed map and a plugin registry

`src/lib.rs` declares two containers. Implement every `todo!()` so each item
does what its doc comment says. Keep every public name, signature and trait
definition (including the `Plugin` trait and its default method); you may
change private fields. Standard library only, no `unsafe`, no extra crates.

**`TypeMap`** holds at most one value of each type, keyed by the type itself.
`u32` and `u64`, or `Port` and `Host`, are separate slots. `entry::<T>()`
works like `HashMap`'s entry API for type `T`'s slot: `or_insert`,
`or_insert_with` (calling the closure only if the slot is empty),
`or_default`, and `and_modify` (runs only if there is a value, and can be
chained). A `TypeMap` must be `Send` and `Sync`.

**`Registry`** holds boxed `Plugin`s:

- `register` keeps plugins in run order: ascending `priority()`, equal
  priorities in registration order.
- `find::<P>()` and `find_mut::<P>()` return the first plugin whose concrete
  type is `P`.
- `run_all` feeds the input through every plugin in run order, each getting
  the previous output.
- `take_all::<P>()` removes every plugin of type `P` and returns them by
  value, in run order, leaving the others in order.
