//! Keeps a league table of poker players.
//!
//! The crate is a library shared by two programs: a web server
//! (`src/bin/webserver.rs`) and a command line app (`src/bin/cli.rs`) that
//! helps a group of people play a game of poker.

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
/// threads, so every store must be `Send + Sync`.
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
