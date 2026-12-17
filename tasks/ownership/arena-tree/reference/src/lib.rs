//! A tree stored in a `Vec`, addressed by ids, without `Rc` or `RefCell`.

/// Identifies a node of one tree. Ids of removed nodes stay invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);

struct Node<T> {
    value: T,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

pub struct Tree<T> {
    nodes: Vec<Option<Node<T>>>,
    root: NodeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeError {
    /// The id doesn't name a live node of this tree.
    NoSuchNode,
    /// The root can't be moved or removed.
    IsRoot,
    /// A node can't be moved under itself or one of its descendants.
    Cycle,
}

impl<T> Tree<T> {
    #[must_use]
    pub fn new(root: T) -> Self {
        Self {
            nodes: vec![Some(Node {
                value: root,
                parent: None,
                children: Vec::new(),
            })],
            root: NodeId(0),
        }
    }

    #[must_use]
    pub fn root(&self) -> NodeId {
        self.root
    }

    /// Number of live nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.iter().flatten().count()
    }

    /// Never true: a tree always has its root.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        false
    }

    fn node(&self, id: NodeId) -> Result<&Node<T>, TreeError> {
        self.nodes
            .get(id.0)
            .and_then(Option::as_ref)
            .ok_or(TreeError::NoSuchNode)
    }

    fn node_mut(&mut self, id: NodeId) -> Result<&mut Node<T>, TreeError> {
        self.nodes
            .get_mut(id.0)
            .and_then(Option::as_mut)
            .ok_or(TreeError::NoSuchNode)
    }

    #[must_use]
    pub fn get(&self, id: NodeId) -> Option<&T> {
        self.node(id).ok().map(|n| &n.value)
    }

    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut T> {
        self.node_mut(id).ok().map(|n| &mut n.value)
    }

    #[must_use]
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.node(id).ok()?.parent
    }

    /// Children in insertion order (empty for a missing node).
    #[must_use]
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        self.node(id).map_or(&[], |n| &n.children)
    }

    /// Adds `value` as the last child of `parent`.
    ///
    /// # Errors
    /// `NoSuchNode` if `parent` isn't live.
    pub fn add_child(&mut self, parent: NodeId, value: T) -> Result<NodeId, TreeError> {
        self.node(parent)?;
        let id = NodeId(self.nodes.len());
        self.nodes.push(Some(Node {
            value,
            parent: Some(parent),
            children: Vec::new(),
        }));
        self.node_mut(parent)?.children.push(id);
        Ok(id)
    }

    /// `id`, its parent, and so on up to the root.
    #[must_use]
    pub fn ancestors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut cur = self.node(id).ok().map(|_| id);
        while let Some(c) = cur {
            out.push(c);
            cur = self.parent(c);
        }
        out
    }

    /// `id` and every node below it, parents before children, children in
    /// order (pre-order).
    #[must_use]
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = if self.node(id).is_ok() {
            vec![id]
        } else {
            Vec::new()
        };
        while let Some(n) = stack.pop() {
            out.push(n);
            stack.extend(self.children(n).iter().rev());
        }
        out
    }

    /// Moves `id` (with everything below it) to be the last child of
    /// `new_parent`.
    ///
    /// # Errors
    /// `NoSuchNode`, `IsRoot`, or `Cycle` if `new_parent` is `id` or below it.
    pub fn move_node(&mut self, id: NodeId, new_parent: NodeId) -> Result<(), TreeError> {
        let old_parent = self.node(id)?.parent.ok_or(TreeError::IsRoot)?;
        self.node(new_parent)?;
        if self.ancestors(new_parent).contains(&id) {
            return Err(TreeError::Cycle);
        }
        self.node_mut(old_parent)?.children.retain(|&c| c != id);
        self.node_mut(new_parent)?.children.push(id);
        self.node_mut(id)?.parent = Some(new_parent);
        Ok(())
    }

    /// Removes `id` and everything below it, returning their values in
    /// pre-order.
    ///
    /// # Errors
    /// `NoSuchNode` or `IsRoot`.
    pub fn remove(&mut self, id: NodeId) -> Result<Vec<T>, TreeError> {
        let parent = self.node(id)?.parent.ok_or(TreeError::IsRoot)?;
        self.node_mut(parent)?.children.retain(|&c| c != id);
        let order = self.descendants(id);
        Ok(order
            .into_iter()
            .map(|n| self.nodes[n.0].take().expect("live").value)
            .collect())
    }

    /// Moves every node of `other` into this tree, with `other`'s root
    /// becoming the last child of `parent`. Returns the new id of `other`'s
    /// root.
    ///
    /// # Errors
    /// `NoSuchNode` if `parent` isn't live (then `other` is dropped).
    pub fn graft(&mut self, parent: NodeId, other: Tree<T>) -> Result<NodeId, TreeError> {
        self.node(parent)?;
        let offset = self.nodes.len();
        let shift = |id: NodeId| NodeId(id.0 + offset);
        let other_root = shift(other.root);
        for slot in other.nodes {
            self.nodes.push(slot.map(|n| Node {
                value: n.value,
                parent: Some(n.parent.map_or(parent, shift)),
                children: n.children.into_iter().map(shift).collect(),
            }));
        }
        self.node_mut(parent)?.children.push(other_root);
        Ok(other_root)
    }

    /// Calls `f` on every live value, in id order.
    pub fn for_each_mut(&mut self, mut f: impl FnMut(&mut T)) {
        for n in self.nodes.iter_mut().flatten() {
            f(&mut n.value);
        }
    }

    /// Consumes the tree, returning the values in pre-order from the root.
    #[must_use]
    pub fn into_values(mut self) -> Vec<T> {
        let order = self.descendants(self.root);
        order
            .into_iter()
            .map(|n| self.nodes[n.0].take().expect("live").value)
            .collect()
    }
}
