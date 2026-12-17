# A shared graph with weak parents

Implement the functions in `src/lib.rs` for a graph of
`NodeRef = Rc<RefCell<Node>>`. Children are strong links; `parent` is a weak
link to the node a node was most recently added under. Standard library
only, no `unsafe`. Keep every public name and signature, and keep `Node`'s
fields as they are.

- `new_node(label)` makes a node with no children and no parent.
- `add_child(parent, child)` appends `child` to `parent.children` and sets
  `child.parent` to `parent`. A node may be a child of several nodes, more
  than once, or of itself.
- `path_to_root(node)` returns labels from `node` up through `parent` links,
  stopping at a node whose parent is missing or dropped, or before visiting
  a node a second time.
- `reachable_count(root)` counts distinct nodes reachable through children,
  `root` included.
- `deep_clone(root)` copies every node reachable from `root` through
  children. A node reachable by several paths is copied once, so the copy
  shares exactly where the original shares, and cycles become the same
  cycles in the copy. Children keep their order. A copy's parent is the copy
  of the original's parent if that node was copied, otherwise no parent.
  The copy shares nothing with the original.
- `detach(node)` removes every link from `node`'s live parent to `node`,
  clears `node.parent`, and returns `true`; with no live parent it returns
  `false` and changes nothing.
- `clear_all(root)` empties the children of every node reachable from
  `root`, so a graph with cycles can be freed, and returns how many nodes
  it visited.
