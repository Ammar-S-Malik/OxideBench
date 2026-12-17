// OXIDEBENCH-CANARY-4d1a06be92f283dce936888825b43584
use std::cell::Cell;
use std::rc::Rc;

use cursor_list::List;

fn items(l: &List<i32>) -> Vec<i32> {
    l.iter().copied().collect()
}

struct Tracked(Rc<Cell<u32>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn push_and_pop_both_ends() {
    let mut l = List::new();
    assert!(l.is_empty());
    l.push_back(2);
    l.push_back(3);
    l.push_front(1);
    assert_eq!(l.len(), 3);
    assert_eq!(l.front(), Some(&1));
    assert_eq!(l.back(), Some(&3));
    assert_eq!(l.pop_back(), Some(3));
    assert_eq!(l.pop_front(), Some(1));
    assert_eq!(l.pop_front(), Some(2));
    assert_eq!(l.pop_front(), None);
    assert_eq!(l.pop_back(), None);
    assert_eq!(l.front(), None);
    l.push_front(7);
    assert_eq!(l.back(), Some(&7));
}

#[test]
fn iterates_both_ways() {
    let l: List<i32> = (1..=5).collect();
    assert_eq!(items(&l), [1, 2, 3, 4, 5]);
    let rev: Vec<i32> = l.iter().rev().copied().collect();
    assert_eq!(rev, [5, 4, 3, 2, 1]);
    let mut it = l.iter();
    assert_eq!(it.len(), 5);
    assert_eq!(it.next(), Some(&1));
    assert_eq!(it.next_back(), Some(&5));
    assert_eq!(it.next(), Some(&2));
    assert_eq!(it.next_back(), Some(&4));
    assert_eq!(it.len(), 1);
    assert_eq!(it.next(), Some(&3));
    assert_eq!(it.next_back(), None);
    assert_eq!((&l).into_iter().sum::<i32>(), 15);
    assert_eq!(format!("{l:?}"), "[1, 2, 3, 4, 5]");
}

#[test]
fn iter_mut_changes_values() {
    let mut l: List<i32> = (1..=4).collect();
    for x in l.iter_mut() {
        *x *= 10;
    }
    if let Some(last) = l.iter_mut().next_back() {
        *last += 1;
    }
    assert_eq!(items(&l), [10, 20, 30, 41]);
}

#[test]
fn cursor_walks_through_the_ghost() {
    let mut l: List<i32> = (1..=3).collect();
    let mut c = l.cursor_front_mut();
    assert_eq!(c.index(), Some(0));
    assert_eq!(c.current(), Some(&mut 1));
    c.move_next();
    c.move_next();
    assert_eq!(c.current(), Some(&mut 3));
    assert_eq!(c.index(), Some(2));
    c.move_next();
    assert_eq!(c.current(), None);
    assert_eq!(c.index(), None);
    c.move_next();
    assert_eq!(c.current(), Some(&mut 1));
    c.move_prev();
    assert_eq!(c.current(), None);
    c.move_prev();
    assert_eq!(c.current(), Some(&mut 3));
    assert_eq!(c.index(), Some(2));
    c.move_prev();
    assert_eq!(c.index(), Some(1));
}

#[test]
fn cursor_on_empty_list() {
    let mut l: List<i32> = List::new();
    let mut c = l.cursor_front_mut();
    assert_eq!(c.current(), None);
    assert_eq!(c.remove_current(), None);
    c.move_next();
    c.move_prev();
    assert_eq!(c.current(), None);
    c.insert_after(2);
    c.insert_before(3);
    c.insert_after(1);
    assert_eq!(c.current(), None);
    c.move_next();
    assert_eq!(c.current(), Some(&mut 1));
    assert_eq!(items(&l), [1, 2, 3]);
    assert_eq!(l.len(), 3);
}

#[test]
fn cursor_inserts_around_current() {
    let mut l: List<i32> = [10, 20, 30].into_iter().collect();
    let mut c = l.cursor_front_mut();
    c.move_next();
    c.insert_before(15);
    assert_eq!(c.current(), Some(&mut 20));
    assert_eq!(c.index(), Some(2));
    c.insert_after(25);
    assert_eq!(c.index(), Some(2));
    c.move_next();
    assert_eq!(c.current(), Some(&mut 25));
    assert_eq!(c.index(), Some(3));
    *c.current().unwrap() += 1;
    assert_eq!(items(&l), [10, 15, 20, 26, 30]);
    assert_eq!(l.front(), Some(&10));
    assert_eq!(l.back(), Some(&30));
}

#[test]
fn cursor_inserts_at_the_ends() {
    let mut l: List<i32> = [2, 3].into_iter().collect();
    let mut c = l.cursor_front_mut();
    c.insert_before(1);
    c.move_next();
    c.insert_after(4);
    assert_eq!(c.current(), Some(&mut 3));
    assert_eq!(items(&l), [1, 2, 3, 4]);
    assert_eq!(l.front(), Some(&1));
    assert_eq!(l.back(), Some(&4));
    assert_eq!(l.iter().rev().copied().collect::<Vec<_>>(), [4, 3, 2, 1]);
}

#[test]
fn cursor_removes() {
    let mut l: List<i32> = (1..=5).collect();
    let mut c = l.cursor_front_mut();
    assert_eq!(c.remove_current(), Some(1));
    assert_eq!(c.current(), Some(&mut 2));
    assert_eq!(c.index(), Some(0));
    c.move_next();
    c.move_next();
    assert_eq!(c.remove_current(), Some(4));
    assert_eq!(c.current(), Some(&mut 5));
    assert_eq!(c.index(), Some(2));
    assert_eq!(c.remove_current(), Some(5));
    assert_eq!(c.current(), None);
    c.move_prev();
    assert_eq!(c.current(), Some(&mut 3));
    assert_eq!(items(&l), [2, 3]);
    assert_eq!(l.back(), Some(&3));
    assert_eq!(l.iter().rev().copied().collect::<Vec<_>>(), [3, 2]);
    assert_eq!(l.len(), 2);
}

#[test]
fn removing_everything_with_a_cursor() {
    let mut l: List<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
    let mut c = l.cursor_front_mut();
    let mut out = Vec::new();
    while let Some(s) = c.remove_current() {
        out.push(s);
    }
    assert_eq!(out, ["a", "b", "c"]);
    assert!(l.is_empty());
    assert_eq!(l.front(), None);
    assert_eq!(l.back(), None);
    l.push_back("d".into());
    assert_eq!(l.iter().collect::<Vec<_>>(), ["d"]);
}

#[test]
fn drops_every_value_once() {
    let drops = Rc::new(Cell::new(0));
    {
        let mut l = List::new();
        for _ in 0..6 {
            l.push_back(Tracked(Rc::clone(&drops)));
        }
        drop(l.pop_front());
        let mut c = l.cursor_front_mut();
        c.move_next();
        drop(c.remove_current());
        assert_eq!(drops.get(), 2);
    }
    assert_eq!(drops.get(), 6);
}

#[test]
fn send_and_sync() {
    fn check<T: Send + Sync>() {}
    check::<List<String>>();
    let l: List<u32> = (1..=4).collect();
    let sum = std::thread::spawn(move || l.iter().sum::<u32>())
        .join()
        .unwrap();
    assert_eq!(sum, 10);
}
