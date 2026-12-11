//! Tests that talk to a real PostgreSQL, running in Docker.

mod common;

use common::TestDb;
use futures_util::future::join_all;
use sql_v4::{League, Player, PostgresPlayerStore};
use sqlx::PgPool;

#[tokio::test]
#[ignore = "needs Docker"]
async fn records_a_win_and_reads_the_score() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    store.record_win("Pepper").await.unwrap();

    // then
    assert_eq!(store.get_player_score("Pepper").await.unwrap(), Some(1));
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn an_unknown_player_has_no_score() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    let score = store.get_player_score("Apollo").await.unwrap();

    // then
    assert_eq!(score, None);
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn records_every_win() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    for _ in 0..3 {
        store.record_win("Floyd").await.unwrap();
    }

    // then
    assert_eq!(store.get_player_score("Floyd").await.unwrap(), Some(3));
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn counts_every_win_when_many_arrive_at_once() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    open_all_connections(&db.pool).await;

    // when
    let results = join_all((0..20).map(|_| store.record_win("Chris"))).await;

    // then
    for result in results {
        result.unwrap();
    }
    assert_eq!(store.get_player_score("Chris").await.unwrap(), Some(20));
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn stores_names_exactly_as_they_are_written() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    let names = ["O'Brien", "Robert'); DROP TABLE players;--"];

    // when
    for name in names {
        store.record_win(name).await.unwrap();
    }

    // then
    for name in names {
        assert_eq!(
            store.get_player_score(name).await.unwrap(),
            Some(1),
            "wins of {name}"
        );
    }
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn the_league_lists_players_with_the_most_wins_first() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    record_wins(&store, "Cleo", 1).await;
    record_wins(&store, "Chris", 3).await;
    record_wins(&store, "Tiest", 2).await;

    // when
    let league = store.get_league().await.unwrap();

    // then
    let want = League(vec![
        Player::new("Chris", 3),
        Player::new("Tiest", 2),
        Player::new("Cleo", 1),
    ]);
    assert_eq!(league, want);
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn players_with_as_many_wins_are_listed_by_name() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    for name in ["Tiest", "Cleo", "Chris"] {
        store.record_win(name).await.unwrap();
    }

    // when
    let league = store.get_league().await.unwrap();

    // then
    let want = League(vec![
        Player::new("Chris", 1),
        Player::new("Cleo", 1),
        Player::new("Tiest", 1),
    ]);
    assert_eq!(league, want);
}

/// Opens as many connections as the pool may hold, so that the queries that
/// follow run at the same time instead of waiting for new connections.
async fn open_all_connections(pool: &PgPool) {
    let max = pool.options().get_max_connections();
    let connections = join_all((0..max).map(|_| pool.acquire())).await;
    for connection in connections {
        connection.expect("could not open a connection");
    }
}

/// Records `wins` wins for `name`, one after the other.
async fn record_wins(store: &PostgresPlayerStore, name: &str, wins: u32) {
    for _ in 0..wins {
        store.record_win(name).await.unwrap();
    }
}
