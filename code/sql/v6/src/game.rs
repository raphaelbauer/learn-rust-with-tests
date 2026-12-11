//! What the programs need from a game of poker.

use tokio::sync::mpsc::UnboundedSender;

use crate::StoreError;

/// A game of poker, as seen by the people at the table: it starts with some
/// players, and it finishes with a winner.
pub trait Game: Send + Sync + 'static {
    /// Starts the game. Blind alerts are sent to `alerts_to` as they come up.
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>);
    /// Finishes the game and records the winner.
    fn finish(&self, winner: &str) -> impl Future<Output = Result<(), StoreError>> + Send;
}
