//! A map holding at most one value of each type, and a plugin registry
//! that finds plugins by their concrete type.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::collections::hash_map;
use std::marker::PhantomData;

#[derive(Default)]
pub struct TypeMap {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

/// A view of one type's slot in a `TypeMap`, like `HashMap`'s entry API.
pub struct Entry<'a, T> {
    inner: hash_map::Entry<'a, TypeId, Box<dyn Any + Send + Sync>>,
    _type: PhantomData<T>,
}

impl TypeMap {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `value`, returning the previous value of that type.
    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) -> Option<T> {
        self.values
            .insert(TypeId::of::<T>(), Box::new(value))
            .map(|old| *old.downcast::<T>().expect("stored under its own TypeId"))
    }

    #[must_use]
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.values
            .get(&TypeId::of::<T>())
            .and_then(|b| b.downcast_ref())
    }

    pub fn get_mut<T: Any + Send + Sync>(&mut self) -> Option<&mut T> {
        self.values
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.downcast_mut())
    }

    pub fn remove<T: Any + Send + Sync>(&mut self) -> Option<T> {
        self.values
            .remove(&TypeId::of::<T>())
            .map(|b| *b.downcast::<T>().expect("stored under its own TypeId"))
    }

    #[must_use]
    pub fn contains<T: Any + Send + Sync>(&self) -> bool {
        self.values.contains_key(&TypeId::of::<T>())
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn entry<T: Any + Send + Sync>(&mut self) -> Entry<'_, T> {
        Entry {
            inner: self.values.entry(TypeId::of::<T>()),
            _type: PhantomData,
        }
    }
}

impl<'a, T: Any + Send + Sync> Entry<'a, T> {
    pub fn or_insert(self, value: T) -> &'a mut T {
        self.or_insert_with(|| value)
    }

    pub fn or_insert_with(self, f: impl FnOnce() -> T) -> &'a mut T {
        self.inner
            .or_insert_with(|| Box::new(f()))
            .downcast_mut()
            .expect("stored under its own TypeId")
    }

    pub fn or_default(self) -> &'a mut T
    where
        T: Default,
    {
        self.or_insert_with(T::default)
    }

    /// Runs `f` on the value if there is one.
    #[must_use]
    pub fn and_modify(self, f: impl FnOnce(&mut T)) -> Self {
        let inner = self
            .inner
            .and_modify(|b| f(b.downcast_mut().expect("stored under its own TypeId")));
        Self {
            inner,
            _type: PhantomData,
        }
    }
}

/// A plugin. Every plugin type is `'static`, so it is also `Any`.
pub trait Plugin: Any {
    fn name(&self) -> &str;
    /// Plugins run in ascending priority order; equal priorities keep
    /// registration order.
    fn priority(&self) -> i32 {
        0
    }
    fn run(&mut self, input: &str) -> String;
}

#[derive(Default)]
pub struct Registry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<P: Plugin>(&mut self, plugin: P) {
        let at = self
            .plugins
            .partition_point(|p| p.priority() <= plugin.priority());
        self.plugins.insert(at, Box::new(plugin));
    }

    /// The first registered plugin of type `P`.
    #[must_use]
    pub fn find<P: Plugin>(&self) -> Option<&P> {
        self.plugins.iter().find_map(|p| {
            let any: &dyn Any = p.as_ref();
            any.downcast_ref::<P>()
        })
    }

    pub fn find_mut<P: Plugin>(&mut self) -> Option<&mut P> {
        self.plugins.iter_mut().find_map(|p| {
            let any: &mut dyn Any = p.as_mut();
            any.downcast_mut::<P>()
        })
    }

    /// Every plugin's name, in run order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    /// Feeds `input` through every plugin in run order, each getting the
    /// previous one's output.
    pub fn run_all(&mut self, input: &str) -> String {
        self.plugins
            .iter_mut()
            .fold(input.to_string(), |acc, p| p.run(&acc))
    }

    /// Removes and returns every plugin of type `P`, in run order.
    pub fn take_all<P: Plugin>(&mut self) -> Vec<P> {
        let (taken, kept): (Vec<_>, Vec<_>) = self.plugins.drain(..).partition(|p| {
            let any: &dyn Any = p.as_ref();
            any.is::<P>()
        });
        self.plugins = kept;
        taken
            .into_iter()
            .map(|p| {
                let any: Box<dyn Any> = p;
                *any.downcast::<P>().expect("checked above")
            })
            .collect()
    }
}
