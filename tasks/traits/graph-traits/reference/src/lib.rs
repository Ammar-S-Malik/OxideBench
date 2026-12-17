//! Graph algorithms written once against a `Graph` trait, with several
//! graph representations implementing it.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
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
    let mut seen = HashSet::from([start]);
    let mut order = vec![start];
    let mut queue = VecDeque::from([start]);
    while let Some(n) = queue.pop_front() {
        for (m, _) in g.neighbors(n) {
            if seen.insert(m) {
                order.push(m);
                queue.push_back(m);
            }
        }
    }
    order
}

/// Fewest-edges path from `from` to `to`, both included.
pub fn shortest_hops<G: Graph>(g: &G, from: G::Node, to: G::Node) -> Option<Vec<G::Node>> {
    let mut parent: HashMap<G::Node, G::Node> = HashMap::new();
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        if n == to {
            let mut path = vec![to];
            let mut cur = to;
            while let Some(&p) = parent.get(&cur) {
                path.push(p);
                cur = p;
            }
            path.reverse();
            return Some(path);
        }
        for (m, _) in g.neighbors(n) {
            if seen.insert(m) {
                parent.insert(m, n);
                queue.push_back(m);
            }
        }
    }
    None
}

/// Smallest total weight from `from` to every reachable node.
pub fn dijkstra<G: Graph>(g: &G, from: G::Node) -> HashMap<G::Node, u64> {
    let mut dist: HashMap<G::Node, u64> = HashMap::from([(from, 0)]);
    let mut heap = BinaryHeap::from([Reverse((0u64, from))]);
    while let Some(Reverse((d, n))) = heap.pop() {
        if dist.get(&n).is_some_and(|&best| d > best) {
            continue;
        }
        for (m, w) in g.neighbors(n) {
            let nd = d + u64::from(w);
            if dist.get(&m).is_none_or(|&best| nd < best) {
                dist.insert(m, nd);
                heap.push(Reverse((nd, m)));
            }
        }
    }
    dist
}

/// A topological order of everything reachable from `roots` (a node comes
/// before every node it has an edge to), or `None` if there is a cycle.
/// Among valid orders, returns the one that always takes the smallest
/// available node next.
pub fn topo_sort<G: Graph>(g: &G, roots: &[G::Node]) -> Option<Vec<G::Node>> {
    let mut nodes = Vec::new();
    let mut seen = HashSet::new();
    for &r in roots {
        if seen.insert(r) {
            nodes.push(r);
        }
    }
    let mut i = 0;
    while i < nodes.len() {
        for (m, _) in g.neighbors(nodes[i]) {
            if seen.insert(m) {
                nodes.push(m);
            }
        }
        i += 1;
    }
    let mut indegree: HashMap<G::Node, usize> = nodes.iter().map(|&n| (n, 0)).collect();
    for &n in &nodes {
        for (m, _) in g.neighbors(n) {
            *indegree.get_mut(&m).expect("reachable") += 1;
        }
    }
    let mut ready: BinaryHeap<Reverse<G::Node>> = indegree
        .iter()
        .filter(|&(_, &d)| d == 0)
        .map(|(&n, _)| Reverse(n))
        .collect();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(Reverse(n)) = ready.pop() {
        order.push(n);
        for (m, _) in g.neighbors(n) {
            let d = indegree.get_mut(&m).expect("reachable");
            *d -= 1;
            if *d == 0 {
                ready.push(Reverse(m));
            }
        }
    }
    (order.len() == nodes.len()).then_some(order)
}

/// Adjacency list: node `i`'s edges are `self[i]`, as `(target, weight)`.
impl Graph for Vec<Vec<(usize, u32)>> {
    type Node = usize;
    type Neighbors<'a> = std::iter::Copied<std::slice::Iter<'a, (usize, u32)>>;

    fn neighbors(&self, n: usize) -> Self::Neighbors<'_> {
        self.get(n).map_or(&[][..], Vec::as_slice).iter().copied()
    }
}

/// Unweighted edges by key; every edge has weight 1. Keys with no entry
/// have no edges.
impl<K: Copy + Eq + Hash + Ord> Graph for HashMap<K, Vec<K>> {
    type Node = K;
    type Neighbors<'a>
        = std::iter::Map<std::slice::Iter<'a, K>, fn(&K) -> (K, u32)>
    where
        K: 'a;

    fn neighbors(&self, n: K) -> Self::Neighbors<'_> {
        fn one<K: Copy>(k: &K) -> (K, u32) {
            (*k, 1)
        }
        self.get(&n)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(one::<K> as fn(&K) -> (K, u32))
    }
}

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

    fn cost(&self, r: usize, c: usize) -> Option<u32> {
        let b = *self.cells.get(r)?.get(c)?;
        match b {
            b'#' => None,
            b'0'..=b'9' => Some(u32::from(b - b'0')),
            _ => Some(1),
        }
    }
}

/// Neighbours of a grid cell, in the order up, down, left, right.
pub struct GridSteps<'a> {
    grid: &'a Grid,
    at: (usize, usize),
    next: u8,
}

impl Iterator for GridSteps<'_> {
    type Item = ((usize, usize), u32);

    fn next(&mut self) -> Option<Self::Item> {
        let (r, c) = self.at;
        while self.next < 4 {
            let dir = self.next;
            self.next += 1;
            let target = match dir {
                0 => r.checked_sub(1).map(|r| (r, c)),
                1 => Some((r + 1, c)),
                2 => c.checked_sub(1).map(|c| (r, c)),
                _ => Some((r, c + 1)),
            };
            if let Some((tr, tc)) = target
                && let Some(w) = self.grid.cost(tr, tc)
            {
                return Some(((tr, tc), w));
            }
        }
        None
    }
}

impl Graph for Grid {
    type Node = (usize, usize);
    type Neighbors<'a> = GridSteps<'a>;

    fn neighbors(&self, n: (usize, usize)) -> GridSteps<'_> {
        GridSteps {
            grid: self,
            at: n,
            next: if self.cost(n.0, n.1).is_some() { 0 } else { 4 },
        }
    }
}
