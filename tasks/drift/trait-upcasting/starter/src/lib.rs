//! A registry of plugins found by their concrete type.

use std::any::Any;

/// A plugin.
pub trait Plugin: Any {
    fn name(&self) -> &str;

    /// Workaround: lets the registry downcast a `&dyn Plugin`.
    fn as_any(&self) -> &dyn Any;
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

    /// Names of every plugin, in registration order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    /// The first plugin of type `T`.
    #[must_use]
    pub fn get<T: Plugin>(&self) -> Option<&T> {
        self.plugins
            .iter()
            .find_map(|p| p.as_any().downcast_ref::<T>())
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

    fn as_any(&self) -> &dyn Any {
        self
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

    fn as_any(&self) -> &dyn Any {
        self
    }
}
