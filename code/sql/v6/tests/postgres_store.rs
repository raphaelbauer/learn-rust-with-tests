//! Tests that talk to a real PostgreSQL, running in Docker.

mod common;

use common::TestDb;
use futures_util::future::join_all;
use sql_v6::testing::player_store_contract;
use sql_v6::{League, Player, PlayerStore, PostgresPlayerStore};
use sqlx::PgPool;

#[tokio::test]
#[ignore = "needs Docker"]
async fn honours_the_player_store_contract() {
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::connect(&db.url).await.unwrap();

    player_store_contract(&store).await;
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn counts_every_win_when_many_arrive_at_once() {
    // given
    let db = TestDb::start().await;
    let pool = PgPool::connect(&db.url).await.unwrap();
    open_all_connections(&pool).await;
    let store = PostgresPlayerStore::new(pool).await.unwrap();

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
    let store = PostgresPlayerStore::connect(&db.url).await.unwrap();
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
async fn players_with_as_many_wins_are_listed_by_name() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::connect(&db.url).await.unwrap();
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
