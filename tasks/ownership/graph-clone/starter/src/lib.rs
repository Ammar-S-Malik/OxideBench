//! A shared, mutable graph of `Rc<RefCell<Node>>`, with weak parent links,
//! and a deep clone that keeps its shape.

use std::cell::RefCell;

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
    let _ = label;
    todo!()
}

/// Appends `child` to `parent`'s children and makes `parent` its parent.
/// A node may be the child of several nodes (or of itself).
pub fn add_child(parent: &NodeRef, child: &NodeRef) {
    let _ = (parent, child);
    todo!()
}

/// Labels from `node` up through its parents, stopping at a node without a
/// live parent or before repeating a node.
#[must_use]
pub fn path_to_root(node: &NodeRef) -> Vec<String> {
    let _ = node;
    todo!()
}

/// Number of distinct nodes reachable from `root` through children,
/// `root` included.
#[must_use]
pub fn reachable_count(root: &NodeRef) -> usize {
    let _ = root;
    todo!()
}

/// Copies every node reachable from `root`. Nodes reached by several paths
/// are copied once, and cycles become cycles in the copy. A copied node's
/// parent is the copy of its parent if that was copied too, otherwise none.
#[must_use]
pub fn deep_clone(root: &NodeRef) -> NodeRef {
    let _ = root;
    todo!()
}

/// Removes every link from `node`'s parent to `node` and clears its
/// parent. Returns whether it had a live parent.
pub fn detach(node: &NodeRef) -> bool {
    let _ = node;
    todo!()
}

/// Clears every node's children reachable from `root`, so a graph with
/// cycles can be freed. Returns how many nodes were visited.
pub fn clear_all(root: &NodeRef) -> usize {
    let _ = root;
    todo!()
}
