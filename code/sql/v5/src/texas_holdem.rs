//! A game of Texas Hold'em, where the blinds go up as time passes.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

use crate::{BlindAlerter, Game, PlayerStore, StoreError};

/// The blind amounts, in the order the game goes through them.
const BLINDS: [u32; 11] = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];

/// Runs a game of Texas Hold'em: alerts the players when the blind goes up,
/// and records the winner.
pub struct TexasHoldem<S> {
    alerter: Arc<dyn BlindAlerter>,
    store: Arc<S>,
}

impl<S: PlayerStore> TexasHoldem<S> {
    pub fn new(alerter: Arc<dyn BlindAlerter>, store: Arc<S>) -> Self {
        TexasHoldem { alerter, store }
    }
}

impl<S: PlayerStore> Game for TexasHoldem<S> {
    /// Schedules an alert for every blind. The more players there are, the
    /// longer each blind lasts: five minutes, plus one per player.
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>) {
        let blind_increment = Duration::from_mins(5 + u64::from(number_of_players));

        let mut blind_time = Duration::ZERO;
        for blind in BLINDS {
            self.alerter
                .schedule_alert_at(blind_time, blind, alerts_to.clone());
            blind_time += blind_increment;
        }
    }

    async fn finish(&self, winner: &str) -> Result<(), StoreError> {
        self.store.record_win(winner).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    use crate::testing::{ScheduledAlert, SpyBlindAlerter, StubPlayerStore, assert_player_win};

    #[test]
    fn schedules_alerts_on_game_start_for_5_players() {
        // given
        let blind_alerter = Arc::new(SpyBlindAlerter::default());
        let game = TexasHoldem::new(blind_alerter.clone(), dummy_player_store());

        // when
        game.start(5, dummy_alerts_destination());

        // then
        let want = vec![
            alert(0, 100),
            alert(10, 200),
            alert(20, 300),
            alert(30, 400),
            alert(40, 500),
            alert(50, 600),
            alert(60, 800),
            alert(70, 1000),
            alert(80, 2000),
            alert(90, 4000),
            alert(100, 8000),
        ];
        assert_eq!(blind_alerter.alerts(), want);
    }

    #[test]
    fn schedules_alerts_on_game_start_for_7_players() {
        // given
        let blind_alerter = Arc::new(SpyBlindAlerter::default());
        let game = TexasHoldem::new(blind_alerter.clone(), dummy_player_store());

        // when
        game.start(7, dummy_alerts_destination());

        // then
        let want = vec![
            alert(0, 100),
            alert(12, 200),
            alert(24, 300),
            alert(36, 400),
            alert(48, 500),
            alert(60, 600),
            alert(72, 800),
            alert(84, 1000),
            alert(96, 2000),
            alert(108, 4000),
            alert(120, 8000),
        ];
        assert_eq!(blind_alerter.alerts(), want);
    }

    #[tokio::test]
    async fn records_the_winner_when_the_game_finishes() {
        // given
        let store = Arc::new(StubPlayerStore::default());
        let game = TexasHoldem::new(dummy_blind_alerter(), store.clone());

        // when
        game.finish("Ruth").await.unwrap();

        // then
        assert_player_win(&store, "Ruth");
    }

    /// An alert for `amount` chips, `minutes` after the game started.
    fn alert(minutes: u64, amount: u32) -> ScheduledAlert {
        ScheduledAlert {
            at: Duration::from_mins(minutes),
            amount,
        }
    }

    /// Somewhere to send alerts that nobody reads.
    fn dummy_alerts_destination() -> UnboundedSender<String> {
        mpsc::unbounded_channel().0
    }

    fn dummy_blind_alerter() -> Arc<SpyBlindAlerter> {
        Arc::new(SpyBlindAlerter::default())
    }

    fn dummy_player_store() -> Arc<StubPlayerStore> {
        Arc::new(StubPlayerStore::default())
    }
}
