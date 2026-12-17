//! A tree stored in a `Vec`, addressed by ids, without `Rc` or `RefCell`.

/// Identifies a node of one tree. Ids of removed nodes stay invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);

pub struct Tree<T> {
    _todo: std::marker::PhantomData<T>,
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
        let _ = root;
        todo!()
    }

    #[must_use]
    pub fn root(&self) -> NodeId {
        todo!()
    }

    /// Number of live nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Never true: a tree always has its root.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn get(&self, id: NodeId) -> Option<&T> {
        let _ = id;
        todo!()
    }

    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut T> {
        let _ = id;
        todo!()
    }

    #[must_use]
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        let _ = id;
        todo!()
    }

    /// Children in insertion order (empty for a missing node).
    #[must_use]
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        let _ = id;
        todo!()
    }

    /// Adds `value` as the last child of `parent`.
    ///
    /// # Errors
    /// `NoSuchNode` if `parent` isn't live.
    pub fn add_child(&mut self, parent: NodeId, value: T) -> Result<NodeId, TreeError> {
        let _ = (parent, value);
        todo!()
    }

    /// `id`, its parent, and so on up to the root.
    #[must_use]
    pub fn ancestors(&self, id: NodeId) -> Vec<NodeId> {
        let _ = id;
        todo!()
    }

    /// `id` and every node below it, parents before children, children in
    /// order (pre-order).
    #[must_use]
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        let _ = id;
        todo!()
    }

    /// Moves `id` (with everything below it) to be the last child of
    /// `new_parent`.
    ///
    /// # Errors
    /// `NoSuchNode`, `IsRoot`, or `Cycle` if `new_parent` is `id` or below it.
    pub fn move_node(&mut self, id: NodeId, new_parent: NodeId) -> Result<(), TreeError> {
        let _ = (id, new_parent);
        todo!()
    }

    /// Removes `id` and everything below it, returning their values in
    /// pre-order.
    ///
    /// # Errors
    /// `NoSuchNode` or `IsRoot`.
    pub fn remove(&mut self, id: NodeId) -> Result<Vec<T>, TreeError> {
        let _ = id;
        todo!()
    }

    /// Moves every node of `other` into this tree, with `other`'s root
    /// becoming the last child of `parent`. Returns the new id of `other`'s
    /// root.
    ///
    /// # Errors
    /// `NoSuchNode` if `parent` isn't live (then `other` is dropped).
    pub fn graft(&mut self, parent: NodeId, other: Tree<T>) -> Result<NodeId, TreeError> {
        let _ = (parent, other);
        todo!()
    }

    /// Calls `f` on every live value, in id order.
    pub fn for_each_mut(&mut self, f: impl FnMut(&mut T)) {
        let _ = f;
        todo!()
    }

    /// Consumes the tree, returning the values in pre-order from the root.
    #[must_use]
    pub fn into_values(self) -> Vec<T> {
        todo!()
    }
}
