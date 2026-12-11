//! What can go wrong when we store and read players.

use std::error::Error;
use std::{fmt, io};

/// Why a player store could not do what it was asked.
///
/// Callers can tell what went wrong without knowing which crate talks to the
/// database.
#[derive(Debug)]
pub enum StoreError {
    /// The database failed: it can't be reached, a query went wrong, ...
    Database(sqlx::Error),
    /// The database holds a number of wins that can't be right.
    InvalidWins { name: String, wins: i32 },
    /// The league could not be saved to its file.
    File(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Database(_) => write!(f, "the database failed"),
            StoreError::InvalidWins { name, wins } => {
                write!(
                    f,
                    "{name} has {wins} wins in the database, which can't be right"
                )
            }
            StoreError::File(_) => write!(f, "could not save the league to its file"),
        }
    }
}

impl Error for StoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            StoreError::Database(err) => Some(err),
            StoreError::InvalidWins { .. } => None,
            StoreError::File(err) => Some(err),
        }
    }
}

/// Lets `?` turn an `sqlx::Error` into a `StoreError`.
impl From<sqlx::Error> for StoreError {
    fn from(err: sqlx::Error) -> Self {
        StoreError::Database(err)
    }
}

/// Lets `?` turn an `io::Error` into a `StoreError`.
impl From<io::Error> for StoreError {
    fn from(err: io::Error) -> Self {
        StoreError::File(err)
    }
}
