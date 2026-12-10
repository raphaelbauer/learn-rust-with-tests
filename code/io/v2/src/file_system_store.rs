//! A player store that keeps the league as JSON in a file.

use std::io::{self, Read, Seek};
use std::sync::{Mutex, PoisonError};

use crate::{Player, PlayerStore};

/// Stores players in a database: anything we can read from and seek in.
pub struct FileSystemPlayerStore<D> {
    database: Mutex<D>,
}

impl<D> FileSystemPlayerStore<D> {
    pub fn new(database: D) -> Self {
        FileSystemPlayerStore {
            database: Mutex::new(database),
        }
    }
}

impl<D: Read + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.get_league()
            .into_iter()
            .find(|player| player.name == name)
            .map(|player| player.wins)
    }

    fn record_win(&self, _name: &str) {}

    fn get_league(&self) -> Vec<Player> {
        let mut database = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        // We have no plan for broken data yet, so for now it reads as an empty league.
        read_league(&mut *database).unwrap_or_default()
    }
}

/// Reads the whole league, starting from the beginning of the database.
fn read_league<D: Read + Seek>(database: &mut D) -> io::Result<Vec<Player>> {
    database.rewind()?;
    Ok(serde_json::from_reader(database)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn league_from_a_reader() {
        // given
        let database = Cursor::new(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        let got = store.get_league();

        // then
        let want = vec![Player::new("Cleo", 10), Player::new("Chris", 33)];
        assert_eq!(got, want);

        // read again
        assert_eq!(store.get_league(), want);
    }

    #[test]
    fn get_player_score() {
        // given
        let database = Cursor::new(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        let got = store.get_player_score("Chris");

        // then
        assert_eq!(got, Some(33));
    }
}
