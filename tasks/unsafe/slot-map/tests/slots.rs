// OXIDEBENCH-CANARY-c8c237f3561924b159bb7d3a621c8a31
use std::cell::Cell;
use std::rc::Rc;

use slot_map::{Key, SlotMap};

struct Tracked(Rc<Cell<usize>>, u32);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn insert_get_remove() {
    let mut m = SlotMap::new();
    assert!(m.is_empty());
    let a = m.insert("a".to_string());
    let b = m.insert("b".to_string());
    assert_eq!(m.len(), 2);
    assert_eq!(m.get(a).map(String::as_str), Some("a"));
    m.get_mut(b).unwrap().push('!');
    assert_eq!(m.remove(b).as_deref(), Some("b!"));
    assert_eq!(m.remove(b), None);
    assert!(!m.contains(b));
    assert_eq!(m.get(b), None);
    assert_eq!(m.len(), 1);
}

#[test]
fn stale_keys_never_reach_new_values() {
    let mut m = SlotMap::new();
    let old = m.insert(1);
    m.remove(old);
    let new = m.insert(2);
    assert_ne!(old, new);
    assert_eq!(m.capacity(), 1, "the slot is reused");
    assert_eq!(m.get(old), None);
    assert!(m.get_mut(old).is_none());
    assert_eq!(m.remove(old), None);
    assert_eq!(m.get(new), Some(&2));
    for _ in 0..1000 {
        let k = m.insert(0);
        assert_eq!(m.remove(k), Some(0));
        assert_eq!(m.get(old), None);
    }
}

#[test]
fn most_recently_freed_slot_is_reused_first() {
    let mut m = SlotMap::new();
    let keys: Vec<Key> = (0..5).map(|i| m.insert(i)).collect();
    m.remove(keys[1]);
    m.remove(keys[3]);
    m.insert(30);
    m.insert(10);
    m.insert(50);
    let order: Vec<i32> = m.iter().map(|(_, v)| *v).collect();
    assert_eq!(order, [0, 10, 2, 30, 4, 50]);
    assert_eq!(m.capacity(), 6);
}

#[test]
fn two_mutable_entries() {
    let mut m = SlotMap::new();
    let a = m.insert(vec![1]);
    let b = m.insert(vec![2]);
    {
        let (x, y) = m.get2_mut(a, b).unwrap();
        x.append(y);
    }
    assert_eq!(m.get(a), Some(&vec![1, 2]));
    assert_eq!(m.get(b), Some(&vec![]));
    assert!(m.get2_mut(a, a).is_none());
    m.remove(b);
    assert!(m.get2_mut(a, b).is_none());
    assert!(m.get2_mut(b, a).is_none());
}

#[test]
fn iteration_and_retain() {
    let mut m = SlotMap::new();
    let keys: Vec<Key> = (0..10).map(|i| m.insert(i)).collect();
    for (_, v) in m.iter_mut() {
        *v *= 10;
    }
    m.retain(|k, v| {
        *v += 1;
        k != keys[0] && *v % 20 == 1
    });
    let left: Vec<(Key, i32)> = m.iter().map(|(k, v)| (k, *v)).collect();
    assert_eq!(
        left,
        [(keys[2], 21), (keys[4], 41), (keys[6], 61), (keys[8], 81)]
    );
    assert_eq!(m.len(), 4);
    m.clear();
    assert!(m.is_empty());
    assert!(keys.iter().all(|&k| !m.contains(k)));
    assert_eq!(m.iter().count(), 0);
}

#[test]
fn values_are_dropped_exactly_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let mut m = SlotMap::new();
        let keys: Vec<Key> = (0..6)
            .map(|i| m.insert(Tracked(Rc::clone(&drops), i)))
            .collect();
        let taken = m.remove(keys[0]).unwrap();
        assert_eq!(taken.1, 0);
        drop(taken);
        assert_eq!(drops.get(), 1);
        m.retain(|_, t| t.1 % 2 == 0);
        assert_eq!(drops.get(), 4);
        let k = m.insert(Tracked(Rc::clone(&drops), 99));
        assert_eq!(m.get(k).unwrap().1, 99);
        let copy_count = m.len();
        assert_eq!(copy_count, 3);
    }
    assert_eq!(drops.get(), 7);
}

#[test]
fn clone_is_deep_and_keeps_keys() {
    let mut m = SlotMap::new();
    let a = m.insert(String::from("x"));
    let b = m.insert(String::from("y"));
    m.remove(a);
    let mut c = m.clone();
    c.get_mut(b).unwrap().push('!');
    assert_eq!(m.get(b).unwrap(), "y");
    assert_eq!(c.get(b).unwrap(), "y!");
    assert!(!c.contains(a));
    let n = c.insert(String::from("z"));
    let n2 = m.insert(String::from("z"));
    assert_eq!(n, n2, "free list is cloned too");
}

#[test]
fn panicking_retain_does_not_double_drop() {
    let drops = Rc::new(Cell::new(0));
    let mut m = SlotMap::new();
    for i in 0..4 {
        m.insert(Tracked(Rc::clone(&drops), i));
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        m.retain(|_, t| {
            assert!(t.1 != 2, "stop");
            t.1 != 0
        });
    }));
    assert!(r.is_err());
    assert_eq!(drops.get(), 1);
    assert_eq!(m.len(), 3);
    drop(m);
    assert_eq!(drops.get(), 4);
}

#[test]
fn zero_sized_values() {
    let mut m = SlotMap::new();
    let a = m.insert(());
    let b = m.insert(());
    assert_eq!(m.remove(a), Some(()));
    assert_eq!(m.get(b), Some(&()));
    assert_eq!(m.len(), 1);
}
