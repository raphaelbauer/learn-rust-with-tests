//! Tests the command line app from the outside, through the crate's public API.

use std::io::{self, Cursor};
use std::sync::Arc;

use sql_v5::testing::{
    GameSpy, assert_finish_called_with, assert_game_not_finished, assert_game_not_started,
    assert_game_started_with,
};
use sql_v5::{BAD_PLAYER_INPUT_ERR_MSG, BAD_WINNER_INPUT_MSG, Cli, PLAYER_PROMPT};
use tokio::sync::mpsc::{self, UnboundedSender};

#[tokio::test]
async fn starts_a_game_with_3_players_and_finishes_it_with_chris_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(
        user_sends(&["3", "Chris wins"]),
        &mut out,
        dummy_alerts_destination(),
        game.clone(),
    );

    // when
    cli.play_poker().await.unwrap();

    // then
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT]);
    assert_game_started_with(&game, 3);
    assert_finish_called_with(&game, "Chris");
}

#[tokio::test]
async fn starts_a_game_with_8_players_and_records_cleo_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(
        user_sends(&["8", "Cleo wins"]),
        io::sink(),
        dummy_alerts_destination(),
        game.clone(),
    );

    // when
    cli.play_poker().await.unwrap();

    // then
    assert_game_started_with(&game, 8);
    assert_finish_called_with(&game, "Cleo");
}

#[tokio::test]
async fn prints_an_error_and_does_not_start_the_game_when_the_number_of_players_is_not_a_number() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(
        user_sends(&["pies"]),
        &mut out,
        dummy_alerts_destination(),
        game.clone(),
    );

    // when
    cli.play_poker().await.unwrap();

    // then
    assert_game_not_started(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_PLAYER_INPUT_ERR_MSG]);
}

#[tokio::test]
async fn prints_an_error_and_does_not_finish_the_game_when_the_winner_is_unclear() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(
        user_sends(&["3", "Lloyd is a killer"]),
        &mut out,
        dummy_alerts_destination(),
        game.clone(),
    );

    // when
    cli.play_poker().await.unwrap();

    // then
    assert_game_not_finished(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_WINNER_INPUT_MSG]);
}

#[tokio::test]
async fn sends_the_blind_alerts_of_the_game_to_the_alerts_destination() {
    // given
    let game = Arc::new(GameSpy::with_blind_alert("Blind is 100"));
    let (alerts_to, mut alerts) = mpsc::unbounded_channel();
    let mut cli = Cli::new(
        user_sends(&["3", "Chris wins"]),
        io::sink(),
        alerts_to,
        game.clone(),
    );

    // when
    cli.play_poker().await.unwrap();

    // then
    assert_eq!(alerts.try_recv().as_deref(), Ok("Blind is 100"));
}

/// Somewhere to send alerts that nobody reads.
fn dummy_alerts_destination() -> UnboundedSender<String> {
    mpsc::unbounded_channel().0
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
