//! Tests the command line app from the outside, through the crate's public API.

use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use time_v1::Cli;
use time_v1::testing::{ScheduledAlert, SpyBlindAlerter, StubPlayerStore, assert_player_win};

#[test]
fn records_chris_win_from_user_input() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let mut cli = Cli::new(store.clone(), input, dummy_blind_alerter());

    // when
    cli.play_poker().unwrap();

    // then
    assert_player_win(&store, "Chris");
}

#[test]
fn records_cleo_win_from_user_input() {
    // given
    let input = Cursor::new("Cleo wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let mut cli = Cli::new(store.clone(), input, dummy_blind_alerter());

    // when
    cli.play_poker().unwrap();

    // then
    assert_player_win(&store, "Cleo");
}

#[test]
fn schedules_printing_of_blind_values() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let blind_alerter = Arc::new(SpyBlindAlerter::default());
    let mut cli = Cli::new(store, input, blind_alerter.clone());

    // when
    cli.play_poker().unwrap();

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

/// An alerter for tests that don't care about blind alerts.
fn dummy_blind_alerter() -> Arc<SpyBlindAlerter> {
    Arc::new(SpyBlindAlerter::default())
}

/// An alert for `amount` chips, `minutes` after the game started.
fn alert(minutes: u64, amount: u32) -> ScheduledAlert {
    ScheduledAlert {
        at: Duration::from_mins(minutes),
        amount,
    }
}
