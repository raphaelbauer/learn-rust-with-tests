//! Test doubles for code that works with a `PlayerStore`.
//!
//! They are public so that our own tests in `tests/`, and anyone else who
//! uses this crate, can use them instead of writing their own.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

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
    fn schedule_alert_at(&self, after: Duration, amount: u32, _to: UnboundedSender<String>) {
        self.alerts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ScheduledAlert { at: after, amount });
    }
}

/// A `Game` for tests: it remembers how it was started and how it finished.
/// It can also send a canned blind alert when it starts.
#[derive(Default)]
pub struct GameSpy {
    blind_alert: Option<String>,
    started_with: Mutex<Option<u32>>,
    finished_with: Mutex<Option<String>>,
}

impl GameSpy {
    /// A spy that sends `alert` to the alerts destination when the game starts.
    pub fn with_blind_alert(alert: &str) -> Self {
        GameSpy {
            blind_alert: Some(alert.to_string()),
            ..Default::default()
        }
    }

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
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>) {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(number_of_players);

        if let Some(alert) = &self.blind_alert {
            let _ = alerts_to.send(alert.clone());
        }
    }

    fn finish(&self, winner: &str) {
        *self
            .finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(winner.to_string());
    }
}

#[track_caller]
pub fn assert_game_started_with(game: &GameSpy, number_of_players: u32) {
    assert_eq!(
        game.started_with(),
        Some(number_of_players),
        "game was not started with the right number of players"
    );
}

#[track_caller]
pub fn assert_game_not_started(game: &GameSpy) {
    assert_eq!(game.started_with(), None, "game should not have started");
}

#[track_caller]
pub fn assert_finish_called_with(game: &GameSpy, winner: &str) {
    assert_eq!(
        game.finished_with().as_deref(),
        Some(winner),
        "game was not finished with the right winner"
    );
}

#[track_caller]
pub fn assert_game_not_finished(game: &GameSpy) {
    assert_eq!(game.finished_with(), None, "game should not have finished");
}
