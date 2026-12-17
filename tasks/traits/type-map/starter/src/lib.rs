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
        todo!()
    }

    /// Stores `value`, returning the previous value of that type.
    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) -> Option<T> {
        let _ = value;
        todo!()
    }

    #[must_use]
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        todo!()
    }

    pub fn get_mut<T: Any + Send + Sync>(&mut self) -> Option<&mut T> {
        todo!()
    }

    pub fn remove<T: Any + Send + Sync>(&mut self) -> Option<T> {
        todo!()
    }

    #[must_use]
    pub fn contains<T: Any + Send + Sync>(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn entry<T: Any + Send + Sync>(&mut self) -> Entry<'_, T> {
        todo!()
    }
}

impl<'a, T: Any + Send + Sync> Entry<'a, T> {
    pub fn or_insert(self, value: T) -> &'a T {
        let _ = value;
        todo!()
    }

    pub fn or_insert_with(self, f: impl FnOnce() -> T) -> &'a T {
        let _ = f;
        todo!()
    }

    pub fn or_default(self) -> &'a T
    where
        T: Default,
    {
        todo!()
    }

    /// Runs `f` on the value if there is one.
    #[must_use]
    pub fn and_modify(self, f: impl FnOnce(&mut T)) -> Self {
        let _ = f;
        todo!()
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
        todo!()
    }

    pub fn register<P: Plugin>(&mut self, plugin: P) {
        let _ = plugin;
        todo!()
    }

    /// The first registered plugin of type `P`.
    #[must_use]
    pub fn find<P: Plugin>(&self) -> Option<&P> {
        todo!()
    }

    pub fn find_mut<P: Plugin>(&mut self) -> Option<&mut P> {
        todo!()
    }

    /// Every plugin's name, in run order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        todo!()
    }

    /// Feeds `input` through every plugin in run order, each getting the
    /// previous one's output.
    pub fn run_all(&mut self, input: &str) -> String {
        let _ = input;
        todo!()
    }

    /// Removes and returns every plugin of type `P`, in run order.
    pub fn take_all<P: Plugin>(&mut self) -> Vec<P> {
        todo!()
    }
}
