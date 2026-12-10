//! Storing books in PostgreSQL with plain SQL and sqlx.

use sqlx::PgPool;

pub mod books;
pub mod error;
pub mod librarian;
pub mod library;

#[cfg(test)]
mod contract;
#[cfg(test)]
mod in_memory;
#[cfg(test)]
mod test_db;

/// Creates the tables in `schema.sql`, unless they already exist.
pub async fn create_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("../schema.sql"))
        .execute(pool)
        .await?;
    Ok(())
}
