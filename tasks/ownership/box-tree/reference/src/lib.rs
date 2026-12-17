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
        path.iter().try_fold(self, |node, name| {
            node.children.iter().find(|c| c.name == *name)
        })
    }

    /// Like `find`, but mutable.
    pub fn find_mut(&mut self, path: &[&str]) -> Option<&mut Node> {
        let mut node = self;
        for name in path {
            node = node.children.iter_mut().find(|c| c.name == *name)?;
        }
        Some(node)
    }

    /// The node at `path`, creating any missing nodes on the way with size 0.
    pub fn ensure(&mut self, path: &[&str]) -> &mut Node {
        let mut node = self;
        for name in path {
            let i = if let Some(i) = node.children.iter().position(|c| c.name == *name) {
                i
            } else {
                node.children.push(Node::new(name, 0));
                node.children.len() - 1
            };
            node = &mut node.children[i];
        }
        node
    }

    /// This node's size plus every descendant's.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.size + self.children.iter().map(Node::total).sum::<u64>()
    }

    /// Paths (names joined by `/`, starting with this node's name) of every
    /// node, depth first, parents before children, children in order.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack: Vec<(String, &Node)> = vec![(self.name.clone(), self)];
        while let Some((path, node)) = stack.pop() {
            for child in node.children.iter().rev() {
                stack.push((format!("{path}/{}", child.name), child));
            }
            out.push(path);
        }
        out
    }

    /// Calls `f` on every node, parents before children, letting it change
    /// each one. `f` also gets the node's depth (this node is 0).
    pub fn walk_mut(&mut self, f: &mut impl FnMut(&mut Node, usize)) {
        let mut stack: Vec<(&mut Node, usize)> = vec![(self, 0)];
        while let Some((node, depth)) = stack.pop() {
            f(node, depth);
            for child in node.children.iter_mut().rev() {
                stack.push((child, depth + 1));
            }
        }
    }

    /// Removes every descendant for which `keep` is false, together with its
    /// subtree. A removed node's children are not visited. Returns how many
    /// nodes were removed in total (subtrees included).
    pub fn prune(&mut self, keep: &mut impl FnMut(&Node) -> bool) -> usize {
        let mut removed = 0;
        self.children.retain(|c| {
            let k = keep(c);
            if !k {
                removed += c.count();
            }
            k
        });
        for child in &mut self.children {
            removed += child.prune(keep);
        }
        removed
    }

    /// The number of nodes in this subtree, including this node.
    #[must_use]
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(Node::count).sum::<usize>()
    }

    /// Detaches the node at `path` (non-empty) and returns it.
    pub fn take(&mut self, path: &[&str]) -> Option<Node> {
        let (last, parent) = path.split_last()?;
        let parent = self.find_mut(parent)?;
        let i = parent.children.iter().position(|c| c.name == *last)?;
        Some(parent.children.remove(i))
    }

    /// Moves the node at `from` to be the last child of the node at `to`.
    /// Fails, changing nothing, if either path doesn't exist, if `from` is
    /// empty, or if `to` is inside `from` (or equal to it).
    ///
    /// # Errors
    /// A short reason.
    pub fn move_node(&mut self, from: &[&str], to: &[&str]) -> Result<(), &'static str> {
        if from.is_empty() {
            return Err("cannot move the root");
        }
        if to.starts_with(from) {
            return Err("cannot move a node into itself");
        }
        if self.find(from).is_none() || self.find(to).is_none() {
            return Err("no such node");
        }
        let node = self.take(from).expect("checked above");
        self.find_mut(to)
            .expect("checked above")
            .children
            .push(node);
        Ok(())
    }

    /// The descendant (not this node) with the largest own `size`, ties
    /// going to the one met first in `paths()` order, for the caller to
    /// change. `None` if there are no descendants.
    pub fn largest_mut(&mut self) -> Option<&mut Node> {
        let mut best: Option<(u64, Vec<usize>)> = None;
        let mut stack: Vec<(Vec<usize>, &Node)> = vec![(Vec::new(), &*self)];
        while let Some((path, node)) = stack.pop() {
            if !path.is_empty() && best.as_ref().is_none_or(|(size, _)| node.size > *size) {
                best = Some((node.size, path.clone()));
            }
            for (i, child) in node.children.iter().enumerate().rev() {
                let mut p = path.clone();
                p.push(i);
                stack.push((p, child));
            }
        }
        let (_, path) = best?;
        Some(path.iter().fold(self, |node, &i| &mut node.children[i]))
    }
}
