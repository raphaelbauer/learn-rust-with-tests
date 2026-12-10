//! What can go wrong when we store, read and lend books.

use std::error::Error;
use std::fmt;

/// Why a repository operation failed.
///
/// Callers match on these variants. They never have to look inside an `sqlx::Error`.
#[derive(Debug)]
pub enum RepositoryError {
    /// There's no book with that id.
    NotFound,
    /// Another book already has that title.
    DuplicateTitle,
    /// Every copy of the book is lent out.
    NoCopiesLeft,
    /// Anything else: the database is down, the SQL is wrong, ...
    Database(sqlx::Error),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryError::NotFound => write!(f, "no such book"),
            RepositoryError::DuplicateTitle => write!(f, "a book with that title already exists"),
            RepositoryError::NoCopiesLeft => write!(f, "every copy of that book is lent out"),
            RepositoryError::Database(_) => write!(f, "the database failed"),
        }
    }
}

impl Error for RepositoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            RepositoryError::Database(err) => Some(err),
            _ => None,
        }
    }
}

/// Lets `?` turn an `sqlx::Error` into a `RepositoryError`.
///
/// Errors that break one of our constraints get their own variant.
/// Postgres names the constraint in the error.
impl From<sqlx::Error> for RepositoryError {
    fn from(err: sqlx::Error) -> Self {
        let constraint = err
            .as_database_error()
            .and_then(|db_err| db_err.constraint());
        match constraint {
            Some("books_title_key") => RepositoryError::DuplicateTitle,
            Some("books_copies_available_check") => RepositoryError::NoCopiesLeft,
            _ => RepositoryError::Database(err),
        }
    }
}
