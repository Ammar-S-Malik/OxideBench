//! A tree of named nodes, each owning its children directly (`Vec<Node>`):
//! no `Rc`, no `RefCell`, no arena, no `unsafe`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub size: u64,
    pub children: Vec<Node>,
}

impl Node {
    #[must_use]
    pub fn new(name: &str, size: u64) -> Self {
        Self {
            name: name.to_string(),
            size,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn with(mut self, child: Node) -> Self {
        self.children.push(child);
        self
    }

    /// The node at `path` (child names from this node; empty is this node).
    #[must_use]
    pub fn find(&self, path: &[&str]) -> Option<&Node> {
        let _ = path;
        todo!()
    }

    /// Like `find`, but mutable.
    pub fn find_mut(&mut self, path: &[&str]) -> Option<&mut Node> {
        let _ = path;
        todo!()
    }

    /// The node at `path`, creating any missing nodes on the way with size 0.
    pub fn ensure(&mut self, path: &[&str]) -> &mut Node {
        let _ = path;
        todo!()
    }

    /// This node's size plus every descendant's.
    #[must_use]
    pub fn total(&self) -> u64 {
        todo!()
    }

    /// Paths (names joined by `/`, starting with this node's name) of every
    /// node, depth first, parents before children, children in order.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        todo!()
    }

    /// Calls `f` on every node, parents before children, letting it change
    /// each one. `f` also gets the node's depth (this node is 0).
    pub fn walk_mut(&mut self, f: &mut impl FnMut(&mut Node, usize)) {
        let _ = f;
        todo!()
    }

    /// Removes every descendant for which `keep` is false, together with its
    /// subtree. A removed node's children are not visited. Returns how many
    /// nodes were removed in total (subtrees included).
    pub fn prune(&mut self, keep: &mut impl FnMut(&Node) -> bool) -> usize {
        let _ = keep;
        todo!()
    }

    /// The number of nodes in this subtree, including this node.
    #[must_use]
    pub fn count(&self) -> usize {
        todo!()
    }

    /// Detaches the node at `path` (non-empty) and returns it.
    pub fn take(&mut self, path: &[&str]) -> Option<Node> {
        let _ = path;
        todo!()
    }

    /// Moves the node at `from` to be the last child of the node at `to`.
    /// Fails, changing nothing, if either path doesn't exist, if `from` is
    /// empty, or if `to` is inside `from` (or equal to it).
    ///
    /// # Errors
    /// A short reason.
    pub fn move_node(&mut self, from: &[&str], to: &[&str]) -> Result<(), &'static str> {
        let _ = (from, to);
        todo!()
    }

    /// The descendant (not this node) with the largest own `size`, ties
    /// going to the one met first in `paths()` order, for the caller to
    /// change. `None` if there are no descendants.
    pub fn largest_mut(&mut self) -> Option<&mut Node> {
        todo!()
    }
}
