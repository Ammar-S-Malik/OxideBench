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
        if i == j || i >= self.players.len() || j >= self.players.len() {
            return None;
        }
        if i < j {
            let (left, right) = self.players.split_at_mut(j);
            Some((&mut left[i], &mut right[0]))
        } else {
            let (left, right) = self.players.split_at_mut(i);
            Some((&mut right[0], &mut left[j]))
        }
    }

    pub fn give(&mut self, from: usize, item: usize, to: usize) -> Result<(), WorldError> {
        if from == to {
            return Err(WorldError::SamePlayer);
        }
        let len = self.players.len();
        for p in [from, to] {
            if p >= len {
                return Err(WorldError::NoPlayer(p));
            }
        }
        let (giver, receiver) = self.pair_mut(from, to).ok_or(WorldError::SamePlayer)?;
        if item >= giver.inventory.len() {
            return Err(WorldError::NoItem);
        }
        receiver.inventory.push(giver.inventory.remove(item));
        Ok(())
    }

    pub fn attack(&mut self, attacker: usize, defender: usize) -> Option<i32> {
        let (a, d) = self.pair_mut(attacker, defender)?;
        let power = a.inventory.iter().map(|i| i.power).max().unwrap_or(1);
        d.hp -= power;
        Some(d.hp)
    }

    pub fn rally(&mut self) {
        let alive = self.players.iter().filter(|p| p.hp > 0).count();
        let bonus = i32::try_from(alive.saturating_sub(1)).unwrap_or(i32::MAX);
        for p in &mut self.players {
            if p.hp > 0 {
                p.hp += bonus;
            }
        }
    }

    pub fn items_named_mut(&mut self, name: &str) -> Vec<&mut Item> {
        self.players
            .iter_mut()
            .flat_map(|p| p.inventory.iter_mut())
            .filter(|i| i.name == name)
            .collect()
    }

    #[must_use]
    pub fn strongest_item(&self) -> Option<(&Player, &Item)> {
        let mut best: Option<(&Player, &Item)> = None;
        for p in &self.players {
            for item in &p.inventory {
                if best.is_none_or(|(_, b)| item.power > b.power) {
                    best = Some((p, item));
                }
            }
        }
        best
    }
}
