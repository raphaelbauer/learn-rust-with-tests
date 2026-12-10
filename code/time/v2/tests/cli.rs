//! Tests the command line app from the outside, through the crate's public API.

use std::io::{self, Cursor};
use std::sync::Arc;

use time_v2::testing::GameSpy;
use time_v2::{Cli, PLAYER_PROMPT};

#[test]
fn prompts_the_user_to_enter_the_number_of_players_and_starts_the_game() {
    // given
    let input = Cursor::new("7\n");
    let mut out = Vec::new();
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(String::from_utf8(out).unwrap(), PLAYER_PROMPT);
    assert_eq!(game.started_with(), Some(7));
}

#[test]
fn finishes_the_game_with_chris_as_the_winner() {
    // given
    let input = Cursor::new("5\nChris wins\n");
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(game.finished_with().as_deref(), Some("Chris"));
}

#[test]
fn finishes_the_game_with_cleo_as_the_winner() {
    // given
    let input = Cursor::new("5\nCleo wins\n");
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(game.finished_with().as_deref(), Some("Cleo"));
}
