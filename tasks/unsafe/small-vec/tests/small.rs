// OXIDEBENCH-CANARY-7704efab0c0ae269b26c22187e7b9791
use std::cell::Cell;
use std::rc::Rc;

use small_vec::SmallVec;

#[derive(Clone)]
struct Tracked(Rc<Cell<u32>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn stays_inline_until_full() {
    let mut v: SmallVec<String, 3> = SmallVec::new();
    assert_eq!(v.capacity(), 3);
    for s in ["a", "b", "c"] {
        v.push(s.to_owned());
    }
    assert!(!v.spilled());
    assert_eq!(v.capacity(), 3);
    assert_eq!(&*v, &["a", "b", "c"]);
    v.push("d".to_owned());
    assert!(v.spilled());
    assert!(v.capacity() >= 4);
    assert_eq!(&*v, &["a", "b", "c", "d"]);
    assert_eq!(v.len(), 4);
}

#[test]
fn stays_spilled_after_popping() {
    let mut v: SmallVec<i32, 2> = (1..=5).collect();
    assert!(v.spilled());
    while v.pop().is_some() {}
    assert!(v.is_empty());
    assert!(v.spilled());
    v.push(9);
    assert_eq!(&*v, &[9]);
}

#[test]
fn pop_and_mutate_inline() {
    let mut v: SmallVec<i32, 4> = SmallVec::default();
    assert_eq!(v.pop(), None);
    v.extend([1, 2, 3]);
    v[0] = 10;
    v.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(&*v, &[10, 3, 2]);
    assert_eq!(v.pop(), Some(2));
    assert_eq!(format!("{v:?}"), "[10, 3]");
}

#[test]
fn zero_capacity_spills_on_first_push() {
    let mut v: SmallVec<u8, 0> = SmallVec::new();
    assert!(!v.spilled());
    assert_eq!(v.capacity(), 0);
    v.push(1);
    assert!(v.spilled());
    assert_eq!(&*v, &[1]);
}

#[test]
fn new_is_const() {
    static EMPTY: SmallVec<u64, 8> = SmallVec::new();
    assert!(EMPTY.is_empty());
}

#[test]
fn drops_every_value_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let mut v: SmallVec<Tracked, 3> = SmallVec::new();
        v.push(Tracked(Rc::clone(&drops)));
        v.push(Tracked(Rc::clone(&drops)));
        drop(v.pop());
        assert_eq!(drops.get(), 1);
    }
    assert_eq!(drops.get(), 2);
    {
        let mut v: SmallVec<Tracked, 2> = SmallVec::new();
        for _ in 0..5 {
            v.push(Tracked(Rc::clone(&drops)));
        }
        assert_eq!(drops.get(), 2);
        drop(v.pop());
        assert_eq!(drops.get(), 3);
    }
    assert_eq!(drops.get(), 7);
}

#[test]
fn clear_drops_and_keeps_mode() {
    let drops = Rc::new(Cell::new(0));
    let mut inline: SmallVec<Tracked, 4> = SmallVec::new();
    inline.extend((0..3).map(|_| Tracked(Rc::clone(&drops))));
    inline.clear();
    assert_eq!(drops.get(), 3);
    assert!(!inline.spilled());
    let mut heap: SmallVec<Tracked, 1> = SmallVec::new();
    heap.extend((0..3).map(|_| Tracked(Rc::clone(&drops))));
    heap.clear();
    assert_eq!(drops.get(), 6);
    assert!(heap.spilled());
    assert!(heap.is_empty());
}

#[test]
fn clone_is_inline_when_it_fits() {
    let drops = Rc::new(Cell::new(0));
    let mut v: SmallVec<Tracked, 3> = SmallVec::new();
    for _ in 0..4 {
        v.push(Tracked(Rc::clone(&drops)));
    }
    v.pop();
    let c = v.clone();
    assert!(v.spilled());
    assert!(!c.spilled());
    assert_eq!(c.len(), 3);
    drop(v);
    drop(c);
    assert_eq!(drops.get(), 7);
}

#[test]
fn zero_sized_values() {
    let mut v: SmallVec<(), 2> = SmallVec::new();
    for _ in 0..10 {
        v.push(());
    }
    assert!(v.spilled());
    assert_eq!(v.len(), 10);
}
