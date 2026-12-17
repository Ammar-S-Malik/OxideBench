use std::collections::VecDeque;

/// A directed graph of named nodes that counts how often each node is visited.
#[derive(Debug, Default)]
pub struct Graph {
    names: Vec<String>,
    edges: Vec<Vec<usize>>,
    visits: Vec<u32>,
}

impl Graph {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a node and returns its index.
    pub fn add_node(&mut self, name: &str) -> usize {
        self.names.push(name.to_owned());
        self.edges.push(Vec::new());
        self.visits.push(0);
        self.names.len() - 1
    }

    /// Adds an edge, ignoring duplicates.
    pub fn add_edge(&mut self, from: usize, to: usize) {
        if !self.edges[from].contains(&to) {
            self.edges[from].push(to);
        }
    }

    #[must_use]
    pub fn visit_count(&self, node: usize) -> u32 {
        self.visits[node]
    }

    fn mark(&mut self, node: usize) {
        self.visits[node] += 1;
    }

    /// Breadth-first from `start`: counts a visit to every reachable node and
    /// returns their names in visit order.
    pub fn bfs(&mut self, start: usize) -> Vec<&str> {
        let mut order = Vec::new();
        let mut seen = vec![false; self.names.len()];
        let mut queue = VecDeque::from([start]);
        seen[start] = true;
        while let Some(n) = queue.pop_front() {
            self.mark(n);
            order.push(self.names[n].as_str());
            for &m in &self.edges[n] {
                if !seen[m] {
                    seen[m] = true;
                    queue.push_back(m);
                }
            }
        }
        order
    }

    /// Puts `prefix` in front of the name of every node visited at least once.
    pub fn prefix_visited(&mut self, prefix: &str) {
        for (i, name) in self.names.iter_mut().enumerate() {
            if self.visit_count(i) > 0 {
                name.insert_str(0, prefix);
            }
        }
    }

    /// Moves every edge of `from` onto `to`, skipping ones `to` already has,
    /// and leaves `from` with no edges. Does nothing if `from == to`.
    pub fn merge_edges(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let src = &mut self.edges[from];
        let dst = &mut self.edges[to];
        for e in src.drain(..) {
            if !dst.contains(&e) {
                dst.push(e);
            }
        }
    }

    /// The most visited node's name; the earliest added wins a tie.
    #[must_use]
    pub fn busiest(&self) -> Option<&str> {
        let mut best: Option<usize> = None;
        for i in 0..self.names.len() {
            match best {
                Some(b) if self.visits[i] <= self.visits[b] => {}
                _ => best = Some(i),
            }
        }
        best.map(|i| self.names[i].as_str())
    }
}
