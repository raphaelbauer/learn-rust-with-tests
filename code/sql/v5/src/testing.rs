//! Test doubles for code that works with a `PlayerStore`, and the contract
//! that every `PlayerStore` must honour.
//!
//! They are public so that our own tests in `tests/`, and anyone else who
//! uses this crate, can use them instead of writing their own.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

use crate::{BlindAlerter, Game, League, Player, PlayerStore, StoreError};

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
    async fn get_player_score(&self, name: &str) -> Result<Option<u32>, StoreError> {
        Ok(self.scores.get(name).copied())
    }

    async fn record_win(&self, name: &str) -> Result<(), StoreError> {
        self.win_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(name.to_string());
        Ok(())
    }

    async fn get_league(&self) -> Result<League, StoreError> {
        Ok(self.league.clone())
    }
}

/// A `PlayerStore` for tests that fails at everything, like a database that
/// can't be reached.
pub struct BrokenPlayerStore;

impl PlayerStore for BrokenPlayerStore {
    async fn get_player_score(&self, _name: &str) -> Result<Option<u32>, StoreError> {
        Err(database_is_down())
    }

    async fn record_win(&self, _name: &str) -> Result<(), StoreError> {
        Err(database_is_down())
    }

    async fn get_league(&self) -> Result<League, StoreError> {
        Err(database_is_down())
    }
}

/// What sqlx says when no connection to the database came free in time.
fn database_is_down() -> StoreError {
    StoreError::Database(sqlx::Error::PoolTimedOut)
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

    async fn finish(&self, winner: &str) -> Result<(), StoreError> {
        *self
            .finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(winner.to_string());
        Ok(())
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

/// Checks that `store` does what every `PlayerStore` promises.
///
/// The checks share one store, because a fresh database for every check
/// would be slow. So each check uses players of its own. Like the assertions
/// above, the contract panics when the store breaks a promise.
pub async fn player_store_contract(store: &impl PlayerStore) {
    a_player_who_never_won_has_no_score(store).await;
    counts_every_win_of_a_player(store).await;
    the_league_lists_the_most_wins_first(store).await;
}

async fn a_player_who_never_won_has_no_score(store: &impl PlayerStore) {
    let score = store.get_player_score("Apollo").await;

    assert!(
        matches!(score, Ok(None)),
        "a player who never won has no score, got {score:?}"
    );
}

async fn counts_every_win_of_a_player(store: &impl PlayerStore) {
    record_wins(store, "Ruth", 3).await;

    let score = store.get_player_score("Ruth").await;

    assert!(
        matches!(score, Ok(Some(3))),
        "every win is counted, got {score:?}"
    );
}

async fn the_league_lists_the_most_wins_first(store: &impl PlayerStore) {
    record_wins(store, "Leia", 1).await;
    record_wins(store, "Han", 3).await;
    record_wins(store, "Chewie", 2).await;

    let league = store
        .get_league()
        .await
        .unwrap_or_else(|err| panic!("could not get the league: {err}"));

    // Other checks add players too. Only ours matter here.
    let ours: Vec<Player> = league
        .0
        .into_iter()
        .filter(|player| ["Leia", "Han", "Chewie"].contains(&player.name.as_str()))
        .collect();
    let want = vec![
        Player::new("Han", 3),
        Player::new("Chewie", 2),
        Player::new("Leia", 1),
    ];
    assert_eq!(ours, want, "the league lists the most wins first");
}

async fn record_wins(store: &impl PlayerStore, name: &str, wins: u32) {
    for _ in 0..wins {
        store
            .record_win(name)
            .await
            .unwrap_or_else(|err| panic!("could not record a win for {name}: {err}"));
    }
}
