//! Tests the command line app from the outside, through the crate's public API.

use std::io::Cursor;
use std::sync::Arc;

use command_line_v3::Cli;
use command_line_v3::testing::{StubPlayerStore, assert_player_win};

#[test]
fn records_chris_win_from_user_input() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let mut cli = Cli::new(store.clone(), input);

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
    let mut cli = Cli::new(store.clone(), input);

    // when
    cli.play_poker().unwrap();

    // then
    assert_player_win(&store, "Cleo");
}
