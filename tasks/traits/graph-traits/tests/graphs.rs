// OXIDEBENCH-CANARY-937cada49fdb4ba80b1be602cc3ce2bd
use std::collections::HashMap;

use graph_traits::{Graph, Grid, bfs, dijkstra, shortest_hops, topo_sort};

fn adjacency() -> Vec<Vec<(usize, u32)>> {
    vec![
        vec![(1, 4), (2, 1)], // 0
        vec![(3, 1)],         // 1
        vec![(1, 2), (3, 5)], // 2
        vec![(4, 3)],         // 3
        vec![],               // 4
        vec![(0, 1)],         // 5: unreachable from 0
    ]
}

#[test]
fn adjacency_list() {
    let g = adjacency();
    assert_eq!(g.neighbors(2).collect::<Vec<_>>(), [(1, 2), (3, 5)]);
    assert_eq!(g.neighbors(99).count(), 0);
    assert_eq!(bfs(&g, 0), [0, 1, 2, 3, 4]);
    assert_eq!(shortest_hops(&g, 0, 4), Some(vec![0, 1, 3, 4]));
    assert_eq!(shortest_hops(&g, 4, 0), None);
    assert_eq!(shortest_hops(&g, 3, 3), Some(vec![3]));
    let d = dijkstra(&g, 0);
    assert_eq!(d.len(), 5);
    assert_eq!((d[&0], d[&1], d[&2], d[&3], d[&4]), (0, 3, 1, 4, 7));
    assert_eq!(topo_sort(&g, &[5]), Some(vec![5, 0, 2, 1, 3, 4]));
}

#[test]
fn hashmap_graph_by_name() {
    let mut deps: HashMap<&str, Vec<&str>> = HashMap::new();
    deps.insert("app", vec!["log", "net"]);
    deps.insert("net", vec!["io", "log"]);
    deps.insert("log", vec!["io"]);
    assert_eq!(
        deps.neighbors("net").collect::<Vec<_>>(),
        [("io", 1), ("log", 1)]
    );
    assert_eq!(deps.neighbors("io").count(), 0);
    assert_eq!(bfs(&deps, "app"), ["app", "log", "net", "io"]);
    assert_eq!(
        topo_sort(&deps, &["app"]),
        Some(vec!["app", "net", "log", "io"])
    );
    assert_eq!(dijkstra(&deps, "app")[&"io"], 2);
    deps.insert("io", vec!["app"]);
    assert_eq!(topo_sort(&deps, &["log"]), None, "cycle");
}

#[test]
fn topo_takes_the_smallest_ready_node() {
    let mut g: HashMap<u32, Vec<u32>> = HashMap::new();
    g.insert(9, vec![3]);
    g.insert(1, vec![3]);
    g.insert(3, vec![2, 0]);
    assert_eq!(topo_sort(&g, &[9, 1]), Some(vec![1, 9, 3, 0, 2]));
    assert_eq!(topo_sort(&g, &[1, 1]), Some(vec![1, 3, 0, 2]));
    assert_eq!(topo_sort(&g, &[]), Some(vec![]));
    let lone: HashMap<u32, Vec<u32>> = HashMap::new();
    assert_eq!(topo_sort(&lone, &[4]), Some(vec![4]));
}

#[test]
fn grid_graph() {
    let g = Grid::parse(
        "\
S.9.
.#9.
.#..
..#.",
    );
    assert_eq!(
        g.neighbors((0, 0)).collect::<Vec<_>>(),
        [((1, 0), 1), ((0, 1), 1)]
    );
    assert_eq!(
        g.neighbors((1, 2)).collect::<Vec<_>>(),
        [((0, 2), 9), ((2, 2), 1), ((1, 3), 1)]
    );
    assert_eq!(g.neighbors((1, 1)).count(), 0, "walls have no edges");
    let hops = shortest_hops(&g, (0, 0), (3, 3)).unwrap();
    assert_eq!(hops.len(), 7);
    let d = dijkstra(&g, (0, 0));
    // The left column is a dead end, so every route crosses a 9:
    // (0,1) 1, (0,2) 9, (0,3) 1, (1,3) 1, (2,3) 1, (3,3) 1 = 14.
    assert_eq!(d[&(3, 3)], 14);
    assert_eq!(d[&(2, 2)], 14);
    assert!(!d.contains_key(&(1, 1)));
    assert_eq!(
        bfs(&g, (3, 0)),
        [
            (3, 0),
            (2, 0),
            (3, 1),
            (1, 0),
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 2),
            (0, 3),
            (2, 2),
            (1, 3),
            (2, 3),
            (3, 3)
        ]
    );
}

/// A user-defined graph: the algorithms must work with any `Graph`.
struct Collatz;

impl Graph for Collatz {
    type Node = u64;
    type Neighbors<'a> = std::option::IntoIter<(u64, u32)>;

    fn neighbors(&self, n: u64) -> Self::Neighbors<'_> {
        let next = match n {
            0 | 1 => None,
            n if n % 2 == 0 => Some(n / 2),
            n => Some(3 * n + 1),
        };
        next.map(|m| (m, 1)).into_iter()
    }
}

#[test]
fn custom_graph() {
    assert_eq!(bfs(&Collatz, 6), [6, 3, 10, 5, 16, 8, 4, 2, 1]);
    assert_eq!(dijkstra(&Collatz, 27)[&1], 111);
    assert_eq!(
        topo_sort(&Collatz, &[3, 6]).unwrap()[..3],
        [6, 3, 10],
        "6 -> 3 is an edge"
    );
}
