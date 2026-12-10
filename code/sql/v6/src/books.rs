//! Books and loans, and the repository that stores them in PostgreSQL.

use sqlx::PgPool;

use crate::error::RepositoryError;
use crate::library::Library;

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

/// One copy of a book, lent to a member of the library.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Loan {
    pub id: i64,
    pub book_id: i64,
    pub member: String,
}

/// Stores books and loans in PostgreSQL, using plain SQL.
pub struct BookRepository {
    pool: PgPool,
}

impl BookRepository {
    pub fn new(pool: PgPool) -> BookRepository {
        BookRepository { pool }
    }

    /// The book with this `id`, or `None` if there isn't one.
    pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, RepositoryError> {
        let book =
            sqlx::query_as("SELECT id, title, author, copies_available FROM books WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(book)
    }

    /// Every book, sorted by title.
    pub async fn find_all(&self) -> Result<Vec<Book>, RepositoryError> {
        let books =
            sqlx::query_as("SELECT id, title, author, copies_available FROM books ORDER BY title")
                .fetch_all(&self.pool)
                .await?;
        Ok(books)
    }

    /// Every book by `author`, sorted by title.
    pub async fn find_by_author(&self, author: &str) -> Result<Vec<Book>, RepositoryError> {
        let books = sqlx::query_as(
            "SELECT id, title, author, copies_available FROM books
             WHERE author = $1
             ORDER BY title",
        )
        .bind(author)
        .fetch_all(&self.pool)
        .await?;
        Ok(books)
    }

    /// Saves the title, author and copies of `book`, which must already be stored.
    pub async fn update(&self, book: &Book) -> Result<(), RepositoryError> {
        let result = sqlx::query(
            "UPDATE books SET title = $1, author = $2, copies_available = $3 WHERE id = $4",
        )
        .bind(&book.title)
        .bind(&book.author)
        .bind(book.copies_available)
        .bind(book.id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    /// Removes the book with this `id`.
    pub async fn delete(&self, id: i64) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM books WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }
}

impl Library for BookRepository {
    /// Stores `new_book` and returns it as a `Book`, with the id the database gave it.
    async fn insert(&self, new_book: &NewBook) -> Result<Book, RepositoryError> {
        let book = sqlx::query_as(
            "INSERT INTO books (title, author, copies_available)
             VALUES ($1, $2, $3)
             RETURNING id, title, author, copies_available",
        )
        .bind(&new_book.title)
        .bind(&new_book.author)
        .bind(new_book.copies_available)
        .fetch_one(&self.pool)
        .await?;
        Ok(book)
    }

    /// Lends a copy of the book to `member`: records a loan and takes a copy
    /// off the shelf. Either both happen, or neither does.
    async fn lend(&self, book_id: i64, member: &str) -> Result<Loan, RepositoryError> {
        let mut tx = self.pool.begin().await?;

        let loan = sqlx::query_as(
            "INSERT INTO loans (book_id, member) VALUES ($1, $2) RETURNING id, book_id, member",
        )
        .bind(book_id)
        .bind(member)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("UPDATE books SET copies_available = copies_available - 1 WHERE id = $1")
            .bind(book_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(loan)
    }

    /// The loans of `member`, oldest first.
    async fn loans_of(&self, member: &str) -> Result<Vec<Loan>, RepositoryError> {
        let loans =
            sqlx::query_as("SELECT id, book_id, member FROM loans WHERE member = $1 ORDER BY id")
                .bind(member)
                .fetch_all(&self.pool)
                .await?;
        Ok(loans)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::library_contract;
    use crate::test_db::TestDb;

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn book_repository_honours_the_library_contract() {
        let db = TestDb::start().await;
        library_contract(&BookRepository::new(db.pool.clone())).await;
    }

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
        assert_eq!(titles(&books), ["Brave New World", "Dune"]);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn updates_a_book() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let stored = repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();
        let changed = Book {
            copies_available: 5,
            ..stored.clone()
        };

        // when
        repository.update(&changed).await.unwrap();

        // then
        let found = repository.find_by_id(stored.id).await.unwrap();
        assert_eq!(found, Some(changed));
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn updating_an_unknown_book_fails_with_not_found() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let unknown = Book {
            id: 42,
            title: "The Book of Sand".to_string(),
            author: "Jorge Luis Borges".to_string(),
            copies_available: 1,
        };

        // when
        let result = repository.update(&unknown).await;

        // then
        assert!(
            matches!(result, Err(RepositoryError::NotFound)),
            "expected NotFound, got {result:?}"
        );
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn deletes_a_book() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let stored = repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();

        // when
        repository.delete(stored.id).await.unwrap();

        // then
        assert_eq!(repository.find_by_id(stored.id).await.unwrap(), None);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn deleting_an_unknown_book_fails_with_not_found() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());

        // when
        let result = repository.delete(42).await;

        // then
        assert!(
            matches!(result, Err(RepositoryError::NotFound)),
            "expected NotFound, got {result:?}"
        );
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn refuses_a_second_book_with_the_same_title() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();

        // when
        let result = repository
            .insert(&new_book("Dune", "Someone Else", 1))
            .await;

        // then
        assert!(
            matches!(result, Err(RepositoryError::DuplicateTitle)),
            "expected DuplicateTitle, got {result:?}"
        );
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn finds_books_by_an_author_with_a_quote_in_their_name() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        for book in [
            new_book("The Third Policeman", "Flann O'Brien", 1),
            new_book("Dune", "Frank Herbert", 2),
            new_book("At Swim-Two-Birds", "Flann O'Brien", 1),
        ] {
            repository.insert(&book).await.unwrap();
        }

        // when
        let books = repository.find_by_author("Flann O'Brien").await.unwrap();

        // then
        assert_eq!(titles(&books), ["At Swim-Two-Birds", "The Third Policeman"]);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn an_author_name_is_never_run_as_sql() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();

        // when
        let books = repository
            .find_by_author("nobody' OR 'a' = 'a")
            .await
            .unwrap();

        // then
        assert_eq!(books, []);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn lending_a_book_records_a_loan_and_takes_a_copy() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let book = repository
            .insert(&new_book("Dune", "Frank Herbert", 2))
            .await
            .unwrap();

        // when
        let loan = repository.lend(book.id, "alice").await.unwrap();

        // then
        assert_eq!(repository.loans_of("alice").await.unwrap(), [loan]);
        assert_eq!(copies_available(&repository, book.id).await, 1);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn lending_a_book_without_copies_fails_and_leaves_no_loan_behind() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let book = repository
            .insert(&new_book("Dune", "Frank Herbert", 0))
            .await
            .unwrap();

        // when
        let result = repository.lend(book.id, "alice").await;

        // then
        assert!(
            matches!(result, Err(RepositoryError::NoCopiesLeft)),
            "expected NoCopiesLeft, got {result:?}"
        );
        assert_eq!(repository.loans_of("alice").await.unwrap(), []);
    }

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn only_one_of_two_members_gets_the_last_copy() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let book = repository
            .insert(&new_book("Dune", "Frank Herbert", 1))
            .await
            .unwrap();

        // when
        let (alice, bob) = tokio::join!(
            repository.lend(book.id, "alice"),
            repository.lend(book.id, "bob"),
        );

        // then
        assert!(
            alice.is_ok() != bob.is_ok(),
            "expected exactly one loan, got {alice:?} and {bob:?}"
        );
        assert_eq!(copies_available(&repository, book.id).await, 0);
    }

    async fn copies_available(repository: &BookRepository, id: i64) -> i32 {
        let book = repository.find_by_id(id).await.unwrap().unwrap();
        book.copies_available
    }

    fn new_book(title: &str, author: &str, copies_available: i32) -> NewBook {
        NewBook {
            title: title.to_string(),
            author: author.to_string(),
            copies_available,
        }
    }

    fn titles(books: &[Book]) -> Vec<&str> {
        books.iter().map(|book| book.title.as_str()).collect()
    }
}
