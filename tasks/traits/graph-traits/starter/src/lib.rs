//! Graph algorithms written once against a `Graph` trait, with several
//! graph representations implementing it.

use std::collections::HashMap;
use std::hash::Hash;

pub trait Graph {
    type Node: Copy + Eq + Hash + Ord;
    type Neighbors<'a>: Iterator<Item = (Self::Node, u32)>
    where
        Self: 'a;

    /// Outgoing edges of `n` with their weights.
    fn neighbors(&self, n: Self::Node) -> Self::Neighbors<'_>;
}

/// Nodes reachable from `start`, in breadth-first order, visiting each
/// node's neighbours in the order the graph yields them.
pub fn bfs<G: Graph>(g: &G, start: G::Node) -> Vec<G::Node> {
    let _ = (g, start);
    todo!()
}

/// Fewest-edges path from `from` to `to`, both included.
pub fn shortest_hops<G: Graph>(g: &G, from: G::Node, to: G::Node) -> Option<Vec<G::Node>> {
    let _ = (g, from, to);
    todo!()
}

/// Smallest total weight from `from` to every reachable node.
pub fn dijkstra<G: Graph>(g: &G, from: G::Node) -> HashMap<G::Node, u64> {
    let _ = (g, from);
    todo!()
}

/// A topological order of everything reachable from `roots` (a node comes
/// before every node it has an edge to), or `None` if there is a cycle.
/// Among valid orders, returns the one that always takes the smallest
/// available node next.
pub fn topo_sort<G: Graph>(g: &G, roots: &[G::Node]) -> Option<Vec<G::Node>> {
    let _ = (g, roots);
    todo!()
}

// TODO: implement `Graph` for `Vec<Vec<(usize, u32)>>`, for
// `HashMap<K, Vec<K>>` and for `Grid`, as described in the task.

/// A grid of cells; `#` is a wall. You can step up, down, left or right
/// onto any non-wall cell. Stepping onto a digit costs that digit (0–9);
/// onto any other cell costs 1. Nodes are `(row, column)`.
pub struct Grid {
    pub cells: Vec<Vec<u8>>,
}

impl Grid {
    #[must_use]
    pub fn parse(text: &str) -> Self {
        Self {
            cells: text.lines().map(|l| l.as_bytes().to_vec()).collect(),
        }
    }
}
