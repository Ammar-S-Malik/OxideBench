# Make the plugin registry compile

`src/lib.rs` is a registry of text-handling plugins: trait objects that can
be cloned, configured, run by priority, given hooks, and shared between
threads. It doesn't compile. Make it compile and work. Keep every public
name, the `Plugin` methods and the public function signatures, except that
you may add trait bounds, lifetimes and supertraits, and change what
`box_clone` returns to `Box<dyn Plugin>`. Standard library only, no
`unsafe`.

- `Registry` must be `Clone`, `Send` and `Sync`, and so must
  `Box<dyn Plugin>`; cloning a registry clones each plugin (with
  `box_clone`) and shares the hooks, so changes to one clone's plugins or
  hook lists don't affect the other.
- `register` rejects a second plugin with the same name; `register_fn` turns
  a closure (which may capture owned data) into a plugin with a name and a
  priority.
- `dispatch` offers the input to plugins from the highest priority down,
  ties in registration order, and returns the first answer and the name of
  the plugin that gave it.
- `add_hook` stores closures per event; `fire` threads the input through
  them in order (no hooks: the input unchanged).
- `dispatch_parallel` runs each input on its own thread and returns the
  answers in input order, without leaving extra references to the registry
  behind.

The first error in full:

```text
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:23:5
   |
23 |     fn clone(&self) -> Self {
   |     ^^^^^^^^^^^^^^^^^^^^^^^ `Plugin` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> src/lib.rs:19:28
   |
 7 | pub trait Plugin {
   |           ------ this trait is not dyn compatible...
...
19 |     fn box_clone(&self) -> Box<Self>;
   |                            ^^^^^^^^^ ...because method `box_clone` references the `Self` type in its return type
   = help: consider moving `box_clone` to another trait
```

All errors (fixing these may reveal more):

```text
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:23:5
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:22:16
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:58:22
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:23:15
error[E0308]: mismatched types
  --> src/lib.rs:50:18
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:58:5
error[E0277]: the trait bound `dyn for<'a> Fn(&'a str) -> String: Clone` is not satisfied
  --> src/lib.rs:59:5
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:71:12
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:71:37
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:74:9
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:96:9
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:96:34
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:101:15
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:101:45
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:115:33
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:115:43
error[E0038]: the trait `Plugin` is not dyn compatible
  --> src/lib.rs:115:67
error[E0277]: `(dyn Plugin + 'static)` cannot be shared between threads safely
  --> src/lib.rs:150:36
error[E0277]: `(dyn Plugin + 'static)` cannot be sent between threads safely
  --> src/lib.rs:150:36
error[E0277]: `(dyn for<'a> Fn(&'a str) -> String + 'static)` cannot be shared between threads safely
  --> src/lib.rs:150:36
error[E0277]: `(dyn for<'a> Fn(&'a str) -> String + 'static)` cannot be sent between threads safely
  --> src/lib.rs:150:36
error[E0310]: the parameter type `impl Fn(&str) -> String` may not live long enough
  --> src/lib.rs:127:19
```
