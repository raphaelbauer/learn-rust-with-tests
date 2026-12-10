//! What the command line app needs from a game of poker.

/// A game of poker, as seen by the people at the table: it starts with some
/// players, and it finishes with a winner.
pub trait Game: Send + Sync {
    fn start(&self, number_of_players: u32);
    fn finish(&self, winner: &str);
}
