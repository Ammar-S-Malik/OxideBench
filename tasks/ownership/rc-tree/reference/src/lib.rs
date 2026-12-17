//! A tree whose nodes own their children and weakly know their parent.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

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
    value: Cell<i64>,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    #[must_use]
    pub fn new(value: i64) -> Rc<Node> {
        Rc::new(Node {
            value: Cell::new(value),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    #[must_use]
    pub fn value(&self) -> i64 {
        self.value.get()
    }

    pub fn set_value(&self, value: i64) {
        self.value.set(value);
    }

    pub fn add_child(parent: &Rc<Node>, child: Rc<Node>) -> Result<(), Cycle> {
        let mut ancestor = Some(Rc::clone(parent));
        while let Some(a) = ancestor {
            if Rc::ptr_eq(&a, &child) {
                return Err(Cycle);
            }
            ancestor = a.parent();
        }
        Self::detach(&child);
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
        Ok(())
    }

    pub fn detach(node: &Rc<Node>) {
        let old = node.parent.replace(Weak::new());
        if let Some(p) = old.upgrade() {
            p.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, node));
        }
    }

    #[must_use]
    pub fn parent(&self) -> Option<Rc<Node>> {
        self.parent.borrow().upgrade()
    }

    #[must_use]
    pub fn children(&self) -> Vec<Rc<Node>> {
        self.children.borrow().clone()
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        let mut depth = 0;
        let mut up = self.parent();
        while let Some(p) = up {
            depth += 1;
            up = p.parent();
        }
        depth
    }

    #[must_use]
    pub fn path_to_root(node: &Rc<Node>) -> Vec<i64> {
        let mut path = Vec::new();
        let mut cur = Some(Rc::clone(node));
        while let Some(n) = cur {
            path.push(n.value());
            cur = n.parent();
        }
        path
    }

    #[must_use]
    pub fn subtree_sum(&self) -> i64 {
        self.value()
            + self
                .children
                .borrow()
                .iter()
                .map(|c| c.subtree_sum())
                .sum::<i64>()
    }
}
