# An arena-backed tree

Implement `Tree<T>` in `src/lib.rs`: a tree whose nodes live in a `Vec` and
refer to each other by `NodeId`, so it needs no `Rc`, `RefCell` or
`unsafe`. Values are moved in and out, never cloned (`T` need not be
`Clone`). Standard library only. Keep every public name and signature;
replace the placeholder field with your own.

- `new(root)` makes a tree with one node. The root can't be moved or
  removed (`IsRoot`). `len` counts live nodes.
- `add_child(parent, value)` appends a child and returns its id. Ids are
  never reused: once a node is removed, its id stays invalid
  (`NoSuchNode`, `None`, or empty results).
- `children` lists children in order; `parent` is `None` for the root and
  for invalid ids; `ancestors(id)` is `id`, its parent, ..., the root;
  `descendants(id)` is `id` and everything below it in pre-order (a node,
  then each child's subtree in order). Both are empty for invalid ids.
- `move_node(id, new_parent)` makes `id` (with its subtree) the last child
  of `new_parent`; `Cycle` if `new_parent` is `id` or below it.
- `remove(id)` detaches `id` and its subtree and returns their values in
  pre-order.
- `graft(parent, other)` moves every live node of `other` into this tree,
  keeping its shape and child order, with `other`'s root becoming the last
  child of `parent`; it returns the new id of `other`'s root.
- `for_each_mut` visits every live value; `into_values` consumes the tree
  and returns its values in pre-order from the root.
