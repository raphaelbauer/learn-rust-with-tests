//! What the programs need from a game of poker.

use tokio::sync::mpsc::UnboundedSender;

/// A game of poker, as seen by the people at the table: it starts with some
/// players, and it finishes with a winner.
pub trait Game: Send + Sync {
    /// Starts the game. Blind alerts are sent to `alerts_to` as they come up.
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>);
    fn finish(&self, winner: &str);
}
