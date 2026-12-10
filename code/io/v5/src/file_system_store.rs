//! A player store that keeps the league as JSON in a file.

use std::io::{self, Read, Seek, Write};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{League, Player, PlayerStore};

/// Stores players in a database: anything we can read, write and seek in.
pub struct FileSystemPlayerStore<D> {
    database: Mutex<D>,
}

impl<D> FileSystemPlayerStore<D> {
    pub fn new(database: D) -> Self {
        FileSystemPlayerStore {
            database: Mutex::new(database),
        }
    }

    fn lock_database(&self) -> MutexGuard<'_, D> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<D: Read + Write + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.get_league().find(name).map(|player| player.wins)
    }

    fn record_win(&self, name: &str) {
        let mut league = self.get_league();

        match league.find_mut(name) {
            Some(player) => player.wins += 1,
            None => league.0.push(Player::new(name, 1)),
        }

        if let Err(err) = write_league(&mut *self.lock_database(), &league) {
            eprintln!("could not save the league: {err}");
        }
    }

    fn get_league(&self) -> League {
        // We have no plan for broken data yet, so for now it reads as an empty league.
        read_league(&mut *self.lock_database()).unwrap_or_default()
    }
}

/// Reads the whole league, starting from the beginning of the database.
fn read_league<D: Read + Seek>(database: &mut D) -> io::Result<League> {
    database.rewind()?;
    Ok(serde_json::from_reader(database)?)
}

/// Writes the whole league, starting from the beginning of the database.
fn write_league<D: Write + Seek>(database: &mut D, league: &League) -> io::Result<()> {
    database.rewind()?;
    serde_json::to_writer(database, league)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn league_from_a_reader() {
        // given
        let database = database_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        let got = store.get_league();

        // then
        let want = League(vec![Player::new("Cleo", 10), Player::new("Chris", 33)]);
        assert_eq!(got, want);

        // read again
        assert_eq!(store.get_league(), want);
    }

    #[test]
    fn get_player_score() {
        // given
        let database = database_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        let got = store.get_player_score("Chris");

        // then
        assert_eq!(got, Some(33));
    }

    #[test]
    fn store_wins_for_existing_players() {
        // given
        let database = database_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        store.record_win("Chris");

        // then
        assert_eq!(store.get_player_score("Chris"), Some(34));
    }

    #[test]
    fn store_wins_for_new_players() {
        // given
        let database = database_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
        let store = FileSystemPlayerStore::new(database);

        // when
        store.record_win("Pepper");

        // then
        assert_eq!(store.get_player_score("Pepper"), Some(1));
    }

    /// An in-memory database we can read and write, filled with `json`.
    fn database_with(json: &str) -> Cursor<Vec<u8>> {
        Cursor::new(json.as_bytes().to_vec())
    }
}
