// OXIDEBENCH-CANARY-b18572eaa5844ffc913675f13ba9b1e3
use std::cell::Cell;
use std::rc::Rc;

use ring_buffer::RingBuffer;

/// Counts how many times values with this tracker are dropped.
#[derive(Debug)]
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

#[test]
fn fifo_order_and_wraparound() {
    let mut r: RingBuffer<String, 3> = RingBuffer::new();
    for s in ["a", "b", "c"] {
        r.push(s.to_string()).unwrap();
    }
    assert_eq!(r.push("d".to_string()), Err("d".to_string()));
    assert_eq!(r.pop().as_deref(), Some("a"));
    r.push("d".to_string()).unwrap();
    assert_eq!(r.pop().as_deref(), Some("b"));
    r.push("e".to_string()).unwrap();
    let seen: Vec<&str> = r.iter().map(String::as_str).collect();
    assert_eq!(seen, ["c", "d", "e"]);
    assert_eq!(r.peek().map(String::as_str), Some("c"));
    assert_eq!(r.len(), 3);
    assert!(r.is_full());
}

#[test]
fn empty_buffer() {
    let mut r: RingBuffer<u8, 4> = RingBuffer::default();
    assert!(r.is_empty());
    assert_eq!(r.capacity(), 4);
    assert_eq!(r.pop(), None);
    assert_eq!(r.peek(), None);
    assert_eq!(r.iter().count(), 0);
}

#[test]
fn new_is_const() {
    static EMPTY: RingBuffer<u64, 8> = RingBuffer::new();
    assert!(EMPTY.is_empty());
}

#[test]
fn overwrite_returns_oldest() {
    let mut r: RingBuffer<u32, 2> = RingBuffer::new();
    assert_eq!(r.push_overwrite(1), None);
    assert_eq!(r.push_overwrite(2), None);
    assert_eq!(r.push_overwrite(3), Some(1));
    assert_eq!(r.push_overwrite(4), Some(2));
    assert_eq!(r.iter().copied().collect::<Vec<_>>(), [3, 4]);
}

#[test]
fn zero_capacity() {
    let mut r: RingBuffer<String, 0> = RingBuffer::new();
    assert!(r.is_empty());
    assert!(r.is_full());
    assert_eq!(r.push("x".into()), Err("x".into()));
    assert_eq!(r.push_overwrite("y".into()), Some("y".into()));
    assert_eq!(r.pop(), None);
    assert_eq!(r.iter().count(), 0);
}

#[test]
fn zero_sized_values() {
    let mut r: RingBuffer<(), 3> = RingBuffer::new();
    for _ in 0..10 {
        r.push_overwrite(());
    }
    assert_eq!(r.len(), 3);
    assert_eq!(r.pop(), Some(()));
}

#[test]
fn every_value_dropped_exactly_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let mut r: RingBuffer<Tracked, 3> = RingBuffer::new();
        for id in 0..3 {
            r.push(tracked(id, &drops)).unwrap();
        }
        let rejected = r.push(tracked(9, &drops)).unwrap_err();
        assert_eq!(rejected.id, 9);
        drop(rejected);
        assert_eq!(drops.get(), 1);

        let popped = r.pop().unwrap();
        assert_eq!(popped.id, 0);
        drop(popped);
        assert_eq!(drops.get(), 2);

        let evicted = r.push_overwrite(tracked(3, &drops));
        assert!(evicted.is_none());
        let evicted = r.push_overwrite(tracked(4, &drops)).unwrap();
        assert_eq!(evicted.id, 1);
        drop(evicted);
        assert_eq!(drops.get(), 3);

        let ids: Vec<u32> = r.iter().map(|t| t.id).collect();
        assert_eq!(ids, [2, 3, 4]);
        // The buffer goes out of scope holding 2, 3 and 4.
    }
    assert_eq!(drops.get(), 6);
}

#[test]
fn clear_drops_everything_and_buffer_is_reusable() {
    let drops = Rc::new(Cell::new(0));
    let mut r: RingBuffer<Tracked, 4> = RingBuffer::new();
    for round in 0..3 {
        for id in 0..3 {
            r.push(tracked(round * 10 + id, &drops)).unwrap();
        }
        r.pop();
        r.clear();
        assert!(r.is_empty());
    }
    assert_eq!(drops.get(), 9);
    r.push(tracked(99, &drops)).unwrap();
    assert_eq!(r.peek().map(|t| t.id), Some(99));
}

#[test]
fn heap_values_survive_many_wraps() {
    let mut r: RingBuffer<Vec<u32>, 5> = RingBuffer::new();
    for i in 0..100 {
        r.push_overwrite(vec![i; 3]);
        if i % 7 == 0 {
            r.pop();
        }
    }
    let firsts: Vec<u32> = r.iter().map(|v| v[0]).collect();
    assert_eq!(firsts, [95, 96, 97, 98, 99]);
}
