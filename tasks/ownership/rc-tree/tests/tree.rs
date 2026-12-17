// OXIDEBENCH-CANARY-a19d9b8d236561242ad78e611ed54ec2
use std::rc::Rc;

use rc_tree::{Cycle, Node};

fn values(nodes: &[Rc<Node>]) -> Vec<i64> {
    nodes.iter().map(|n| n.value()).collect()
}

#[test]
fn build_and_walk() {
    let root = Node::new(1);
    let a = Node::new(2);
    let b = Node::new(3);
    let c = Node::new(4);
    Node::add_child(&root, Rc::clone(&a)).unwrap();
    Node::add_child(&root, Rc::clone(&b)).unwrap();
    Node::add_child(&a, Rc::clone(&c)).unwrap();
    assert_eq!(values(&root.children()), [2, 3]);
    assert_eq!(c.depth(), 2);
    assert_eq!(root.depth(), 0);
    assert_eq!(Node::path_to_root(&c), [4, 2, 1]);
    assert_eq!(root.subtree_sum(), 10);
    assert_eq!(c.parent().unwrap().value(), 2);
    c.set_value(40);
    assert_eq!(root.subtree_sum(), 46);
}

#[test]
fn parent_does_not_keep_alive() {
    let root = Node::new(1);
    let child = Node::new(2);
    Node::add_child(&root, Rc::clone(&child)).unwrap();
    assert_eq!(Rc::strong_count(&child), 2);
    assert_eq!(Rc::strong_count(&root), 1);
    let weak_root = Rc::downgrade(&root);
    drop(root);
    assert!(weak_root.upgrade().is_none());
    assert!(child.parent().is_none());
    assert_eq!(Rc::strong_count(&child), 1);
    assert_eq!(child.depth(), 0);
}

#[test]
fn whole_tree_is_freed() {
    let root = Node::new(0);
    let mut weaks = Vec::new();
    let mut last = Rc::clone(&root);
    for i in 1..=5 {
        let n = Node::new(i);
        weaks.push(Rc::downgrade(&n));
        Node::add_child(&last, Rc::clone(&n)).unwrap();
        last = n;
    }
    drop(last);
    assert_eq!(root.subtree_sum(), 15);
    drop(root);
    assert!(weaks.iter().all(|w| w.upgrade().is_none()));
}

#[test]
fn moving_a_child() {
    let p1 = Node::new(1);
    let p2 = Node::new(2);
    let c = Node::new(3);
    Node::add_child(&p1, Rc::clone(&c)).unwrap();
    Node::add_child(&p2, Rc::clone(&c)).unwrap();
    assert!(p1.children().is_empty());
    assert_eq!(values(&p2.children()), [3]);
    assert_eq!(Node::path_to_root(&c), [3, 2]);
    assert_eq!(Rc::strong_count(&c), 2);
}

#[test]
fn detach_clears_both_sides() {
    let root = Node::new(1);
    let a = Node::new(2);
    let b = Node::new(3);
    Node::add_child(&root, Rc::clone(&a)).unwrap();
    Node::add_child(&root, Rc::clone(&b)).unwrap();
    Node::detach(&a);
    assert!(a.parent().is_none());
    assert_eq!(values(&root.children()), [3]);
    Node::detach(&a);
    Node::detach(&root);
    assert_eq!(Rc::strong_count(&a), 1);
}

#[test]
fn cycles_are_rejected() {
    let root = Node::new(1);
    let mid = Node::new(2);
    let leaf = Node::new(3);
    Node::add_child(&root, Rc::clone(&mid)).unwrap();
    Node::add_child(&mid, Rc::clone(&leaf)).unwrap();
    assert_eq!(Node::add_child(&leaf, Rc::clone(&root)), Err(Cycle));
    assert_eq!(Node::add_child(&mid, Rc::clone(&mid)), Err(Cycle));
    assert_eq!(Node::add_child(&leaf, Rc::clone(&mid)), Err(Cycle));
    assert!(root.parent().is_none());
    assert_eq!(Node::path_to_root(&leaf), [3, 2, 1]);
    assert_eq!(values(&mid.children()), [3]);
    Node::add_child(&root, Rc::clone(&leaf)).unwrap();
    assert_eq!(values(&root.children()), [2, 3]);
    assert!(mid.children().is_empty());
}
