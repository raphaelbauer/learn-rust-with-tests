//! The command line side of the league.

use std::sync::Arc;

use crate::PlayerStore;

/// Helps players through a game of poker from the terminal.
pub struct Cli {
    store: Arc<dyn PlayerStore>,
}

impl Cli {
    /// Plays a game: for now, that just records a win.
    pub fn play_poker(&self) {
        self.store.record_win("Cleo");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::testing::StubPlayerStore;

    #[test]
    fn records_a_win() {
        // given
        let store = Arc::new(StubPlayerStore::default());
        let cli = Cli {
            store: store.clone(),
        };

        // when
        cli.play_poker();

        // then
        assert_eq!(
            store.win_calls().len(),
            1,
            "expected a win call but didn't get any"
        );
    }
}
