# Make the graph compile

`src/lib.rs` defines `Graph`, a directed graph of named nodes that counts how
often each node is visited. It doesn't compile. Make it compile without
changing any public name or signature, and keep the documented behaviour:

- `bfs(start)` walks breadth-first from `start`, following each node's edges
  in the order they were added, adds one to the visit count of every node it
  reaches, and returns their names in visit order.
- `prefix_visited(prefix)` puts `prefix` in front of the name of every node
  whose visit count is above zero.
- `merge_edges(from, to)` moves every edge of `from` onto `to`, in order,
  skipping edges `to` already has, and leaves `from` with none. It does
  nothing when `from == to`.
- `busiest()` returns the name of the most visited node; the earliest added
  node wins a tie. `None` for an empty graph.

Don't clone the names or the edge lists to get around the borrow checker, and
don't use `unsafe`. Standard library only.

The compiler says:

```text
error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
  --> src/lib.rs:49:13
   |
43 |     pub fn bfs(&mut self, start: usize) -> Vec<&str> {
   |                - let's call the lifetime of this reference `'1`
...
49 |             self.mark(n);
   |             ^^^^^^^^^^^^ mutable borrow occurs here
50 |             order.push(self.names[n].as_str());
   |                        ---------- immutable borrow occurs here
...
58 |         order
   |         ----- returning this value requires that `self.names` is borrowed for `'1`

error[E0502]: cannot borrow `*self` as immutable because it is also borrowed as mutable
  --> src/lib.rs:64:16
   |
63 |         for (i, name) in self.names.iter_mut().enumerate() {
   |                          ---------------------------------
   |                          |
   |                          mutable borrow occurs here
   |                          mutable borrow later used here
64 |             if self.visit_count(i) > 0 {
   |                ^^^^ immutable borrow occurs here

error[E0499]: cannot borrow `self.edges` as mutable more than once at a time
  --> src/lib.rs:77:24
   |
76 |         let src = &mut self.edges[from];
   |                        ---------- first mutable borrow occurs here
77 |         let dst = &mut self.edges[to];
   |                        ^^^^^^^^^^ second mutable borrow occurs here
78 |         for e in src.drain(..) {
   |                  --- first borrow later used here
   |
   = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices

Some errors have detailed explanations: E0499, E0502.
For more information about an error, try `rustc --explain E0499`.
error: could not compile `graph-borrows` (lib) due to 3 previous errors
```
