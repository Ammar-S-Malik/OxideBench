// OXIDEBENCH-CANARY-d3b694af94632c221248025e293b87cb
use plugin_registry::{Plugin, Registry, dispatch_parallel};
use std::sync::Arc;

/// A plugin with an option, so `configure` is visible.
#[derive(Clone)]
struct Shout {
    suffix: String,
}

impl Plugin for Shout {
    fn name(&self) -> &str {
        "shout"
    }
    fn handle(&self, input: &str) -> Option<String> {
        input
            .strip_prefix("shout ")
            .map(|rest| format!("{}{}", rest.to_uppercase(), self.suffix))
    }
    fn priority(&self) -> i32 {
        5
    }
    fn configure(&mut self, key: &str, value: &str) {
        if key == "suffix" {
            self.suffix = value.to_string();
        }
    }
    fn box_clone(&self) -> Box<dyn Plugin> {
        Box::new(self.clone())
    }
}

fn registry() -> Registry {
    let mut r = Registry::new();
    r.register(Shout { suffix: "!".into() }).unwrap();
    let greeting = String::from("hello");
    r.register_fn("greet", 1, move |s| {
        s.starts_with("hi").then(|| greeting.clone())
    })
    .unwrap();
    r.register_fn("echo", -10, |s| Some(s.to_string())).unwrap();
    r.register_fn("rev", 1, |s| {
        s.strip_prefix("rev ").map(|t| t.chars().rev().collect())
    })
    .unwrap();
    r
}

#[test]
fn dispatch_by_priority() {
    let r = registry();
    assert_eq!(r.names(), ["shout", "greet", "echo", "rev"]);
    assert_eq!(r.dispatch("shout hey"), Some(("shout", "HEY!".to_string())));
    assert_eq!(r.dispatch("hi there"), Some(("greet", "hello".to_string())));
    assert_eq!(r.dispatch("rev abc"), Some(("rev", "cba".to_string())));
    assert_eq!(r.dispatch("other"), Some(("echo", "other".to_string())));
    assert!(Registry::new().dispatch("x").is_none());
}

#[test]
fn ties_go_to_the_earlier_plugin() {
    let mut r = Registry::new();
    r.register_fn("a", 3, |s| Some(format!("a:{s}"))).unwrap();
    r.register_fn("b", 3, |s| Some(format!("b:{s}"))).unwrap();
    r.register_fn("c", 2, |s| Some(format!("c:{s}"))).unwrap();
    assert_eq!(r.dispatch("x"), Some(("a", "a:x".to_string())));
}

#[test]
fn duplicates_and_configuration() {
    let mut r = registry();
    assert!(r.register_fn("echo", 0, |_| None).is_err());
    assert!(
        r.register(Shout {
            suffix: String::new()
        })
        .is_err()
    );
    assert!(r.configure("shout", "suffix", "?!"));
    assert!(r.configure("echo", "anything", "ignored"));
    assert!(!r.configure("missing", "k", "v"));
    assert_eq!(r.dispatch("shout ok").unwrap().1, "OK?!");
}

#[test]
fn clones_are_independent() {
    let mut a = registry();
    a.add_hook("save", |s| format!("[{s}]"));
    let mut b = a.clone();
    b.configure("shout", "suffix", "...");
    b.add_hook("save", |s| s.replace(' ', "_"));
    assert_eq!(a.dispatch("shout x").unwrap().1, "X!");
    assert_eq!(b.dispatch("shout x").unwrap().1, "X...");
    assert_eq!(a.fire("save", "a b"), "[a b]");
    assert_eq!(b.fire("save", "a b"), "[a_b]");
    assert_eq!(a.fire("load", "same"), "same");
    let boxed: Box<dyn Plugin> = Box::new(Shout { suffix: "!".into() });
    let copy = boxed.clone();
    assert_eq!(copy.handle("shout y").as_deref(), Some("Y!"));
}

#[test]
fn hooks_capture_state() {
    let mut r = Registry::new();
    let prefix = String::from("> ");
    r.add_hook("log", move |s| format!("{prefix}{s}"));
    r.add_hook("log", str::to_uppercase);
    assert_eq!(r.fire("log", "done"), "> DONE");
}

#[test]
fn parallel_dispatch() {
    let mut r = registry();
    r.add_hook("unused", |s| s.to_string());
    let r = Arc::new(r);
    let inputs: Vec<String> = (0..12)
        .map(|i| match i % 3 {
            0 => format!("shout n{i}"),
            1 => format!("rev {i}x"),
            _ => format!("plain {i}"),
        })
        .collect();
    let out = dispatch_parallel(&r, inputs);
    assert_eq!(out.len(), 12);
    assert_eq!(out[0].as_deref(), Some("N0!"));
    assert_eq!(out[1].as_deref(), Some("x1"));
    assert_eq!(out[2].as_deref(), Some("plain 2"));
    assert_eq!(out[10].as_deref(), Some("x01"));
    assert_eq!(Arc::strong_count(&r), 1);
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn registry_is_thread_safe() {
    assert_send_sync::<Registry>();
    assert_send_sync::<Box<dyn Plugin>>();
}
