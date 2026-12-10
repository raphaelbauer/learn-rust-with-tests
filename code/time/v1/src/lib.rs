//! Keeps a league table of poker players.
//!
//! The crate is a library shared by two programs: a web server
//! (`src/bin/webserver.rs`) and a command line app (`src/bin/cli.rs`).

mod blind_alerter;
mod cli;
mod file_system_store;
mod league;
mod server;
mod tape;
pub mod testing;

pub use blind_alerter::{BlindAlerter, print_alerts_to};
pub use cli::Cli;
pub use file_system_store::FileSystemPlayerStore;
pub use league::{League, Player};
pub use server::player_server;

/// Stores score information about players.
///
/// The server shares one store between many requests running on different
/// threads, so every store must be `Send + Sync`.
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
