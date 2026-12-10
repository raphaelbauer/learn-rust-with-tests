//! The command line side of the league.

use std::io::{self, BufRead, Write};
use std::sync::Arc;

use crate::Game;

/// The question that starts every game.
pub const PLAYER_PROMPT: &str = "Please enter the number of players: ";

/// Helps players through a game of poker from the terminal: it reads what
/// they type and tells the game what happened.
pub struct Cli<R, W> {
    input: R,
    out: W,
    game: Arc<dyn Game>,
}

impl<R: BufRead, W: Write> Cli<R, W> {
    /// Creates a `Cli` that reads what the user types from `input`, writes
    /// to `out` and plays `game`.
    pub fn new(input: R, out: W, game: Arc<dyn Game>) -> Self {
        Cli { input, out, game }
    }

    /// Plays a game: asks for the number of players, starts the game, and
    /// finishes it once someone types who won.
    pub fn play_poker(&mut self) -> io::Result<()> {
        self.out.write_all(PLAYER_PROMPT.as_bytes())?;
        self.out.flush()?;

        // We ignore input that isn't a number for now.
        let number_of_players = self.read_line()?.trim().parse().unwrap_or(0);
        self.game.start(number_of_players);

        let winner_input = self.read_line()?;
        self.game.finish(extract_winner(&winner_input));
        Ok(())
    }

    fn read_line(&mut self) -> io::Result<String> {
        let mut line = String::new();
        self.input.read_line(&mut line)?;
        Ok(line)
    }
}

/// Turns "Cleo wins" into "Cleo".
fn extract_winner(line: &str) -> &str {
    line.trim_end().trim_end_matches(" wins")
}
