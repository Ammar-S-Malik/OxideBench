// OXIDEBENCH-CANARY-ee2474cc74f06485b296b51420dac6d4
use std::cell::Cell;

use builder_macro::{MissingField, builder};

builder! {
    /// A server.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Server => ServerBuilder {
        /// Host name.
        pub host: String,
        port: u16 = 8080,
        pub tags: Vec<String> = vec!["default".to_owned()],
    }
}

impl Server {
    fn port(&self) -> u16 {
        self.port
    }
}

mod private {
    builder_macro::builder! {
        #[derive(Debug)]
        pub(crate) struct Point => PointBuilder { pub(crate) x: i64, pub(crate) y: i64 = 0 }
    }
}

builder! {
    struct Required => RequiredBuilder {
        a: u8,
        b: u8,
        c: u8,
    }
}

thread_local! {
    static CALLS: Cell<u32> = const { Cell::new(0) };
}

fn counted_default() -> u32 {
    CALLS.with(|c| c.set(c.get() + 1));
    7
}

builder! {
    struct Lazy => LazyBuilder { value: u32 = counted_default() }
}

#[test]
fn defaults_fill_unset_fields() {
    let s = Server::builder().host("example.org").build().unwrap();
    assert_eq!(s.host, "example.org");
    assert_eq!(s.port(), 8080);
    assert_eq!(s.tags, ["default"]);
}

#[test]
fn setters_chain_and_convert() {
    let s = Server::builder()
        .port(9000u16)
        .tags(vec!["a".to_owned(), "b".to_owned()])
        .host(String::from("first"))
        .host("second")
        .build()
        .unwrap();
    assert_eq!(
        s,
        Server {
            host: "second".into(),
            port: 9000,
            tags: vec!["a".into(), "b".into()]
        }
    );
    let copy = s.clone();
    assert_eq!(copy, s);
}

#[test]
fn missing_required_field() {
    let err = Server::builder().port(1u16).build().unwrap_err();
    assert_eq!(err, MissingField("host"));
    assert_eq!(err.to_string(), "missing field `host`");
}

#[test]
fn first_missing_field_in_order() {
    assert_eq!(
        Required::builder().c(1u8).build().err(),
        Some(MissingField("a"))
    );
    assert_eq!(
        Required::builder().a(1u8).c(1u8).build().err(),
        Some(MissingField("b"))
    );
    let r = Required::builder()
        .a(1u8)
        .b(2u8)
        .c(3u8)
        .build()
        .ok()
        .unwrap();
    assert_eq!((r.a, r.b, r.c), (1, 2, 3));
}

#[test]
fn defaults_are_lazy() {
    CALLS.with(|c| c.set(0));
    let set = Lazy::builder().value(1u32).build().ok().unwrap();
    assert_eq!(set.value, 1);
    assert_eq!(CALLS.with(Cell::get), 0);
    let unset = Lazy::builder().build().ok().unwrap();
    assert_eq!(unset.value, 7);
    assert_eq!(CALLS.with(Cell::get), 1);
}

#[test]
fn builder_is_default_and_private_visibility_works() {
    let b: private::PointBuilder = Default::default();
    let p = b.x(-3i64).build().unwrap();
    assert_eq!((p.x, p.y), (-3, 0));
    assert!(private::Point::builder().y(1i64).build().is_err());
    assert!(format!("{p:?}").contains("-3"));
}
