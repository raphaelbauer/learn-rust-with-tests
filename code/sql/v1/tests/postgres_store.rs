//! Tests that talk to a real PostgreSQL, running in Docker.

mod common;

use common::TestDb;

#[tokio::test]
#[ignore = "needs Docker"]
async fn postgres_adds_numbers() {
    // given
    let db = TestDb::start().await;

    // when
    let sum: i32 = sqlx::query_scalar("SELECT 1 + 1")
        .fetch_one(&db.pool)
        .await
        .unwrap();

    // then
    assert_eq!(sum, 2);
}
