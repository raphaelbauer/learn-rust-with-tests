//! A library that keeps everything in memory: a fake for fast tests.

use std::sync::{Mutex, MutexGuard};

use crate::books::{Book, Loan, NewBook};
use crate::error::RepositoryError;
use crate::library::Library;

/// Keeps books and loans in `Vec`s. The contract checks that it behaves like
/// `BookRepository`.
#[derive(Default)]
pub struct InMemoryLibrary {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    books: Vec<Book>,
    loans: Vec<Loan>,
}

impl InMemoryLibrary {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("another test panicked while holding the lock")
    }
}

impl Library for InMemoryLibrary {
    async fn insert(&self, new_book: &NewBook) -> Result<Book, RepositoryError> {
        let mut state = self.state();
        let book = Book {
            id: state.books.len() as i64 + 1,
            title: new_book.title.clone(),
            author: new_book.author.clone(),
            copies_available: new_book.copies_available,
        };
        state.books.push(book.clone());
        Ok(book)
    }

    async fn lend(&self, book_id: i64, member: &str) -> Result<Loan, RepositoryError> {
        let mut state = self.state();
        let book = state
            .books
            .iter_mut()
            .find(|book| book.id == book_id)
            .ok_or(RepositoryError::NotFound)?;
        if book.copies_available == 0 {
            return Err(RepositoryError::NoCopiesLeft);
        }
        book.copies_available -= 1;

        let loan = Loan {
            id: state.loans.len() as i64 + 1,
            book_id,
            member: member.to_string(),
        };
        state.loans.push(loan.clone());
        Ok(loan)
    }

    async fn loans_of(&self, member: &str) -> Result<Vec<Loan>, RepositoryError> {
        let state = self.state();
        Ok(state
            .loans
            .iter()
            .filter(|loan| loan.member == member)
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::library_contract;

    #[tokio::test]
    async fn in_memory_library_honours_the_library_contract() {
        library_contract(&InMemoryLibrary::default()).await;
    }
}
