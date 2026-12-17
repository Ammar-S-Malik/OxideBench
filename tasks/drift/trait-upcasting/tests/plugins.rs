// OXIDEBENCH-CANARY-572750669ebc96168cd30cc572713dc5
use std::any::Any;

use trait_upcasting::{Counter, Greeter, Plugin, Registry, Service};

struct Echo {
    calls: Vec<String>,
}

impl Plugin for Echo {
    fn name(&self) -> &str {
        "echo"
    }
}

impl Service for Echo {
    fn call(&mut self, input: &str) -> String {
        self.calls.push(input.to_owned());
        input.to_uppercase()
    }
}

struct Shout;

impl Plugin for Shout {
    fn name(&self) -> &str {
        "shout"
    }
}

impl Service for Shout {
    fn call(&mut self, input: &str) -> String {
        format!("{input}!")
    }
}

fn registry() -> Registry {
    let mut r = Registry::new();
    r.register(Box::new(Counter::default()));
    r.register_service(Box::new(Echo { calls: Vec::new() }));
    r.register(Box::new(Greeter {
        greeting: "hi".into(),
    }));
    r.register_service(Box::new(Shout));
    r
}

#[test]
fn names_include_services() {
    assert_eq!(registry().names(), ["counter", "echo", "greeter", "shout"]);
}

#[test]
fn get_by_type() {
    let r = registry();
    assert_eq!(r.get::<Greeter>().unwrap().greeting, "hi");
    assert_eq!(r.get::<Counter>().unwrap().count, 0);
    assert!(r.get::<Echo>().is_some());
    assert!(Registry::new().get::<Greeter>().is_none());
}

#[test]
fn get_mut_by_type() {
    let mut r = registry();
    r.get_mut::<Counter>().unwrap().count += 3;
    r.get_mut::<Greeter>().unwrap().greeting.push_str(" there");
    assert_eq!(r.get::<Counter>().unwrap().count, 3);
    assert_eq!(r.get::<Greeter>().unwrap().greeting, "hi there");
}

#[test]
fn first_of_a_type_wins() {
    let mut r = Registry::new();
    r.register(Box::new(Counter { count: 1 }));
    r.register(Box::new(Counter { count: 2 }));
    assert_eq!(r.get::<Counter>().unwrap().count, 1);
    r.get_mut::<Counter>().unwrap().count = 10;
    assert_eq!(r.get::<Counter>().unwrap().count, 10);
}

#[test]
fn calling_services() {
    let mut r = registry();
    assert_eq!(r.call::<Echo>("abc"), Some("ABC".into()));
    assert_eq!(r.call::<Shout>("hey"), Some("hey!".into()));
    assert_eq!(r.call::<Echo>("x"), Some("X".into()));
    assert_eq!(r.get::<Echo>().unwrap().calls, ["abc", "x"]);
    assert_eq!(Registry::new().call::<Shout>("a"), None);
}

#[test]
fn upcasting_works_for_callers_too() {
    let s: Box<dyn Service> = Box::new(Shout);
    let p: Box<dyn Plugin> = s;
    let any: &dyn Any = p.as_ref();
    assert!(any.is::<Shout>());
}
