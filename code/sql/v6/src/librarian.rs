//! The librarian: lends books, following the rules of the library.

use std::error::Error;
use std::fmt;

use crate::books::Loan;
use crate::error::RepositoryError;
use crate::library::Library;

/// How many books a member may have at the same time.
pub const MAX_LOANS: usize = 3;

/// Why a member can't borrow a book.
#[derive(Debug)]
pub enum LendingError {
    /// The member already has `MAX_LOANS` books.
    LimitReached,
    /// The library couldn't lend the book: no copies left, no such book, ...
    Library(RepositoryError),
}

impl fmt::Display for LendingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LendingError::LimitReached => write!(f, "you already have {MAX_LOANS} books"),
            LendingError::Library(_) => write!(f, "the library could not lend the book"),
        }
    }
}

impl Error for LendingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LendingError::Library(err) => Some(err),
            LendingError::LimitReached => None,
        }
    }
}

impl From<RepositoryError> for LendingError {
    fn from(err: RepositoryError) -> Self {
        LendingError::Library(err)
    }
}

/// Lends books to members, at most `MAX_LOANS` to each.
pub struct Librarian<L> {
    library: L,
}

impl<L: Library> Librarian<L> {
    pub fn new(library: L) -> Librarian<L> {
        Librarian { library }
    }

    /// Lends the book to `member`, unless they already have `MAX_LOANS` books.
    pub async fn lend(&self, book_id: i64, member: &str) -> Result<Loan, LendingError> {
        let loans = self.library.loans_of(member).await?;
        if loans.len() >= MAX_LOANS {
            return Err(LendingError::LimitReached);
        }
        Ok(self.library.lend(book_id, member).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::NewBook;
    use crate::in_memory::InMemoryLibrary;

    #[tokio::test]
    async fn lends_a_book_to_a_member() {
        // given
        let library = InMemoryLibrary::default();
        let dune = library.insert(&new_book("Dune")).await.unwrap();
        let librarian = Librarian::new(library);

        // when
        let loan = librarian.lend(dune.id, "alice").await.unwrap();

        // then
        assert_eq!(loan.book_id, dune.id);
        assert_eq!(loan.member, "alice");
    }

    #[tokio::test]
    async fn a_member_cannot_borrow_more_than_three_books() {
        // given
        let library = InMemoryLibrary::default();
        let mut books = Vec::new();
        for title in ["Dune", "Emma", "Ulysses", "Beloved"] {
            books.push(library.insert(&new_book(title)).await.unwrap());
        }
        let librarian = Librarian::new(library);
        for book in &books[..3] {
            librarian.lend(book.id, "alice").await.unwrap();
        }

        // when
        let result = librarian.lend(books[3].id, "alice").await;

        // then
        assert!(
            matches!(result, Err(LendingError::LimitReached)),
            "expected LimitReached, got {result:?}"
        );
    }

    #[tokio::test]
    async fn the_limit_is_per_member() {
        // given
        let library = InMemoryLibrary::default();
        let dune = library.insert(&new_book("Dune")).await.unwrap();
        let librarian = Librarian::new(library);
        for _ in 0..MAX_LOANS {
            librarian.lend(dune.id, "alice").await.unwrap();
        }

        // when
        let result = librarian.lend(dune.id, "bob").await;

        // then
        assert!(result.is_ok(), "expected a loan for bob, got {result:?}");
    }

    /// A book with plenty of copies.
    fn new_book(title: &str) -> NewBook {
        NewBook {
            title: title.to_string(),
            author: "Someone".to_string(),
            copies_available: 10,
        }
    }
}
