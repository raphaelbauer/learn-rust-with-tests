//! Talking to PostgreSQL from Rust with sqlx.
//!
//! There's no library code yet. The test checks that we can start a database
//! in Docker and run a query against it.

#[cfg(test)]
mod test_db;

#[cfg(test)]
mod tests {
    use crate::test_db::TestDb;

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
}
