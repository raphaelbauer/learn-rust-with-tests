//! The command line side of the league.

use std::io::{self, BufRead};
use std::sync::Arc;

use crate::PlayerStore;

/// Helps players through a game of poker from the terminal.
pub struct Cli<R> {
    store: Arc<dyn PlayerStore>,
    input: R,
}

impl<R: BufRead> Cli<R> {
    /// Creates a `Cli` that reads what the user types from `input` and
    /// records wins in `store`.
    pub fn new(store: Arc<dyn PlayerStore>, input: R) -> Self {
        Cli { store, input }
    }

    /// Plays a game: reads who won from the input and records the win.
    pub fn play_poker(&mut self) -> io::Result<()> {
        let mut line = String::new();
        self.input.read_line(&mut line)?;
        self.store.record_win(extract_winner(&line));
        Ok(())
    }
}

/// Turns "Cleo wins" into "Cleo".
fn extract_winner(line: &str) -> &str {
    line.trim_end().trim_end_matches(" wins")
}
