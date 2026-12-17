// OXIDEBENCH-CANARY-f1b8df5a95ce69c439fe2f7345f6c763
use graph_clone::{
    NodeRef, add_child, clear_all, deep_clone, detach, new_node, path_to_root, reachable_count,
};
use std::rc::Rc;

fn label(n: &NodeRef) -> String {
    n.borrow().label.clone()
}

fn child(n: &NodeRef, i: usize) -> NodeRef {
    Rc::clone(&n.borrow().children[i])
}

/// root -> a, b; a -> c; b -> c (diamond); c -> d
fn diamond() -> [NodeRef; 5] {
    let [root, a, b, c, d] = ["root", "a", "b", "c", "d"].map(new_node);
    add_child(&root, &a);
    add_child(&root, &b);
    add_child(&a, &c);
    add_child(&b, &c);
    add_child(&c, &d);
    [root, a, b, c, d]
}

#[test]
fn parents_and_paths() {
    let [root, a, b, c, d] = diamond();
    assert_eq!(
        path_to_root(&d),
        ["d", "c", "b", "root"],
        "c's parent is the latest"
    );
    assert_eq!(path_to_root(&a), ["a", "root"]);
    assert_eq!(reachable_count(&root), 5);
    assert_eq!(reachable_count(&c), 2);
    assert_eq!(Rc::strong_count(&c), 3);
    assert_eq!(Rc::weak_count(&root), 2);
    drop(b);
    assert_eq!(
        path_to_root(&d),
        ["d", "c", "b", "root"],
        "b is still held by root"
    );
    let _ = a;
}

#[test]
fn dead_parents_end_the_path() {
    let child = new_node("child");
    {
        let parent = new_node("parent");
        add_child(&parent, &child);
        assert_eq!(path_to_root(&child), ["child", "parent"]);
    }
    assert_eq!(path_to_root(&child), ["child"]);
    assert!(!detach(&child));
}

#[test]
fn deep_clone_keeps_sharing() {
    let [root, ..] = diamond();
    let copy = deep_clone(&root);
    assert!(!Rc::ptr_eq(&copy, &root));
    assert_eq!(reachable_count(&copy), 5);
    let (ca, cb) = (child(&copy, 0), child(&copy, 1));
    assert_eq!((label(&ca), label(&cb)), ("a".into(), "b".into()));
    let (c1, c2) = (child(&ca, 0), child(&cb, 0));
    assert!(Rc::ptr_eq(&c1, &c2), "the shared node is copied once");
    assert_eq!(Rc::strong_count(&c1), 4);
    assert!(Rc::ptr_eq(&c1.borrow().parent.upgrade().unwrap(), &cb));
    assert_eq!(path_to_root(&child(&c1, 0)), ["d", "c", "b", "root"]);
    copy.borrow_mut().label = "copy".into();
    child(&c1, 0).borrow_mut().label = "D".into();
    assert_eq!(label(&root), "root");
    assert_eq!(path_to_root(&child(&c1, 0)), ["D", "c", "b", "copy"]);
}

#[test]
fn deep_clone_of_a_subtree_drops_outside_parents() {
    let [_root, _a, _b, c, _d] = diamond();
    let copy = deep_clone(&c);
    assert!(copy.borrow().parent.upgrade().is_none());
    assert_eq!(path_to_root(&child(&copy, 0)), ["d", "c"]);
    let copy_weak = Rc::downgrade(&copy);
    drop(copy);
    assert!(copy_weak.upgrade().is_none(), "no leaks without cycles");
}

#[test]
fn cycles_survive_cloning() {
    let [x, y, z] = ["x", "y", "z"].map(new_node);
    add_child(&x, &y);
    add_child(&y, &z);
    add_child(&z, &x);
    add_child(&z, &z);
    let copy = deep_clone(&x);
    assert_eq!(reachable_count(&copy), 3);
    let cz = child(&child(&copy, 0), 0);
    assert_eq!(label(&cz), "z");
    assert!(Rc::ptr_eq(&child(&cz, 0), &copy));
    assert!(Rc::ptr_eq(&child(&cz, 1), &cz));
    assert_eq!(path_to_root(&cz), ["z"], "z's latest parent is itself");
    assert_eq!(path_to_root(&child(&copy, 0)), ["y", "x", "z"]);
    let weak = Rc::downgrade(&copy);
    assert_eq!(clear_all(&copy), 3);
    drop((copy, cz));
    assert!(weak.upgrade().is_none(), "clearing breaks the cycle");
    assert_eq!(clear_all(&x), 3);
}

#[test]
fn detaching() {
    let [root, a, b, c, _d] = diamond();
    add_child(&root, &a);
    assert!(detach(&a));
    assert_eq!(
        root.borrow().children.len(),
        1,
        "every link to a is removed"
    );
    assert!(Rc::ptr_eq(&child(&root, 0), &b));
    assert!(a.borrow().parent.upgrade().is_none());
    assert!(!detach(&a));
    assert!(detach(&c));
    assert_eq!(b.borrow().children.len(), 0);
    assert_eq!(a.borrow().children.len(), 1, "only the parent's link goes");
    assert_eq!(reachable_count(&root), 2);
}
