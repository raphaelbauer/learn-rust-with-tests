//! What the librarian needs from the place where books and loans are kept.

use crate::books::{Book, Loan, NewBook};
use crate::error::RepositoryError;

/// Somewhere to keep books and loans.
///
/// `BookRepository` keeps them in PostgreSQL. Tests use a fake that keeps them
/// in memory. The contract in `contract.rs` checks that both behave the same.
pub trait Library {
    /// Stores `new_book` and returns it with its id.
    fn insert(
        &self,
        new_book: &NewBook,
    ) -> impl Future<Output = Result<Book, RepositoryError>> + Send;

    /// Lends a copy of the book to `member`.
    /// Fails with `NoCopiesLeft`, and records nothing, when every copy is lent out.
    fn lend(
        &self,
        book_id: i64,
        member: &str,
    ) -> impl Future<Output = Result<Loan, RepositoryError>> + Send;

    /// The loans of `member`, oldest first.
    fn loans_of(
        &self,
        member: &str,
    ) -> impl Future<Output = Result<Vec<Loan>, RepositoryError>> + Send;
}
