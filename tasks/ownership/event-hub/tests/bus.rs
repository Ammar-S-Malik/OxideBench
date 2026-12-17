// OXIDEBENCH-CANARY-446c93160f4720ee8a0b079af89f3192
use event_hub::{Bus, Subscription};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn recorder(log: &Log, name: &'static str) -> impl FnMut(&Bus<u32>, &u32) + 'static {
    let log = Rc::clone(log);
    move |_, e| log.borrow_mut().push(format!("{name}:{e}"))
}

#[test]
fn delivers_in_subscription_order() {
    let bus = Bus::new();
    let l = log();
    let _a = bus.subscribe(recorder(&l, "a"));
    let _b = bus.subscribe(recorder(&l, "b"));
    bus.publish(1);
    bus.clone().publish(2);
    assert_eq!(*l.borrow(), ["a:1", "b:1", "a:2", "b:2"]);
    assert_eq!(bus.subscribers(), 2);
    assert_eq!(bus.delivered(), 4);
}

#[test]
fn dropping_the_handle_unsubscribes() {
    let bus = Bus::default();
    let l = log();
    let a = bus.subscribe(recorder(&l, "a"));
    let b = bus.subscribe(recorder(&l, "b"));
    bus.subscribe(recorder(&l, "dropped-at-once"));
    drop(a);
    bus.publish(1);
    b.cancel();
    bus.publish(2);
    assert_eq!(*l.borrow(), ["b:1"]);
    assert_eq!(bus.subscribers(), 0);
    bus.subscribe(recorder(&l, "kept")).forget();
    bus.publish(3);
    assert_eq!(l.borrow().last().unwrap(), "kept:3");
}

#[test]
fn handles_outlive_the_bus_safely() {
    let l = log();
    let sub;
    {
        let bus = Bus::new();
        sub = bus.subscribe(recorder(&l, "a"));
        bus.publish(7);
    }
    drop(sub);
    assert_eq!(*l.borrow(), ["a:7"]);
}

#[test]
fn handlers_free_their_captures() {
    let token = Rc::new(());
    let bus = Bus::<u32>::new();
    let t = Rc::clone(&token);
    let sub = bus.subscribe(move |_, _| {
        let _ = &t;
    });
    assert_eq!(Rc::strong_count(&token), 2);
    drop(sub);
    assert_eq!(
        Rc::strong_count(&token),
        1,
        "unsubscribing drops the handler"
    );
    let t2 = Rc::clone(&token);
    bus.subscribe(move |_, _| {
        let _ = &t2;
    })
    .forget();
    drop(bus);
    assert_eq!(
        Rc::strong_count(&token),
        1,
        "dropping the bus drops handlers"
    );
}

#[test]
fn publishing_from_a_handler_is_queued() {
    let bus = Bus::new();
    let l = log();
    let l2 = Rc::clone(&l);
    let _relay = bus.subscribe(move |bus, e| {
        l2.borrow_mut().push(format!("relay:{e}"));
        if *e < 3 {
            bus.publish(e + 1);
            bus.publish(e + 10);
        }
    });
    let _after = bus.subscribe(recorder(&l, "after"));
    bus.publish(1);
    assert_eq!(
        *l.borrow(),
        [
            "relay:1", "after:1", "relay:2", "after:2", "relay:11", "after:11", "relay:3",
            "after:3", "relay:12", "after:12"
        ]
    );
}

#[test]
fn subscribing_during_delivery() {
    let bus = Bus::new();
    let l = log();
    let late: Rc<RefCell<Vec<Subscription<u32>>>> = Rc::default();
    let (l2, late2) = (Rc::clone(&l), Rc::clone(&late));
    let _spawner = bus.subscribe(move |bus, e| {
        if *e == 1 {
            late2
                .borrow_mut()
                .push(bus.subscribe(recorder(&l2, "late")));
            bus.publish(2);
        }
    });
    bus.publish(1);
    assert_eq!(
        *l.borrow(),
        ["late:2"],
        "new subscribers see later events only"
    );
    bus.publish(3);
    assert_eq!(l.borrow().last().unwrap(), "late:3");
    assert_eq!(bus.subscribers(), 2);
}

#[test]
fn unsubscribing_during_delivery() {
    let bus = Bus::new();
    let l = log();
    let victim: Rc<RefCell<Option<Subscription<u32>>>> = Rc::default();
    let v2 = Rc::clone(&victim);
    let _killer = bus.subscribe(move |_, e| {
        if *e == 1 {
            v2.borrow_mut().take();
        }
    });
    *victim.borrow_mut() = Some(bus.subscribe(recorder(&l, "victim")));
    let _c = bus.subscribe(recorder(&l, "c"));
    bus.publish(1);
    bus.publish(2);
    assert_eq!(*l.borrow(), ["c:1", "c:2"]);
    assert_eq!(bus.delivered(), 4);
}

#[test]
fn a_handler_can_cancel_itself() {
    let bus = Bus::new();
    let me: Rc<RefCell<Option<Subscription<u32>>>> = Rc::default();
    let count = Rc::new(RefCell::new(0));
    let (me2, c2) = (Rc::clone(&me), Rc::clone(&count));
    *me.borrow_mut() = Some(bus.subscribe(move |bus, _| {
        *c2.borrow_mut() += 1;
        me2.borrow_mut().take();
        bus.publish(99);
    }));
    bus.publish(1);
    bus.publish(2);
    assert_eq!(*count.borrow(), 1);
    assert_eq!(bus.subscribers(), 0);
}

#[test]
fn a_panicking_handler_leaves_the_bus_usable() {
    let bus = Bus::new();
    let l = log();
    let boom = bus.subscribe(|_, e: &u32| assert_ne!(*e, 13, "unlucky"));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| bus.publish(13)));
    assert!(r.is_err());
    drop(boom);
    let _a = bus.subscribe(recorder(&l, "a"));
    bus.publish(14);
    assert_eq!(*l.borrow(), ["a:14"]);
}
