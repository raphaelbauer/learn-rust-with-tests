//! The contract: what every `Library` must do.
//!
//! All checks share one library, because starting a fresh database for each
//! check would be slow. So each check uses its own books and members.
//!
//! This is test code: it panics when a library breaks a promise.

use crate::books::NewBook;
use crate::error::RepositoryError;
use crate::library::Library;

/// Checks that `library` behaves like a library should.
pub async fn library_contract(library: &impl Library) {
    lists_the_loans_of_a_member(library).await;
    refuses_to_lend_a_book_without_copies(library).await;
}

async fn lists_the_loans_of_a_member(library: &impl Library) {
    let book = library.insert(&new_book("Middlemarch", 2)).await.unwrap();

    let alices_loan = library.lend(book.id, "alice").await.unwrap();
    library.lend(book.id, "bob").await.unwrap();

    let loans = library.loans_of("alice").await.unwrap();
    assert_eq!(
        loans,
        [alices_loan],
        "a member's loans are listed, and only theirs"
    );
}

async fn refuses_to_lend_a_book_without_copies(library: &impl Library) {
    let book = library.insert(&new_book("Persuasion", 1)).await.unwrap();
    library.lend(book.id, "carol").await.unwrap();

    let result = library.lend(book.id, "dave").await;

    assert!(
        matches!(result, Err(RepositoryError::NoCopiesLeft)),
        "lending a book without copies fails with NoCopiesLeft, got {result:?}"
    );
    let loans = library.loans_of("dave").await.unwrap();
    assert_eq!(loans, [], "a refused loan leaves nothing behind");
}

fn new_book(title: &str, copies_available: i32) -> NewBook {
    NewBook {
        title: title.to_string(),
        author: "Someone".to_string(),
        copies_available,
    }
}
