//! A registry of text-handling plugins, shared between threads.

use std::collections::HashMap;
use std::sync::Arc;
use std::thread;

pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    /// Handles the input, or `None` to pass it on.
    fn handle(&self, input: &str) -> Option<String>;
    /// Higher runs first.
    fn priority(&self) -> i32 {
        0
    }
    /// Sets an option. Plugins without options ignore it.
    fn configure(&mut self, key: &str, value: &str) {
        let _ = (key, value);
    }
    fn box_clone(&self) -> Box<dyn Plugin>;
}

impl Clone for Box<dyn Plugin> {
    fn clone(&self) -> Self {
        self.box_clone()
    }
}

/// A plugin made from a closure.
#[derive(Clone)]
struct FnPlugin<F> {
    name: String,
    priority: i32,
    f: F,
}

impl<F> Plugin for FnPlugin<F>
where
    F: Fn(&str) -> Option<String> + Clone + Send + Sync + 'static,
{
    fn name(&self) -> &str {
        &self.name
    }
    fn handle(&self, input: &str) -> Option<String> {
        (self.f)(input)
    }
    fn priority(&self) -> i32 {
        self.priority
    }
    fn box_clone(&self) -> Box<dyn Plugin> {
        Box::new(self.clone())
    }
}

type Hook = Arc<dyn Fn(&str) -> String + Send + Sync>;

#[derive(Clone, Default)]
pub struct Registry {
    plugins: Vec<Box<dyn Plugin>>,
    hooks: HashMap<String, Vec<Hook>>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// # Errors
    /// If a plugin with the same name is already registered.
    pub fn register<P: Plugin + 'static>(&mut self, plugin: P) -> Result<(), String> {
        if self.plugins.iter().any(|p| p.name() == plugin.name()) {
            return Err(format!("duplicate plugin {}", plugin.name()));
        }
        self.plugins.push(Box::new(plugin));
        Ok(())
    }

    /// Registers a closure as a plugin.
    ///
    /// # Errors
    /// If the name is taken.
    pub fn register_fn<F>(&mut self, name: &str, priority: i32, f: F) -> Result<(), String>
    where
        F: Fn(&str) -> Option<String> + Clone + Send + Sync + 'static,
    {
        self.register(FnPlugin {
            name: name.to_string(),
            priority,
            f,
        })
    }

    /// Names in registration order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    /// Passes `key`/`value` to the named plugin. False if there is none.
    pub fn configure(&mut self, plugin: &str, key: &str, value: &str) -> bool {
        match self.plugins.iter_mut().find(|p| p.name() == plugin) {
            Some(p) => {
                p.configure(key, value);
                true
            }
            None => false,
        }
    }

    /// Offers the input to plugins by priority (highest first, then in
    /// registration order) and returns the first answer with the name of
    /// the plugin that gave it.
    #[must_use]
    pub fn dispatch(&self, input: &str) -> Option<(&str, String)> {
        let mut order: Vec<&dyn Plugin> = self.plugins.iter().map(AsRef::as_ref).collect();
        order.sort_by_key(|p| std::cmp::Reverse(p.priority()));
        order
            .into_iter()
            .find_map(|p| p.handle(input).map(|out| (p.name(), out)))
    }

    /// Adds a hook for `event`; hooks run in the order they were added.
    pub fn add_hook(&mut self, event: &str, hook: impl Fn(&str) -> String + Send + Sync + 'static) {
        self.hooks
            .entry(event.to_string())
            .or_default()
            .push(Arc::new(hook));
    }

    /// Runs `input` through every hook for `event`, each getting the
    /// previous one's output.
    #[must_use]
    pub fn fire(&self, event: &str, input: &str) -> String {
        self.hooks
            .get(event)
            .into_iter()
            .flatten()
            .fold(input.to_string(), |acc, h| h(&acc))
    }
}

/// Dispatches every input on its own thread, keeping input order.
///
/// # Panics
/// If a plugin panics.
#[must_use]
pub fn dispatch_parallel(registry: &Arc<Registry>, inputs: Vec<String>) -> Vec<Option<String>> {
    let handles: Vec<_> = inputs
        .into_iter()
        .map(|input| {
            let reg = Arc::clone(registry);
            thread::spawn(move || reg.dispatch(&input).map(|(_, out)| out))
        })
        .collect();
    handles
        .into_iter()
        .map(|h| h.join().expect("plugin panicked"))
        .collect()
}
