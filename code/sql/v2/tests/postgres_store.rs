//! Tests that talk to a real PostgreSQL, running in Docker.

mod common;

use common::TestDb;
use sql_v2::PostgresPlayerStore;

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
