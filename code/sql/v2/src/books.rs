//! Books, and the repository that stores them in PostgreSQL.

use sqlx::{PgPool, Row};

/// A book we want to store. It has no id yet: the database hands that out.
#[derive(Debug, Clone, PartialEq)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}

/// A book that is stored in the database.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}

/// Stores books in PostgreSQL, using plain SQL.
pub struct BookRepository {
    pool: PgPool,
}

impl BookRepository {
    pub fn new(pool: PgPool) -> BookRepository {
        BookRepository { pool }
    }

    /// Stores `new_book` and returns it as a `Book`, with the id the database gave it.
    pub async fn insert(&self, new_book: &NewBook) -> Result<Book, sqlx::Error> {
        let row = sqlx::query(
            "INSERT INTO books (title, author, copies_available)
             VALUES ($1, $2, $3)
             RETURNING id, title, author, copies_available",
        )
        .bind(&new_book.title)
        .bind(&new_book.author)
        .bind(new_book.copies_available)
        .fetch_one(&self.pool)
        .await?;

        Ok(Book {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            author: row.try_get("author")?,
            copies_available: row.try_get("copies_available")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_db::TestDb;

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn inserting_a_book_returns_it_with_an_id() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let dune = NewBook {
            title: "Dune".to_string(),
            author: "Frank Herbert".to_string(),
            copies_available: 2,
        };

        // when
        let book = repository.insert(&dune).await.unwrap();

        // then
        assert!(book.id > 0, "the database should give the book an id");
        assert_eq!(book.title, dune.title);
        assert_eq!(book.author, dune.author);
        assert_eq!(book.copies_available, dune.copies_available);
    }
}
