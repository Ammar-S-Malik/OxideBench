use std::fmt;
use std::rc::Rc;

/// Adding a node under itself or one of its descendants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle;

impl fmt::Display for Cycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a node can't be added under itself")
    }
}

impl std::error::Error for Cycle {}

/// A tree node.
#[derive(Debug)]
pub struct Node {
    value: i64,
}

impl Node {
    #[must_use]
    pub fn new(value: i64) -> Rc<Node> {
        Rc::new(Node { value })
    }

    #[must_use]
    pub fn value(&self) -> i64 {
        self.value
    }

    pub fn set_value(&self, value: i64) {
        let _ = value;
        todo!()
    }

    pub fn add_child(parent: &Rc<Node>, child: Rc<Node>) -> Result<(), Cycle> {
        let _ = (parent, child);
        todo!()
    }

    pub fn detach(node: &Rc<Node>) {
        let _ = node;
        todo!()
    }

    #[must_use]
    pub fn parent(&self) -> Option<Rc<Node>> {
        todo!()
    }

    #[must_use]
    pub fn children(&self) -> Vec<Rc<Node>> {
        todo!()
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn path_to_root(node: &Rc<Node>) -> Vec<i64> {
        let _ = node;
        todo!()
    }

    #[must_use]
    pub fn subtree_sum(&self) -> i64 {
        todo!()
    }
}
