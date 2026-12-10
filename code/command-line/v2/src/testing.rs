//! Test doubles shared by the tests of several modules.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use crate::{League, PlayerStore};

/// A `PlayerStore` for tests: it answers with canned scores and a canned
/// league, and remembers every win it is asked to record.
#[derive(Default)]
pub struct StubPlayerStore {
    pub scores: HashMap<String, u32>,
    pub win_calls: Mutex<Vec<String>>,
    pub league: League,
}

impl StubPlayerStore {
    /// The names passed to `record_win`, in the order they arrived.
    pub fn win_calls(&self) -> Vec<String> {
        self.win_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl PlayerStore for StubPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        self.win_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(name.to_string());
    }

    fn get_league(&self) -> League {
        self.league.clone()
    }
}
