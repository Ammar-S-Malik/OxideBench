# Implement the owned tree

`src/lib.rs` defines `Node`, a tree in which each node owns its children in
a `Vec<Node>`. Implement every method marked `todo!()` so it does what its
doc comment says. Keep the struct, its public fields and every signature.
Standard library only; no `Rc`, `RefCell`, `Cell`, arenas, raw pointers or
`unsafe`, and don't add fields.

Notes:

- Paths are lists of child names, starting below the node the method is
  called on; an empty path means that node itself. If several children share
  a name, the first one counts.
- `paths()` lists every node depth first, a parent before its children and
  children in order, each as names joined by `/`, starting with this node's
  own name.
- `walk_mut` visits nodes in the same order as `paths()`, passing each node's
  depth (0 for the node it was called on). Children that `f` adds to a node
  are visited too.
- `prune` asks `keep` about each descendant, parents first; a node it rejects
  is removed with its whole subtree, and nodes inside a removed subtree are not
  asked about.
- `move_node` changes nothing when it fails.
- `largest_mut` compares each descendant's own `size`, not its total.
