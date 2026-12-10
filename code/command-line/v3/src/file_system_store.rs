//! A player store that keeps the league as JSON in a file.

use std::cmp::Reverse;
use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Seek, Write};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::tape::Tape;
use crate::{League, Player, PlayerStore};

/// Stores players in a JSON file.
///
/// The league is read once, when the store is created, and kept in memory.
pub struct FileSystemPlayerStore {
    state: Mutex<State>,
}

/// Everything the store changes, guarded by one lock.
struct State {
    database: Tape,
    league: League,
}

impl FileSystemPlayerStore {
    /// Opens the database file at `path`, creating it if it doesn't exist
    /// yet, and loads the league from it.
    pub fn from_path(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let database = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!("problem opening {}: {err}", path.display()),
                )
            })?;

        FileSystemPlayerStore::new(database)
    }

    /// Loads the league from `database`. An empty file counts as an empty league.
    pub fn new(mut database: File) -> io::Result<Self> {
        initialise_if_empty(&mut database)?;

        let league = read_league(&mut database).map_err(|err| {
            io::Error::new(err.kind(), format!("problem loading the league: {err}"))
        })?;

        Ok(FileSystemPlayerStore {
            state: Mutex::new(State {
                database: Tape::new(database),
                league,
            }),
        })
    }

    fn lock_state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn save(&mut self) -> io::Result<()> {
        let json = serde_json::to_vec(&self.league)?;
        self.database.rewrite(&json)
    }
}

impl PlayerStore for FileSystemPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.lock_state()
            .league
            .find(name)
            .map(|player| player.wins)
    }

    fn record_win(&self, name: &str) {
        let mut state = self.lock_state();

        match state.league.find_mut(name) {
            Some(player) => player.wins += 1,
            None => state.league.0.push(Player::new(name, 1)),
        }

        if let Err(err) = state.save() {
            eprintln!("could not save the league: {err}");
        }
    }

    fn get_league(&self) -> League {
        let mut league = self.lock_state().league.clone();
        league.0.sort_by_key(|player| Reverse(player.wins));
        league
    }
}

/// Writes an empty league into a brand-new, empty file.
fn initialise_if_empty(file: &mut File) -> io::Result<()> {
    if file.metadata()?.len() == 0 {
        file.write_all(b"[]")?;
    }
    Ok(())
}

/// Reads the whole league, starting from the beginning of the file.
fn read_league(file: &mut File) -> io::Result<League> {
    file.rewind()?;
    Ok(serde_json::from_reader(BufReader::new(file))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn league_sorted_by_wins() {
        // given
        let store = store_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);

        // when
        let got = store.get_league();

        // then
        let want = League(vec![Player::new("Chris", 33), Player::new("Cleo", 10)]);
        assert_eq!(got, want);

        // read again
        assert_eq!(store.get_league(), want);
    }

    #[test]
    fn get_player_score() {
        // given
        let store = store_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);

        // when
        let got = store.get_player_score("Chris");

        // then
        assert_eq!(got, Some(33));
    }

    #[test]
    fn store_wins_for_existing_players() {
        // given
        let store = store_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);

        // when
        store.record_win("Chris");

        // then
        assert_eq!(store.get_player_score("Chris"), Some(34));
    }

    #[test]
    fn store_wins_for_new_players() {
        // given
        let store = store_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);

        // when
        store.record_win("Pepper");

        // then
        assert_eq!(store.get_player_score("Pepper"), Some(1));
    }

    #[test]
    fn refuses_a_database_that_is_not_a_league() {
        let database = database_with("this is not a league");

        let result = FileSystemPlayerStore::new(database);

        assert!(result.is_err(), "expected an error for a broken database");
    }

    #[test]
    fn creates_the_database_file_when_it_is_missing() {
        // given
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("game.db.json");

        // when
        let store = FileSystemPlayerStore::from_path(&path).unwrap();

        // then
        assert_eq!(store.get_league(), League::default());
        assert!(path.exists(), "expected {path:?} to be created");
    }

    #[test]
    fn works_with_an_empty_file() {
        let store = store_with("");

        assert_eq!(store.get_league(), League::default());
    }

    /// A store backed by a temporary file filled with `json`.
    #[track_caller]
    fn store_with(json: &str) -> FileSystemPlayerStore {
        FileSystemPlayerStore::new(database_with(json)).expect("could not create the store")
    }

    /// A temporary file filled with `json`. It's deleted when the file is closed.
    fn database_with(json: &str) -> File {
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(json.as_bytes()).unwrap();
        file
    }
}
