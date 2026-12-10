//! The command line side of the league.

use std::io::{self, BufRead};
use std::sync::Arc;
use std::time::Duration;

use crate::{BlindAlerter, PlayerStore};

/// Helps players through a game of poker from the terminal.
pub struct Cli<R> {
    store: Arc<dyn PlayerStore>,
    input: R,
    alerter: Arc<dyn BlindAlerter>,
}

impl<R: BufRead> Cli<R> {
    /// Creates a `Cli` that reads what the user types from `input`, records
    /// wins in `store` and uses `alerter` to tell everyone about the blinds.
    pub fn new(store: Arc<dyn PlayerStore>, input: R, alerter: Arc<dyn BlindAlerter>) -> Self {
        Cli {
            store,
            input,
            alerter,
        }
    }

    /// Plays a game: reads who won from the input and records the win.
    pub fn play_poker(&mut self) -> io::Result<()> {
        self.schedule_blind_alerts();

        let mut line = String::new();
        self.input.read_line(&mut line)?;
        self.store.record_win(extract_winner(&line));
        Ok(())
    }

    /// Schedules an alert for every blind, ten minutes apart.
    fn schedule_blind_alerts(&self) {
        let blinds = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];
        let mut blind_time = Duration::ZERO;
        for blind in blinds {
            self.alerter.schedule_alert_at(blind_time, blind);
            blind_time += Duration::from_mins(10);
        }
    }
}

/// Turns "Cleo wins" into "Cleo".
fn extract_winner(line: &str) -> &str {
    line.trim_end().trim_end_matches(" wins")
}
