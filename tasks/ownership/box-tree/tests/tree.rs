// OXIDEBENCH-CANARY-acfbc2bfd69a70d98d77343dc05722d9
use box_tree::Node;

fn sample() -> Node {
    Node::new("root", 1)
        .with(
            Node::new("src", 2).with(Node::new("main.rs", 30)).with(
                Node::new("lib", 0)
                    .with(Node::new("a.rs", 7))
                    .with(Node::new("b.rs", 30)),
            ),
        )
        .with(Node::new("docs", 5).with(Node::new("guide.md", 12)))
        .with(Node::new("empty", 0))
}

#[test]
fn finding_and_totals() {
    let t = sample();
    assert_eq!(t.find(&["src", "lib", "b.rs"]).map(|n| n.size), Some(30));
    assert_eq!(t.find(&[]).map(|n| n.name.as_str()), Some("root"));
    assert!(t.find(&["src", "nope"]).is_none());
    assert_eq!(t.total(), 87);
    assert_eq!(t.find(&["src"]).unwrap().total(), 69);
    assert_eq!(t.count(), 9);
}

#[test]
fn paths_are_depth_first_in_order() {
    assert_eq!(
        sample().paths(),
        [
            "root",
            "root/src",
            "root/src/main.rs",
            "root/src/lib",
            "root/src/lib/a.rs",
            "root/src/lib/b.rs",
            "root/docs",
            "root/docs/guide.md",
            "root/empty",
        ]
    );
}

#[test]
fn mutable_access() {
    let mut t = sample();
    t.find_mut(&["docs", "guide.md"]).unwrap().size = 100;
    assert_eq!(t.total(), 175);
    assert!(t.find_mut(&["docs", "x"]).is_none());
    let n = t.ensure(&["docs", "api", "v2"]);
    n.size = 4;
    n.children.push(Node::new("index.md", 1));
    assert_eq!(t.find(&["docs", "api"]).unwrap().size, 0);
    assert_eq!(t.find(&["docs", "api", "v2", "index.md"]).unwrap().size, 1);
    t.ensure(&["docs", "api"]).size += 2;
    assert_eq!(
        t.find(&["docs"]).unwrap().children.len(),
        2,
        "ensure reuses nodes"
    );
    assert_eq!(t.total(), 182);
}

#[test]
fn walking() {
    let mut t = sample();
    let mut seen = Vec::new();
    t.walk_mut(&mut |n, depth| {
        seen.push(format!("{}@{depth}", n.name));
        if depth == 2 {
            n.size *= 10;
        }
        if n.name == "empty" {
            n.children.push(Node::new("added", 3));
        }
    });
    assert_eq!(
        seen,
        [
            "root@0",
            "src@1",
            "main.rs@2",
            "lib@2",
            "a.rs@3",
            "b.rs@3",
            "docs@1",
            "guide.md@2",
            "empty@1",
            "added@2"
        ]
    );
    assert_eq!(t.find(&["src", "main.rs"]).unwrap().size, 300);
    assert_eq!(
        t.find(&["empty", "added"]).unwrap().size,
        30,
        "nodes added by f are visited too"
    );
}

#[test]
fn pruning() {
    let mut t = sample();
    let mut visited = Vec::new();
    let removed = t.prune(&mut |n| {
        visited.push(n.name.clone());
        n.name != "lib" && n.name != "empty"
    });
    assert_eq!(removed, 4);
    assert!(
        !visited.contains(&"a.rs".to_string()),
        "removed subtrees are not visited"
    );
    assert!(visited.contains(&"guide.md".to_string()));
    assert_eq!(
        t.paths(),
        [
            "root",
            "root/src",
            "root/src/main.rs",
            "root/docs",
            "root/docs/guide.md"
        ]
    );
    assert_eq!(t.prune(&mut |_| true), 0);
}

#[test]
fn taking_and_moving() {
    let mut t = sample();
    let lib = t.take(&["src", "lib"]).unwrap();
    assert_eq!(lib.count(), 3);
    assert!(t.take(&["src", "lib"]).is_none());
    assert!(t.take(&[]).is_none());

    let mut t = sample();
    assert_eq!(t.move_node(&["src", "lib"], &["docs"]), Ok(()));
    assert_eq!(t.find(&["docs", "lib", "b.rs"]).unwrap().size, 30);
    assert!(t.find(&["src", "lib"]).is_none());
    assert_eq!(
        t.find(&["docs"]).unwrap().children.last().unwrap().name,
        "lib"
    );
    assert_eq!(t.total(), 87);

    let before = t.clone();
    assert!(t.move_node(&["docs"], &["docs", "lib"]).is_err());
    assert!(t.move_node(&["docs"], &["docs"]).is_err());
    assert!(t.move_node(&[], &["src"]).is_err());
    assert!(t.move_node(&["nope"], &["src"]).is_err());
    assert!(t.move_node(&["src"], &["nope"]).is_err());
    assert_eq!(t, before, "failed moves change nothing");
    assert_eq!(t.move_node(&["empty"], &[]), Ok(()));
    assert_eq!(t.children.last().unwrap().name, "empty");
}

#[test]
fn largest_descendant() {
    let mut t = sample();
    let big = t.largest_mut().unwrap();
    assert_eq!(big.name, "main.rs", "ties go to the first in path order");
    big.size = 1;
    assert_eq!(t.largest_mut().unwrap().name, "b.rs");
    t.largest_mut()
        .unwrap()
        .children
        .push(Node::new("inner", 99));
    assert_eq!(t.find(&["src", "lib", "b.rs", "inner"]).unwrap().size, 99);
    assert!(Node::new("leaf", 5).largest_mut().is_none());
}
