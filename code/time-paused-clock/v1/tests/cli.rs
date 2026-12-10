//! Tests the command line app from the outside, through the crate's public API.

use std::io::{self, Cursor};
use std::sync::Arc;

use time_paused_clock_v1::testing::GameSpy;
use time_paused_clock_v1::{BAD_PLAYER_INPUT_ERR_MSG, BAD_WINNER_INPUT_MSG, Cli, PLAYER_PROMPT};

#[test]
fn starts_a_game_with_3_players_and_finishes_it_with_chris_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(user_sends(&["3", "Chris wins"]), &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT]);
    assert_game_started_with(&game, 3);
    assert_finish_called_with(&game, "Chris");
}

#[test]
fn starts_a_game_with_8_players_and_records_cleo_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(user_sends(&["8", "Cleo wins"]), io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_started_with(&game, 8);
    assert_finish_called_with(&game, "Cleo");
}

#[test]
fn prints_an_error_and_does_not_start_the_game_when_the_number_of_players_is_not_a_number() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(user_sends(&["pies"]), &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_not_started(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_PLAYER_INPUT_ERR_MSG]);
}

#[test]
fn prints_an_error_and_does_not_finish_the_game_when_the_winner_is_unclear() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(
        user_sends(&["3", "Lloyd is a killer"]),
        &mut out,
        game.clone(),
    );

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_not_finished(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_WINNER_INPUT_MSG]);
}

/// Input as if the user typed each line and pressed enter.
fn user_sends(lines: &[&str]) -> Cursor<String> {
    let mut input = String::new();
    for line in lines {
        input.push_str(line);
        input.push('\n');
    }
    Cursor::new(input)
}

#[track_caller]
fn assert_messages_sent_to_user(out: &[u8], messages: &[&str]) {
    let got = String::from_utf8_lossy(out);
    let want = messages.concat();
    assert_eq!(got, want, "unexpected messages sent to the user");
}

#[track_caller]
fn assert_game_started_with(game: &GameSpy, number_of_players: u32) {
    assert_eq!(
        game.started_with(),
        Some(number_of_players),
        "game was not started with the right number of players"
    );
}

#[track_caller]
fn assert_game_not_started(game: &GameSpy) {
    assert_eq!(game.started_with(), None, "game should not have started");
}

#[track_caller]
fn assert_finish_called_with(game: &GameSpy, winner: &str) {
    assert_eq!(
        game.finished_with().as_deref(),
        Some(winner),
        "game was not finished with the right winner"
    );
}

#[track_caller]
fn assert_game_not_finished(game: &GameSpy) {
    assert_eq!(game.finished_with(), None, "game should not have finished");
}
