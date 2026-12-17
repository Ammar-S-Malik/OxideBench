// OXIDEBENCH-CANARY-f886bf8045be2c3e403b24f87fdd02b6
use std::cell::Cell;
use std::rc::Rc;

use typed_arena::Arena;

struct Tracked(Rc<Cell<u32>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn many_live_references() {
    let arena = Arena::new();
    let mut refs: Vec<&Cell<u32>> = Vec::new();
    for i in 0..100 {
        refs.push(arena.alloc(Cell::new(i)));
    }
    for r in &refs {
        r.set(r.get() * 2);
    }
    assert_eq!(refs[0].get(), 0);
    assert_eq!(refs[99].get(), 198);
    assert_eq!(arena.len(), 100);
    assert!(!arena.is_empty());
}

#[test]
fn values_never_move() {
    let arena = Arena::new();
    let first = arena.alloc(String::from("first"));
    let addr: *const String = first;
    for i in 0..200 {
        arena.alloc(i.to_string());
    }
    assert_eq!(std::ptr::from_ref(first), addr);
    assert_eq!(first, "first");
}

#[test]
fn allocation_order_is_kept() {
    let mut arena = Arena::default();
    assert!(arena.is_empty());
    for i in 0..50 {
        arena.alloc(i);
    }
    for v in arena.iter_mut() {
        *v += 1000;
    }
    let all = arena.into_vec();
    assert_eq!(all, (1000..1050).collect::<Vec<_>>());
}

#[test]
fn drops_every_value_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let arena = Arena::new();
        for _ in 0..30 {
            arena.alloc(Tracked(Rc::clone(&drops)));
        }
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 30);

    let arena = Arena::new();
    for _ in 0..10 {
        arena.alloc(Tracked(Rc::clone(&drops)));
    }
    let v = arena.into_vec();
    assert_eq!(drops.get(), 30);
    drop(v);
    assert_eq!(drops.get(), 40);
}

struct Node<'a> {
    name: &'static str,
    next: Cell<Option<&'a Node<'a>>>,
}

#[test]
fn cyclic_graph() {
    let arena = Arena::new();
    let a: &Node = arena.alloc(Node {
        name: "a",
        next: Cell::new(None),
    });
    let b: &Node = arena.alloc(Node {
        name: "b",
        next: Cell::new(Some(a)),
    });
    let c: &Node = arena.alloc(Node {
        name: "c",
        next: Cell::new(Some(b)),
    });
    a.next.set(Some(c));
    let mut names = Vec::new();
    let mut n = a;
    for _ in 0..6 {
        names.push(n.name);
        n = n.next.get().unwrap();
    }
    assert_eq!(names, ["a", "c", "b", "a", "c", "b"]);
}

#[test]
fn zero_sized_values() {
    let arena = Arena::new();
    let units: Vec<&()> = (0..20).map(|_| arena.alloc(())).collect();
    assert_eq!(units.len(), 20);
    assert_eq!(arena.len(), 20);
}
