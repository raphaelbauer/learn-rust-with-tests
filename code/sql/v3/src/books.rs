//! Books, and the repository that stores them in PostgreSQL.

use sqlx::PgPool;

/// A book we want to store. It has no id yet: the database hands that out.
#[derive(Debug, Clone, PartialEq)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}

/// A book that is stored in the database.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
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
        sqlx::query_as(
            "INSERT INTO books (title, author, copies_available)
             VALUES ($1, $2, $3)
             RETURNING id, title, author, copies_available",
        )
        .bind(&new_book.title)
        .bind(&new_book.author)
        .bind(new_book.copies_available)
        .fetch_one(&self.pool)
        .await
    }

    /// The book with this `id`, or `None` if there isn't one.
    pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, sqlx::Error> {
        sqlx::query_as("SELECT id, title, author, copies_available FROM books WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Every book, sorted by title.
    pub async fn find_all(&self) -> Result<Vec<Book>, sqlx::Error> {
        sqlx::query_as("SELECT id, title, author, copies_available FROM books ORDER BY title")
            .fetch_all(&self.pool)
            .await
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
        let dune = new_book("Dune", "Frank Herbert", 2);

        // when
        let book = repository.insert(&dune).await.unwrap();

        // then
        assert!(book.id > 0, "the database should give the book an id");
        assert_eq!(book.title, dune.title);
        assert_eq!(book.author, dune.author);
        assert_eq!(book.copies_available, dune.copies_available);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn finds_a_book_by_its_id() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let stored = repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();

        // when
        let found = repository.find_by_id(stored.id).await.unwrap();

        // then
        assert_eq!(found, Some(stored));
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn finds_nothing_for_an_unknown_id() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());

        // when
        let found = repository.find_by_id(42).await.unwrap();

        // then
        assert_eq!(found, None);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn lists_all_books_sorted_by_title() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        for book in [
            new_book("Dune", "Frank Herbert", 2),
            new_book("Brave New World", "Aldous Huxley", 1),
        ] {
            repository.insert(&book).await.unwrap();
        }

        // when
        let books = repository.find_all().await.unwrap();

        // then
        let titles: Vec<&str> = books.iter().map(|book| book.title.as_str()).collect();
        assert_eq!(titles, ["Brave New World", "Dune"]);
    }

    fn new_book(title: &str, author: &str, copies_available: i32) -> NewBook {
        NewBook {
            title: title.to_string(),
            author: author.to_string(),
            copies_available,
        }
    }
}
