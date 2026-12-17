# Drop the `as_any` workaround with trait upcasting

`src/lib.rs` keeps plugins as `Box<dyn Plugin>` and finds them by concrete
type. Because older Rust couldn't turn a `&dyn Plugin` into a `&dyn Any`,
every plugin has to implement an `as_any` method by hand. Rust 1.86
stabilised trait upcasting: a trait object coerces to a trait object of any
of its supertraits. Use it to clean the crate up:

- Remove `as_any` from `Plugin`. After the change, a plugin implements only
  `fn name(&self) -> &str`, and `Plugin` still has `Any` as a supertrait.
- Keep `Registry::get::<T>()` working without `as_any`, and add
  `Registry::get_mut::<T>() -> Option<&mut T>`. Both return the first plugin
  of type `T`.
- Add a trait `Service: Plugin` with one method,
  `fn call(&mut self, input: &str) -> String`, and
  `Registry::register_service(&mut self, service: Box<dyn Service>)`, which
  stores the service in the same list as other plugins, so `names()` and
  `get` see it.
- Add `Registry::call<T: Service>(&mut self, input: &str) -> Option<String>`:
  calls the first plugin of type `T`, or `None` if there is none.
- Update `Counter` and `Greeter` for the new trait.

Keep the other public names and signatures. Standard library only, no
`unsafe`.
