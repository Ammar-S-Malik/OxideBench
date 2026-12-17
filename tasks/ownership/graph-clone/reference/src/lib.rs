//! A shared, mutable graph of `Rc<RefCell<Node>>`, with weak parent links,
//! and a deep clone that keeps its shape.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

pub type NodeRef = Rc<RefCell<Node>>;

#[derive(Debug, Default)]
pub struct Node {
    pub label: String,
    pub children: Vec<NodeRef>,
    /// The node this one was most recently added under, if it still exists.
    pub parent: Weak<RefCell<Node>>,
}

#[must_use]
pub fn new_node(label: &str) -> NodeRef {
    Rc::new(RefCell::new(Node {
        label: label.to_string(),
        ..Node::default()
    }))
}

/// Appends `child` to `parent`'s children and makes `parent` its parent.
/// A node may be the child of several nodes (or of itself).
pub fn add_child(parent: &NodeRef, child: &NodeRef) {
    parent.borrow_mut().children.push(Rc::clone(child));
    child.borrow_mut().parent = Rc::downgrade(parent);
}

/// Labels from `node` up through its parents, stopping at a node without a
/// live parent or before repeating a node.
#[must_use]
pub fn path_to_root(node: &NodeRef) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut cur = Some(Rc::clone(node));
    while let Some(n) = cur {
        if !seen.insert(Rc::as_ptr(&n)) {
            break;
        }
        out.push(n.borrow().label.clone());
        cur = n.borrow().parent.upgrade();
    }
    out
}

/// Number of distinct nodes reachable from `root` through children,
/// `root` included.
#[must_use]
pub fn reachable_count(root: &NodeRef) -> usize {
    let mut seen = HashSet::new();
    let mut stack = vec![Rc::clone(root)];
    while let Some(n) = stack.pop() {
        if seen.insert(Rc::as_ptr(&n)) {
            stack.extend(n.borrow().children.iter().cloned());
        }
    }
    seen.len()
}

/// Copies every node reachable from `root`. Nodes reached by several paths
/// are copied once, and cycles become cycles in the copy. A copied node's
/// parent is the copy of its parent if that was copied too, otherwise none.
#[must_use]
pub fn deep_clone(root: &NodeRef) -> NodeRef {
    let mut map: HashMap<*const RefCell<Node>, NodeRef> = HashMap::new();
    let mut order = Vec::new();
    let mut stack = vec![Rc::clone(root)];
    while let Some(n) = stack.pop() {
        let key = Rc::as_ptr(&n);
        if map.contains_key(&key) {
            continue;
        }
        map.insert(key, new_node(&n.borrow().label));
        stack.extend(n.borrow().children.iter().rev().cloned());
        order.push(n);
    }
    for old in &order {
        let new = &map[&Rc::as_ptr(old)];
        let old = old.borrow();
        let children: Vec<NodeRef> = old
            .children
            .iter()
            .map(|c| Rc::clone(&map[&Rc::as_ptr(c)]))
            .collect();
        let parent = old
            .parent
            .upgrade()
            .and_then(|p| map.get(&Rc::as_ptr(&p)))
            .map_or_else(Weak::new, Rc::downgrade);
        let mut new = new.borrow_mut();
        new.children = children;
        new.parent = parent;
    }
    Rc::clone(&map[&Rc::as_ptr(root)])
}

/// Removes every link from `node`'s parent to `node` and clears its
/// parent. Returns whether it had a live parent.
pub fn detach(node: &NodeRef) -> bool {
    let parent = node.borrow().parent.upgrade();
    let Some(parent) = parent else {
        return false;
    };
    parent
        .borrow_mut()
        .children
        .retain(|c| !Rc::ptr_eq(c, node));
    node.borrow_mut().parent = Weak::new();
    true
}

/// Clears every node's children reachable from `root`, so a graph with
/// cycles can be freed. Returns how many nodes were visited.
pub fn clear_all(root: &NodeRef) -> usize {
    let mut seen = HashSet::new();
    let mut stack = vec![Rc::clone(root)];
    while let Some(n) = stack.pop() {
        if seen.insert(Rc::as_ptr(&n)) {
            let children = std::mem::take(&mut n.borrow_mut().children);
            stack.extend(children);
        }
    }
    seen.len()
}
