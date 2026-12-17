// OXIDEBENCH-CANARY-1f5a2c3e24524386e1b1db6ade10af80
use graph_borrows::Graph;

fn sample() -> (Graph, [usize; 5]) {
    let mut g = Graph::new();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    let d = g.add_node("d");
    let e = g.add_node("e");
    g.add_edge(a, b);
    g.add_edge(a, c);
    g.add_edge(b, d);
    g.add_edge(c, d);
    g.add_edge(d, a);
    g.add_edge(a, b);
    (g, [a, b, c, d, e])
}

#[test]
fn bfs_order_and_counts() {
    let (mut g, [a, b, _, d, e]) = sample();
    assert_eq!(g.bfs(a), ["a", "b", "c", "d"]);
    assert_eq!(g.bfs(d), ["d", "a", "b", "c"]);
    assert_eq!(g.bfs(e), ["e"]);
    assert_eq!(g.visit_count(a), 2);
    assert_eq!(g.visit_count(b), 2);
    assert_eq!(g.visit_count(e), 1);
}

#[test]
fn prefix_only_visited() {
    let (mut g, [_, b, _, _, e]) = sample();
    let _ = g.bfs(b);
    g.prefix_visited("*");
    let names = g.bfs(e);
    assert_eq!(names, ["e"]);
    g.prefix_visited("+");
    assert_eq!(g.bfs(b), ["+*b", "+*d", "+*a", "+*c"]);
}

#[test]
fn merge_moves_and_dedups() {
    let (mut g, [a, b, c, d, _]) = sample();
    g.add_edge(c, a);
    g.merge_edges(c, b);
    assert_eq!(g.bfs(c), ["c"]);
    assert_eq!(g.bfs(b), ["b", "d", "a", "c"]);
    g.merge_edges(a, a);
    assert_eq!(g.bfs(a), ["a", "b", "c", "d"]);
    let _ = d;
}

#[test]
fn busiest_breaks_ties_by_order() {
    let mut g = Graph::new();
    assert_eq!(g.busiest(), None);
    let x = g.add_node("x");
    let y = g.add_node("y");
    assert_eq!(g.busiest(), Some("x"));
    let _ = g.bfs(y);
    assert_eq!(g.busiest(), Some("y"));
    let _ = g.bfs(x);
    assert_eq!(g.busiest(), Some("x"));
}
