//! Test doubles for code that works with a `PlayerStore`.
//!
//! They are public so that our own tests in `tests/`, and anyone else who
//! uses this crate, can use them instead of writing their own.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::{BlindAlerter, Game, League, PlayerStore};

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

/// Checks that the store was asked to record exactly one win, for `winner`.
#[track_caller]
pub fn assert_player_win(store: &StubPlayerStore, winner: &str) {
    assert_eq!(
        store.win_calls(),
        vec![winner],
        "did not record the right winner"
    );
}

/// An alert that a `SpyBlindAlerter` was asked to schedule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduledAlert {
    pub at: Duration,
    pub amount: u32,
}

/// A `BlindAlerter` for tests: it remembers the alerts it is asked to
/// schedule instead of scheduling them.
#[derive(Default)]
pub struct SpyBlindAlerter {
    alerts: Mutex<Vec<ScheduledAlert>>,
}

impl SpyBlindAlerter {
    /// The alerts scheduled so far, in order.
    pub fn alerts(&self) -> Vec<ScheduledAlert> {
        self.alerts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl BlindAlerter for SpyBlindAlerter {
    fn schedule_alert_at(&self, after: Duration, amount: u32) {
        self.alerts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ScheduledAlert { at: after, amount });
    }
}

/// A `Game` for tests: it remembers how it was started and how it finished.
#[derive(Default)]
pub struct GameSpy {
    started_with: Mutex<Option<u32>>,
    finished_with: Mutex<Option<String>>,
}

impl GameSpy {
    /// The number of players the game was started with, if it was started.
    pub fn started_with(&self) -> Option<u32> {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The winner the game was finished with, if it was finished.
    pub fn finished_with(&self) -> Option<String> {
        self.finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Game for GameSpy {
    fn start(&self, number_of_players: u32) {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(number_of_players);
    }

    fn finish(&self, winner: &str) {
        *self
            .finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(winner.to_string());
    }
}
