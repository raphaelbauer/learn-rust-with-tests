//! Keeps a league table of poker players.
//!
//! The crate is a library shared by two programs: a web server
//! (`src/bin/webserver.rs`) and a command line app (`src/bin/cli.rs`) that
//! helps a group of people play a game of poker. Both keep the league in
//! PostgreSQL.

mod blind_alerter;
mod cli;
mod error;
mod file_system_store;
mod game;
mod league;
mod postgres_store;
mod server;
mod tape;
pub mod testing;
mod texas_holdem;

pub use blind_alerter::{BlindAlerter, alert_when_due};
pub use cli::{BAD_PLAYER_INPUT_ERR_MSG, BAD_WINNER_INPUT_MSG, Cli, PLAYER_PROMPT};
pub use error::StoreError;
pub use file_system_store::FileSystemPlayerStore;
pub use game::Game;
pub use league::{League, Player};
pub use postgres_store::PostgresPlayerStore;
pub use server::player_server;
pub use texas_holdem::TexasHoldem;

/// Stores score information about players.
///
/// The server shares one store between many requests running on different
/// threads, so every store must be `Send + Sync`. It keeps the store for as
/// long as it runs, so a store can't borrow anything that lives shorter than
/// that: it must be `'static`.
///
/// Reading and writing files or talking to a database takes time and can
/// fail, so every method is async and returns a `Result`.
pub trait PlayerStore: Send + Sync + 'static {
    /// The number of wins of `name`, or `None` if they have never won.
    fn get_player_score(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Option<u32>, StoreError>> + Send;

    /// Records a win for `name`. A player we haven't seen before starts with
    /// one win.
    fn record_win(&self, name: &str) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// Every player, with the most wins first.
    fn get_league(&self) -> impl Future<Output = Result<League, StoreError>> + Send;
}
