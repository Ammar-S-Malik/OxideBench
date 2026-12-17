// OXIDEBENCH-CANARY-771309ce26edeff220c0c72267c57e10
use arena_tree::{NodeId, Tree, TreeError};

/// Not `Clone` or `Copy`: values must be moved, never duplicated.
#[derive(Debug, PartialEq)]
struct Item(String);

fn item(s: &str) -> Item {
    Item(s.to_string())
}

fn names(t: &Tree<Item>, ids: &[NodeId]) -> Vec<String> {
    ids.iter().map(|&i| t.get(i).unwrap().0.clone()).collect()
}

fn sample() -> (Tree<Item>, [NodeId; 6]) {
    let mut t = Tree::new(item("root"));
    let r = t.root();
    let a = t.add_child(r, item("a")).unwrap();
    let b = t.add_child(r, item("b")).unwrap();
    let a1 = t.add_child(a, item("a1")).unwrap();
    let a2 = t.add_child(a, item("a2")).unwrap();
    let b1 = t.add_child(b, item("b1")).unwrap();
    (t, [r, a, b, a1, a2, b1])
}

#[test]
fn building_and_walking() {
    let (t, [r, a, b, a1, a2, b1]) = sample();
    assert_eq!(t.len(), 6);
    assert!(!t.is_empty());
    assert_eq!(t.children(r), [a, b]);
    assert_eq!(t.children(a), [a1, a2]);
    assert_eq!(t.parent(b1), Some(b));
    assert_eq!(t.parent(r), None);
    assert_eq!(
        names(&t, &t.descendants(r)),
        ["root", "a", "a1", "a2", "b", "b1"]
    );
    assert_eq!(t.ancestors(a2), [a2, a, r]);
    assert!(t.children(NodeId(99)).is_empty());
    assert!(t.descendants(NodeId(99)).is_empty());
}

#[test]
fn editing_values() {
    let (mut t, [_, a, ..]) = sample();
    t.get_mut(a).unwrap().0.push('!');
    t.for_each_mut(|v| v.0.make_ascii_uppercase());
    assert_eq!(t.get(a), Some(&item("A!")));
    assert_eq!(t.get(NodeId(42)), None);
    assert!(t.get_mut(NodeId(42)).is_none());
}

#[test]
fn moving_subtrees() {
    let (mut t, [r, a, b, a1, a2, b1]) = sample();
    t.move_node(a, b1).unwrap();
    assert_eq!(t.children(r), [b]);
    assert_eq!(t.children(b1), [a]);
    assert_eq!(t.ancestors(a2), [a2, a, b1, b, r]);
    assert_eq!(t.move_node(b, a1), Err(TreeError::Cycle));
    assert_eq!(t.move_node(b, b), Err(TreeError::Cycle));
    assert_eq!(t.move_node(r, a), Err(TreeError::IsRoot));
    assert_eq!(t.move_node(NodeId(77), a), Err(TreeError::NoSuchNode));
    assert_eq!(t.move_node(a, NodeId(77)), Err(TreeError::NoSuchNode));
    t.move_node(a2, r).unwrap();
    assert_eq!(
        names(&t, &t.descendants(r)),
        ["root", "b", "b1", "a", "a1", "a2"]
    );
}

#[test]
fn removing_moves_values_out() {
    let (mut t, [r, a, b, a1, a2, _]) = sample();
    let removed = t.remove(a).unwrap();
    assert_eq!(removed, [item("a"), item("a1"), item("a2")]);
    assert_eq!(t.len(), 3);
    assert_eq!(t.children(r), [b]);
    for gone in [a, a1, a2] {
        assert_eq!(t.get(gone), None);
        assert_eq!(t.parent(gone), None);
        assert_eq!(t.add_child(gone, item("x")), Err(TreeError::NoSuchNode));
        assert_eq!(t.remove(gone), Err(TreeError::NoSuchNode));
    }
    assert_eq!(t.remove(r), Err(TreeError::IsRoot));
    let c = t.add_child(r, item("c")).unwrap();
    assert!(![a, a1, a2].contains(&c), "ids are not reused");
}

#[test]
fn grafting_another_tree() {
    let (mut t, [r, _, b, ..]) = sample();
    let mut other = Tree::new(item("x"));
    let x = other.root();
    let y = other.add_child(x, item("y")).unwrap();
    other.add_child(y, item("z")).unwrap();
    other.add_child(x, item("w")).unwrap();
    other.remove(y).unwrap();
    other.add_child(x, item("v")).unwrap();
    let new_x = t.graft(b, other).unwrap();
    assert_eq!(t.parent(new_x), Some(b));
    assert_eq!(names(&t, &t.descendants(b)), ["b", "b1", "x", "w", "v"]);
    assert_eq!(t.len(), 9);
    assert_eq!(t.ancestors(t.children(new_x)[1]).len(), 4);
    assert_eq!(
        t.graft(NodeId(500), Tree::new(item("lost"))),
        Err(TreeError::NoSuchNode)
    );
    let values = t.into_values();
    assert_eq!(values.len(), 9);
    assert_eq!(values[0], item("root"));
    assert_eq!(values[8], item("v"));
    let _ = r;
}
