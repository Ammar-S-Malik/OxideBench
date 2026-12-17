// OXIDEBENCH-CANARY-8a58523765e62908272da5401649e1f9
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use event_bus::{Bus, first_reply, numbered_log, prefixer};

#[test]
fn publish_in_order() {
    let mut bus = Bus::new();
    bus.on("greet", prefixer("hi "));
    bus.on("greet", |m: &str| {
        if m.len() > 3 {
            Some(m.to_uppercase())
        } else {
            None
        }
    });
    bus.on("other", prefixer("?"));
    assert_eq!(bus.publish("greet", "bob"), ["hi bob"]);
    assert_eq!(bus.publish("greet", "alice"), ["hi alice", "ALICE"]);
    assert!(bus.publish("nobody", "x").is_empty());
    assert_eq!(bus.log(), ["greet: bob", "greet: alice", "nobody: x"]);
}

#[test]
fn handlers_can_own_state() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut bus = Bus::new();
    {
        let count = Arc::clone(&count);
        let tag = String::from("#");
        bus.on("tick", move |m: &str| {
            let n = count.fetch_add(1, Ordering::SeqCst) + 1;
            Some(format!("{tag}{n} {m}"))
        });
    }
    assert_eq!(bus.publish("tick", "a"), ["#1 a"]);
    assert_eq!(bus.publish("tick", "b"), ["#2 b"]);
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[test]
fn prefixer_outlives_its_argument() {
    let h = {
        let p = String::from(">> ");
        prefixer(&p)
    };
    assert_eq!(h("x"), Some(">> x".to_owned()));
}

#[test]
fn parallel_publish_keeps_order() {
    let mut bus = Bus::new();
    bus.on("sq", |m: &str| {
        m.parse::<u64>().ok().map(|n| (n * n).to_string())
    });
    let topic = String::from("sq");
    let msgs = ["1", "2", "x", "12"];
    let got = bus.publish_parallel(&topic, &msgs);
    assert_eq!(
        got,
        [
            vec!["1".to_owned()],
            vec!["4".to_owned()],
            vec![],
            vec!["144".to_owned()]
        ]
    );
    let mut log = bus.log();
    log.sort();
    assert_eq!(log, ["sq: 1", "sq: 12", "sq: 2", "sq: x"]);
}

#[test]
fn first_reply_borrows_from_replies() {
    let replies = vec!["alpha".to_owned(), "beta".to_owned(), "alphabet".to_owned()];
    let found = {
        let needle = String::from("habe");
        first_reply(&replies, &needle)
    };
    assert_eq!(found, Some("alphabet"));
    assert_eq!(first_reply(&replies, "zz"), None);
}

#[test]
fn log_handle_and_numbering() {
    let handle = {
        let bus = Bus::new();
        let _ = bus.publish("a", "one");
        let _ = bus.publish("b", "two");
        assert_eq!(numbered_log(&bus), "1. a: one\n2. b: two\n");
        bus.log_handle()
    };
    assert_eq!(handle.lock().unwrap().len(), 2);
}
