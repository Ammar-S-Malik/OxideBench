// OXIDEBENCH-CANARY-d9901923ec0117392288d8fd53e38dd2
use std::cell::{Cell, RefCell};

use rc_lite::{Rc, Weak};

struct DropCount<'a>(&'a Cell<u32>, u32);

impl Drop for DropCount<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn new_clone_and_counts() {
    let a = Rc::new(String::from("hi"));
    assert_eq!(*a, "hi");
    assert_eq!(Rc::strong_count(&a), 1);
    assert_eq!(Rc::weak_count(&a), 0);
    let b = Rc::clone(&a);
    assert_eq!(Rc::strong_count(&a), 2);
    assert!(Rc::ptr_eq(&a, &b));
    assert!(!Rc::ptr_eq(&a, &Rc::new(String::from("hi"))));
    drop(b);
    assert_eq!(Rc::strong_count(&a), 1);
    assert_eq!(a.len(), 2);
}

#[test]
fn value_dropped_once_with_last_strong() {
    let drops = Cell::new(0);
    let a = Rc::new(DropCount(&drops, 1));
    let b = a.clone();
    let c = b.clone();
    drop(a);
    drop(c);
    assert_eq!(drops.get(), 0);
    assert_eq!(b.1, 1);
    drop(b);
    assert_eq!(drops.get(), 1);
}

#[test]
fn weak_upgrade_and_expiry() {
    let drops = Cell::new(0);
    let a = Rc::new(DropCount(&drops, 5));
    let w = Rc::downgrade(&a);
    assert_eq!(Rc::weak_count(&a), 1);
    assert_eq!(w.strong_count(), 1);
    {
        let up = w.upgrade().expect("still alive");
        assert_eq!(up.1, 5);
        assert_eq!(Rc::strong_count(&a), 2);
    }
    let w2 = w.clone();
    assert_eq!(Rc::weak_count(&a), 2);
    drop(a);
    assert_eq!(drops.get(), 1, "value dropped while weak handles remain");
    assert!(w.upgrade().is_none());
    assert!(w2.upgrade().is_none());
    assert_eq!(w.strong_count(), 0);
}

#[test]
fn weak_new_never_upgrades() {
    let w: Weak<u8> = Weak::new();
    assert!(w.upgrade().is_none());
    assert_eq!(w.strong_count(), 0);
    let w2 = w.clone();
    drop(w);
    assert!(w2.upgrade().is_none());
    let d: Weak<String> = Weak::default();
    assert!(d.upgrade().is_none());
}

#[test]
fn get_mut_requires_unique_handle() {
    let mut a = Rc::new(vec![1, 2]);
    Rc::get_mut(&mut a).unwrap().push(3);
    assert_eq!(*a, [1, 2, 3]);
    let b = a.clone();
    assert!(Rc::get_mut(&mut a).is_none());
    drop(b);
    let w = Rc::downgrade(&a);
    assert!(
        Rc::get_mut(&mut a).is_none(),
        "a weak handle blocks get_mut"
    );
    drop(w);
    assert!(Rc::get_mut(&mut a).is_some());
}

#[test]
fn try_unwrap_moves_value_out() {
    let drops = Cell::new(0);
    let a = Rc::new(DropCount(&drops, 3));
    let b = a.clone();
    let a = Rc::try_unwrap(a).map(|_| ()).unwrap_err();
    drop(b);
    let w = Rc::downgrade(&a);
    let inner = Rc::try_unwrap(a).ok().expect("unique strong handle");
    assert_eq!(inner.1, 3);
    assert_eq!(drops.get(), 0, "value moved out, not dropped");
    assert!(w.upgrade().is_none());
    drop(inner);
    assert_eq!(drops.get(), 1);
    drop(w);
    assert_eq!(drops.get(), 1);
}

#[test]
fn make_mut_clones_when_shared() {
    let mut a = Rc::new(String::from("one"));
    let b = a.clone();
    Rc::make_mut(&mut a).push_str(" two");
    assert_eq!(*a, "one two");
    assert_eq!(*b, "one");
    assert!(!Rc::ptr_eq(&a, &b));
    assert_eq!(Rc::strong_count(&b), 1);
    let before = &*a as *const String;
    Rc::make_mut(&mut a).push('!');
    assert_eq!(
        &*a as *const String, before,
        "unique handle is edited in place"
    );
    let w = Rc::downgrade(&a);
    Rc::make_mut(&mut a).push('?');
    assert_eq!(*a, "one two!?");
    assert!(
        w.upgrade().is_none(),
        "the old allocation lost its only strong handle"
    );
}

struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

#[test]
fn tree_with_weak_parent_links_frees_everything() {
    let root = Rc::new(Node {
        name: "root",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    for name in ["a", "b"] {
        let child = Rc::new(Node {
            name,
            parent: RefCell::new(Rc::downgrade(&root)),
            children: RefCell::new(Vec::new()),
        });
        root.children.borrow_mut().push(child);
    }
    let a = Rc::clone(&root.children.borrow()[0]);
    assert_eq!(a.parent.borrow().upgrade().unwrap().name, "root");
    assert_eq!(Rc::weak_count(&root), 2);
    drop(root);
    assert!(a.parent.borrow().upgrade().is_none());
    assert_eq!(Rc::strong_count(&a), 1);
    assert!(a.children.borrow().is_empty());
}

#[test]
fn many_handles_in_any_order() {
    let drops = Cell::new(0);
    let a = Rc::new(DropCount(&drops, 0));
    let mut strongs: Vec<_> = (0..10).map(|_| a.clone()).collect();
    let mut weaks: Vec<_> = (0..10).map(|_| Rc::downgrade(&a)).collect();
    drop(a);
    while let (Some(s), Some(w)) = (strongs.pop(), weaks.pop()) {
        drop(w);
        drop(s);
        if !strongs.is_empty() {
            assert!(weaks[0].upgrade().is_some());
        }
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn zero_sized_values() {
    let a = Rc::new(());
    let w = Rc::downgrade(&a);
    let b = a.clone();
    assert!(Rc::ptr_eq(&a, &b));
    drop(a);
    drop(b);
    assert!(w.upgrade().is_none());
}
