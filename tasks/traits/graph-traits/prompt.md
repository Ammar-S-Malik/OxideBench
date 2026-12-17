# Graph algorithms over a trait with a generic associated type

`src/lib.rs` defines a `Graph` trait whose `Neighbors<'a>` iterator may
borrow from the graph (a generic associated type). Keep the trait as it is.
Standard library only, no `unsafe`.

1. Implement the four algorithms, generic over any `G: Graph`:
   - `bfs(g, start)`: every node reachable from `start`, in breadth-first
     order, taking each node's neighbours in the order `neighbors` yields
     them.
   - `shortest_hops(g, from, to)`: a path with the fewest edges, both ends
     included (`[from]` if they are equal), found by breadth-first search
     in that same order; `None` if `to` is unreachable.
   - `dijkstra(g, from)`: the smallest total edge weight to every
     reachable node (including `from`, at 0), using a binary heap.
   - `topo_sort(g, roots)`: a topological order of every node reachable
     from `roots`, or `None` if they include a cycle. When several nodes
     are ready, always take the smallest (by `Ord`) next.
2. Implement `Graph` for:
   - `Vec<Vec<(usize, u32)>>`: an adjacency list; node `i`'s edges are
     `self[i]` as `(target, weight)`, in order. Nodes past the end have no
     edges.
   - `HashMap<K, Vec<K>>` for any `K: Copy + Eq + Hash + Ord`: edges in
     list order, each of weight 1; keys with no entry have no edges.
   - `Grid`: nodes are `(row, column)`. From any non-wall cell you can step
     up, down, left or right (in that order) onto a cell inside the grid
     that isn't `#`; stepping onto a digit costs that digit, onto anything
     else costs 1. Walls and cells outside the grid have no edges. Rows may
     have different lengths.

Write the neighbour iterators without collecting into a `Vec` or boxing.
