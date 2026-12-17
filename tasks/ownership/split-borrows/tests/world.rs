// OXIDEBENCH-CANARY-92c19ece94d1de43ccaec9da8d0e7b53
use split_borrows::{Item, Player, World, WorldError};

fn item(name: &str, power: i32) -> Item {
    Item {
        name: name.to_owned(),
        power,
    }
}

fn world() -> World {
    World {
        players: vec![
            Player {
                name: "ana".into(),
                hp: 10,
                inventory: vec![item("sword", 4), item("rope", 0)],
            },
            Player {
                name: "bo".into(),
                hp: 8,
                inventory: vec![],
            },
            Player {
                name: "cy".into(),
                hp: 0,
                inventory: vec![item("axe", 6), item("rope", 1)],
            },
        ],
    }
}

#[test]
fn pair_mut_both_orders() {
    let mut w = world();
    {
        let (a, b) = w.pair_mut(0, 2).unwrap();
        a.hp += 1;
        b.hp += 2;
        assert_eq!((a.name.as_str(), b.name.as_str()), ("ana", "cy"));
    }
    {
        let (c, a) = w.pair_mut(2, 0).unwrap();
        std::mem::swap(&mut c.hp, &mut a.hp);
    }
    assert_eq!((w.players[0].hp, w.players[2].hp), (2, 11));
    assert!(w.pair_mut(1, 1).is_none());
    assert!(w.pair_mut(0, 3).is_none());
    assert!(w.pair_mut(5, 0).is_none());
}

#[test]
fn give_moves_items() {
    let mut w = world();
    assert_eq!(w.give(0, 0, 1), Ok(()));
    assert_eq!(w.players[0].inventory, [item("rope", 0)]);
    assert_eq!(w.players[1].inventory, [item("sword", 4)]);
    assert_eq!(w.give(2, 1, 1), Ok(()));
    assert_eq!(w.players[1].inventory, [item("sword", 4), item("rope", 1)]);
}

#[test]
fn give_errors_change_nothing() {
    let mut w = world();
    assert_eq!(w.give(1, 0, 1), Err(WorldError::SamePlayer));
    assert_eq!(w.give(7, 0, 9), Err(WorldError::NoPlayer(7)));
    assert_eq!(w.give(0, 0, 9), Err(WorldError::NoPlayer(9)));
    assert_eq!(w.give(1, 0, 0), Err(WorldError::NoItem));
    assert_eq!(w.give(0, 2, 1), Err(WorldError::NoItem));
    assert_eq!(w.players[0].inventory.len(), 2);
    assert!(w.players[1].inventory.is_empty());
}

#[test]
fn attack_uses_strongest_item() {
    let mut w = world();
    assert_eq!(w.attack(0, 1), Some(4));
    assert_eq!(w.attack(1, 0), Some(9));
    assert_eq!(w.attack(2, 0), Some(3));
    assert_eq!(w.attack(0, 0), None);
    assert_eq!(w.attack(0, 3), None);
    assert_eq!(w.players[0].hp, 3);
}

#[test]
fn rally_counts_before_healing() {
    let mut w = world();
    w.rally();
    let hp: Vec<i32> = w.players.iter().map(|p| p.hp).collect();
    assert_eq!(hp, [11, 9, 0]);
    w.players[2].hp = 1;
    w.rally();
    let hp: Vec<i32> = w.players.iter().map(|p| p.hp).collect();
    assert_eq!(hp, [13, 11, 3]);
    let mut empty = World::default();
    empty.rally();
}

#[test]
fn items_by_name() {
    let mut w = world();
    for rope in w.items_named_mut("rope") {
        rope.power += 10;
    }
    assert_eq!(w.players[0].inventory[1], item("rope", 10));
    assert_eq!(w.players[2].inventory[1], item("rope", 11));
    assert!(w.items_named_mut("bow").is_empty());
}

#[test]
fn strongest() {
    let mut w = world();
    let (p, i) = w.strongest_item().unwrap();
    assert_eq!((p.name.as_str(), i.name.as_str()), ("cy", "axe"));
    w.players[0].inventory[0].power = 6;
    let (p, _) = w.strongest_item().unwrap();
    assert_eq!(p.name, "ana");
    assert!(World::default().strongest_item().is_none());
}
