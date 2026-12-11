//! Players and the league they play in.

use serde::{Deserialize, Serialize};

/// A player and the number of games they have won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub wins: u32,
}

impl Player {
    pub fn new(name: &str, wins: u32) -> Self {
        Player {
            name: name.to_string(),
            wins,
        }
    }
}

/// All the players we know about, with their wins.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct League(pub Vec<Player>);

impl League {
    /// Finds a player by name.
    pub fn find(&self, name: &str) -> Option<&Player> {
        self.0.iter().find(|player| player.name == name)
    }

    /// Finds a player by name, so that their wins can be changed.
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Player> {
        self.0.iter_mut().find(|player| player.name == name)
    }
}
