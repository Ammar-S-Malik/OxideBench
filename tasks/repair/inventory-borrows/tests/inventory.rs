// OXIDEBENCH-CANARY-cedd61a48c572333e042258030416752
use inventory_borrows::{Inventory, Item};

fn stocked() -> Inventory {
    let mut inv = Inventory::new();
    inv.add("bolts", 50);
    inv.add("nuts", 3);
    inv.add("washers", 8);
    inv.add("screws", 1);
    inv
}

#[test]
fn add_creates_or_increases() {
    let mut inv = stocked();
    let it = inv.add("nuts", 2);
    assert_eq!(it.qty, 5);
    it.tags.push("metal".into());
    let fresh = inv.add("pins", 4);
    assert_eq!(
        *fresh,
        Item {
            name: "pins".into(),
            qty: 4,
            tags: vec![]
        }
    );
    assert_eq!(inv.get("nuts").unwrap().tags, ["metal"]);
    assert_eq!(inv.names(), ["bolts", "nuts", "washers", "screws", "pins"]);
}

#[test]
fn restock_low_items() {
    let mut inv = stocked();
    assert_eq!(inv.restock_low(5, 10), ["nuts", "screws"]);
    assert_eq!(inv.summary(), "bolts=50, nuts=13, washers=8, screws=11");
    assert!(inv.restock_low(1, 10).is_empty());
}

#[test]
fn rename_rules() {
    let mut inv = stocked();
    assert!(inv.rename("nuts", "hex nuts"));
    assert!(!inv.rename("nuts", "x"), "old name is gone");
    assert!(!inv.rename("bolts", "washers"), "new name taken");
    assert!(!inv.rename("ghost", "spirit"));
    assert_eq!(inv.names(), ["bolts", "hex nuts", "washers", "screws"]);
}

#[test]
fn take_tagged_removes_every_match() {
    let mut inv = stocked();
    inv.add("a", 1).tags.push("x".into());
    inv.add("b", 1).tags.push("x".into());
    inv.add("c", 1);
    inv.add("d", 1).tags.push("x".into());
    let taken: Vec<String> = inv.take_tagged("x").into_iter().map(|i| i.name).collect();
    assert_eq!(taken, ["a", "b", "d"]);
    assert_eq!(inv.names(), ["bolts", "nuts", "washers", "screws", "c"]);
    assert!(inv.take_tagged("x").is_empty());
}

#[test]
fn transfers() {
    let mut inv = stocked();
    assert_eq!(inv.transfer("bolts", "nuts", 20), Ok(()));
    assert_eq!(inv.summary(), "bolts=30, nuts=23, washers=8, screws=1");
    assert!(inv.transfer("screws", "bolts", 2).is_err());
    assert!(inv.transfer("bolts", "bolts", 1).is_err());
    assert!(inv.transfer("bolts", "ghost", 1).is_err());
    assert!(inv.transfer("ghost", "bolts", 1).is_err());
    assert_eq!(inv.summary(), "bolts=30, nuts=23, washers=8, screws=1");
}

#[test]
fn tag_all_skips_existing_tags() {
    let mut inv = stocked();
    inv.add("nuts", 0).tags.push("sale".into());
    inv.tag_all("sale");
    inv.tag_all("sale");
    assert!(
        inv.names()
            .iter()
            .all(|n| inv.get(n).unwrap().tags == ["sale"])
    );
}

#[test]
fn log_records_changes_in_order() {
    let mut inv = Inventory::new();
    inv.add("a", 1);
    inv.add("a", 2);
    inv.add("b", 9);
    inv.restock_low(5, 1);
    inv.rename("b", "c");
    inv.transfer("c", "a", 4).unwrap();
    let _ = inv.transfer("c", "a", 100);
    assert_eq!(
        inv.log(),
        [
            "add a 1",
            "add a 2",
            "add b 9",
            "restock a 1",
            "rename b c",
            "transfer 4 c a"
        ]
    );
}
