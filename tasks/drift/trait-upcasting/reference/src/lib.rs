//! A registry of plugins found by their concrete type.

use std::any::Any;

/// A plugin.
pub trait Plugin: Any {
    fn name(&self) -> &str;
}

/// A plugin that can be called.
pub trait Service: Plugin {
    fn call(&mut self, input: &str) -> String;
}

/// Holds plugins in registration order.
#[derive(Default)]
pub struct Registry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    /// Stores a service with the other plugins.
    pub fn register_service(&mut self, service: Box<dyn Service>) {
        self.plugins.push(service);
    }

    /// Names of every plugin, in registration order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    /// The first plugin of type `T`.
    #[must_use]
    pub fn get<T: Plugin>(&self) -> Option<&T> {
        self.plugins.iter().find_map(|p| {
            let any: &dyn Any = p.as_ref();
            any.downcast_ref::<T>()
        })
    }

    /// The first plugin of type `T`, mutably.
    pub fn get_mut<T: Plugin>(&mut self) -> Option<&mut T> {
        self.plugins.iter_mut().find_map(|p| {
            let any: &mut dyn Any = p.as_mut();
            any.downcast_mut::<T>()
        })
    }

    /// Calls the first plugin of type `T`.
    pub fn call<T: Service>(&mut self, input: &str) -> Option<String> {
        self.get_mut::<T>().map(|s| s.call(input))
    }
}

/// Counts how often it is called.
#[derive(Debug, Default)]
pub struct Counter {
    pub count: u32,
}

impl Plugin for Counter {
    fn name(&self) -> &str {
        "counter"
    }
}

/// Greets people.
#[derive(Debug)]
pub struct Greeter {
    pub greeting: String,
}

impl Plugin for Greeter {
    fn name(&self) -> &str {
        "greeter"
    }
}
