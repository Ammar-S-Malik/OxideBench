use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub power: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub hp: i32,
    pub inventory: Vec<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldError {
    SamePlayer,
    NoPlayer(usize),
    NoItem,
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SamePlayer => f.write_str("a player can't give to themselves"),
            Self::NoPlayer(i) => write!(f, "no player {i}"),
            Self::NoItem => f.write_str("no such item"),
        }
    }
}

impl std::error::Error for WorldError {}

#[derive(Debug, Default)]
pub struct World {
    pub players: Vec<Player>,
}

impl World {
    pub fn pair_mut(&mut self, i: usize, j: usize) -> Option<(&mut Player, &mut Player)> {
        let _ = (i, j);
        todo!()
    }

    pub fn give(&mut self, from: usize, item: usize, to: usize) -> Result<(), WorldError> {
        let _ = (from, item, to);
        todo!()
    }

    pub fn attack(&mut self, attacker: usize, defender: usize) -> Option<i32> {
        let _ = (attacker, defender);
        todo!()
    }

    pub fn rally(&mut self) {
        todo!()
    }

    pub fn items_named_mut(&mut self, name: &str) -> Vec<&mut Item> {
        let _ = name;
        todo!()
    }

    #[must_use]
    pub fn strongest_item(&self) -> Option<(&Player, &Item)> {
        todo!()
    }
}
