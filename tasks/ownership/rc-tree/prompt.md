# A tree with parent links

Implement `Node` in `src/lib.rs`: a tree node shared through `Rc<Node>` that
knows both its children and its parent. Standard library only, no `unsafe`.
Keep every public name and signature.

- Children are owned by their parent; a node must **not** keep its parent
  alive. Once the last outside `Rc` to a parent is dropped, the parent is
  freed and its children's `parent()` returns `None`. Nothing may leak, so no
  reference cycles.
- `Node::new(value)` makes a node with no parent and no children.
- `value()` and `set_value(v)` read and change the value through `&self`.
- `add_child(parent, child)` appends `child` to `parent`'s children and sets
  its parent. If `child` already had a parent it is first removed from that
  parent's children. Adding a node under itself or under one of its own
  descendants returns `Err(Cycle)` and changes nothing.
- `detach(node)` removes `node` from its parent's children and clears its
  parent; it does nothing for a node with no parent.
- `parent()`, `children()` (in order), `depth()` (0 for a node with no
  parent), `path_to_root(node)` (values from `node` up to the root, inclusive)
  and `subtree_sum()` (this node's value plus all its descendants').
