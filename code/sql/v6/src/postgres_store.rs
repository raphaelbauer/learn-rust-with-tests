//! A player store that keeps the league in PostgreSQL.

use sqlx::PgPool;

use crate::{League, Player, PlayerStore, StoreError};

/// Stores players in a PostgreSQL database.
pub struct PostgresPlayerStore {
    pool: PgPool,
}

impl PostgresPlayerStore {
    /// Connects to the database at `database_url`, for example
    /// `postgres://user:password@localhost:5432/poker`, and creates the table
    /// the store needs, unless it's already there.
    pub async fn connect(database_url: &str) -> Result<Self, StoreError> {
        let pool = PgPool::connect(database_url).await?;
        PostgresPlayerStore::new(pool).await
    }

    /// A store that keeps its players in the database behind `pool`. Creates
    /// the table it needs, unless it's already there.
    pub async fn new(pool: PgPool) -> Result<Self, StoreError> {
        sqlx::raw_sql(include_str!("../schema.sql"))
            .execute(&pool)
            .await?;
        Ok(PostgresPlayerStore { pool })
    }
}

impl PlayerStore for PostgresPlayerStore {
    async fn record_win(&self, name: &str) -> Result<(), StoreError> {
        sqlx::query(
            "INSERT INTO players (name, wins) VALUES ($1, 1)
             ON CONFLICT (name) DO UPDATE SET wins = players.wins + 1",
        )
        .bind(name)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_player_score(&self, name: &str) -> Result<Option<u32>, StoreError> {
        let wins: Option<i32> = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
            .bind(name)
            .fetch_optional(&self.pool)
            .await?;

        match wins {
            Some(wins) => Ok(Some(wins_from_column(name, wins)?)),
            None => Ok(None),
        }
    }

    /// Players with as many wins are sorted by name.
    async fn get_league(&self) -> Result<League, StoreError> {
        let rows: Vec<PlayerRow> =
            sqlx::query_as("SELECT name, wins FROM players ORDER BY wins DESC, name")
                .fetch_all(&self.pool)
                .await?;

        let players = rows
            .into_iter()
            .map(PlayerRow::into_player)
            .collect::<Result<Vec<Player>, StoreError>>()?;
        Ok(League(players))
    }
}

/// A row of the `players` table, exactly as the database sends it.
#[derive(sqlx::FromRow)]
struct PlayerRow {
    name: String,
    wins: i32,
}

impl PlayerRow {
    /// Turns the row into a player of our league.
    fn into_player(self) -> Result<Player, StoreError> {
        let wins = wins_from_column(&self.name, self.wins)?;
        Ok(Player {
            name: self.name,
            wins,
        })
    }
}

/// Turns the wins stored for `name` into a number of wins for the league.
///
/// The column is a signed `INTEGER`, because Postgres has no unsigned
/// numbers. A negative number of wins makes no sense, so it's an error.
fn wins_from_column(name: &str, wins: i32) -> Result<u32, StoreError> {
    u32::try_from(wins).map_err(|_| StoreError::InvalidWins {
        name: name.to_string(),
        wins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn refuses_a_database_url_it_cannot_understand() {
        let result = PostgresPlayerStore::connect("not a url").await;

        assert!(matches!(result, Err(StoreError::Database(_))));
    }

    #[test]
    fn turns_a_number_of_wins_from_the_database_into_a_u32() {
        assert!(matches!(wins_from_column("Cleo", 3), Ok(3)));
    }

    #[test]
    fn turns_a_row_into_a_player() {
        let row = PlayerRow {
            name: "Cleo".to_string(),
            wins: 3,
        };

        assert_eq!(row.into_player().unwrap(), Player::new("Cleo", 3));
    }

    #[test]
    fn refuses_a_negative_number_of_wins() {
        let result = wins_from_column("Cleo", -1);

        assert!(
            matches!(&result, Err(StoreError::InvalidWins { name, wins: -1 }) if name == "Cleo"),
            "got {result:?}"
        );
    }
}
