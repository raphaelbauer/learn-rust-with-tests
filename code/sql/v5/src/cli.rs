//! The command line side of the league.

use std::io::{self, Write};
use std::sync::Arc;

use tokio::io::{AsyncBufRead, AsyncBufReadExt};
use tokio::sync::mpsc::UnboundedSender;

use crate::Game;

/// The question that starts every game.
pub const PLAYER_PROMPT: &str = "Please enter the number of players: ";

/// What we say when the number of players isn't a number.
pub const BAD_PLAYER_INPUT_ERR_MSG: &str =
    "That's not a number of players. Please start again and type a number, like 5.\n";

/// What we say when we can't tell who won.
pub const BAD_WINNER_INPUT_MSG: &str =
    "Sorry, I didn't get who won. Type the winner like this: Ruth wins\n";

/// Helps players through a game of poker from the terminal: it reads what
/// they type and tells the game what happened.
pub struct Cli<R, W, G> {
    input: R,
    out: W,
    alerts_to: UnboundedSender<String>,
    game: Arc<G>,
}

impl<R: AsyncBufRead + Unpin, W: Write, G: Game> Cli<R, W, G> {
    /// Creates a `Cli` that reads what the user types from `input`, writes
    /// to `out` and plays `game`. The game's blind alerts go to `alerts_to`.
    pub fn new(input: R, out: W, alerts_to: UnboundedSender<String>, game: Arc<G>) -> Self {
        Cli {
            input,
            out,
            alerts_to,
            game,
        }
    }

    /// Plays a game: asks for the number of players, starts the game, and
    /// finishes it once someone types who won.
    pub async fn play_poker(&mut self) -> io::Result<()> {
        self.tell_user(PLAYER_PROMPT)?;

        let Ok(number_of_players) = self.read_line().await?.trim().parse() else {
            return self.tell_user(BAD_PLAYER_INPUT_ERR_MSG);
        };
        self.game.start(number_of_players, self.alerts_to.clone());

        let winner_input = self.read_line().await?;
        let Some(winner) = extract_winner(&winner_input) else {
            return self.tell_user(BAD_WINNER_INPUT_MSG);
        };
        // If the win can't be stored, the error travels on as an `io::Error`,
        // with the store's error inside.
        self.game.finish(winner).await.map_err(io::Error::other)
    }

    /// Writes `message` and makes sure it shows up straight away.
    fn tell_user(&mut self, message: &str) -> io::Result<()> {
        self.out.write_all(message.as_bytes())?;
        self.out.flush()
    }

    async fn read_line(&mut self) -> io::Result<String> {
        let mut line = String::new();
        self.input.read_line(&mut line).await?;
        Ok(line)
    }
}

/// Turns "Cleo wins" into "Cleo". Anything else has no winner in it.
fn extract_winner(line: &str) -> Option<&str> {
    line.trim_end().strip_suffix(" wins")
}
