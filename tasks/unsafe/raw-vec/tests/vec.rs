// OXIDEBENCH-CANARY-c930e02fc798ec74469b92e916425c6b
use std::cell::Cell;
use std::rc::Rc;

use raw_vec::MyVec;

#[derive(Debug, Clone)]
struct Tracked {
    id: u32,
    drops: Rc<Cell<u32>>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn tracked(id: u32, drops: &Rc<Cell<u32>>) -> Tracked {
    Tracked {
        id,
        drops: Rc::clone(drops),
    }
}

fn ids(v: &[Tracked]) -> Vec<u32> {
    v.iter().map(|t| t.id).collect()
}

#[test]
fn push_pop_and_len() {
    let mut v = MyVec::new();
    assert!(v.is_empty());
    assert_eq!(v.capacity(), 0);
    for i in 0..100 {
        v.push(i);
    }
    assert_eq!(v.len(), 100);
    assert!(v.capacity() >= 100);
    assert_eq!(v[57], 57);
    assert_eq!(v.pop(), Some(99));
    assert_eq!(v.len(), 99);
    assert_eq!(v.iter().sum::<i32>(), (0..99).sum());
}

#[test]
fn new_is_const() {
    static EMPTY: MyVec<u8> = MyVec::new();
    assert!(EMPTY.is_empty());
}

#[test]
fn with_capacity_does_not_reallocate() {
    let mut v = MyVec::with_capacity(10);
    assert!(v.capacity() >= 10);
    v.push(String::from("a"));
    let p = v.as_ptr();
    for _ in 0..9 {
        v.push(String::from("b"));
    }
    assert_eq!(v.as_ptr(), p);
    assert_eq!(v.len(), 10);
}

#[test]
fn insert_and_remove() {
    let mut v: MyVec<String> = ["b", "d"].iter().map(|s| (*s).to_owned()).collect();
    v.insert(0, "a".into());
    v.insert(2, "c".into());
    v.insert(4, "e".into());
    assert_eq!(&*v, &["a", "b", "c", "d", "e"]);
    assert_eq!(v.remove(1), "b");
    assert_eq!(v.remove(3), "e");
    assert_eq!(v.remove(0), "a");
    assert_eq!(&*v, &["c", "d"]);
}

#[test]
#[should_panic]
fn insert_past_end_panics() {
    let mut v = MyVec::new();
    v.push(1);
    v.insert(2, 5);
}

#[test]
#[should_panic]
fn remove_past_end_panics() {
    let mut v: MyVec<u8> = MyVec::new();
    v.remove(0);
}

#[test]
fn slices_and_mutation() {
    let mut v: MyVec<i32> = (1..=5).collect();
    v[0] = 10;
    for x in &mut v {
        *x *= 2;
    }
    v.reverse();
    assert_eq!(&*v, &[10, 8, 6, 4, 20]);
    let total: i32 = (&v).into_iter().sum();
    assert_eq!(total, 48);
    assert_eq!(format!("{v:?}"), "[10, 8, 6, 4, 20]");
}

#[test]
fn every_value_dropped_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let mut v = MyVec::new();
        for i in 0..20 {
            v.push(tracked(i, &drops));
        }
        drop(v.remove(3));
        assert_eq!(drops.get(), 1);
        v.truncate(10);
        assert_eq!(drops.get(), 10);
        v.truncate(50);
        assert_eq!(drops.get(), 10);
        drop(v.pop());
        assert_eq!(drops.get(), 11);
        assert_eq!(ids(&v), [0, 1, 2, 4, 5, 6, 7, 8, 9]);
    }
    assert_eq!(drops.get(), 20);
}

#[test]
fn clear_keeps_capacity() {
    let drops = Rc::new(Cell::new(0));
    let mut v = MyVec::new();
    for i in 0..5 {
        v.push(tracked(i, &drops));
    }
    let cap = v.capacity();
    v.clear();
    assert_eq!(drops.get(), 5);
    assert!(v.is_empty());
    assert_eq!(v.capacity(), cap);
    v.push(tracked(9, &drops));
    assert_eq!(ids(&v), [9]);
}

#[test]
fn clone_is_deep() {
    let drops = Rc::new(Cell::new(0));
    let a: MyVec<Tracked> = (0..4).map(|i| tracked(i, &drops)).collect();
    let mut b = a.clone();
    b[0].id = 42;
    assert_eq!(ids(&a), [0, 1, 2, 3]);
    assert_eq!(ids(&b), [42, 1, 2, 3]);
    drop(a);
    drop(b);
    assert_eq!(drops.get(), 8);
}

#[test]
fn into_iter_both_ends_and_partial_drop() {
    let drops = Rc::new(Cell::new(0));
    let v: MyVec<Tracked> = (0..6).map(|i| tracked(i, &drops)).collect();
    let mut it = v.into_iter();
    assert_eq!(it.len(), 6);
    assert_eq!(it.next().map(|t| t.id), Some(0));
    assert_eq!(it.next_back().map(|t| t.id), Some(5));
    assert_eq!(it.size_hint(), (4, Some(4)));
    assert_eq!(drops.get(), 2);
    drop(it);
    assert_eq!(drops.get(), 6);
}

#[test]
fn into_iter_collects_in_order() {
    let mut v = MyVec::new();
    v.extend(["x".to_owned(), "y".to_owned(), "z".to_owned()]);
    let back: Vec<String> = v.into_iter().rev().collect();
    assert_eq!(back, ["z", "y", "x"]);
}

#[test]
fn zero_sized_values() {
    let mut v = MyVec::new();
    assert_eq!(v.capacity(), usize::MAX);
    for _ in 0..1000 {
        v.push(());
    }
    v.insert(500, ());
    assert_eq!(v.len(), 1001);
    assert_eq!(v.remove(0), ());
    assert_eq!(v.into_iter().count(), 1000);
}

#[test]
fn empty_vec_works() {
    let mut v: MyVec<String> = MyVec::default();
    assert_eq!(v.pop(), None);
    assert!(v.is_empty());
    assert_eq!(&*v, &[] as &[String]);
    assert_eq!(v.into_iter().next(), None);
}

#[test]
fn send_and_sync() {
    fn check<T: Send + Sync>() {}
    check::<MyVec<String>>();
    check::<raw_vec::IntoIter<String>>();
    let v: MyVec<u64> = (0..10).collect();
    let total = std::thread::spawn(move || v.iter().sum::<u64>())
        .join()
        .unwrap();
    assert_eq!(total, 45);
}
