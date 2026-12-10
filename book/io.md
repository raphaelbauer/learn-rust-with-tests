# IO and sorting

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io)**

[In the previous chapter](json.md) the server learned to return the league as JSON. The product owner
has two complaints:

- Every time the server restarts, all the scores are gone. That's because they only ever lived in
  memory.
- She expected `/league` to list the players with the most wins first. Right now the order is
  whatever the `HashMap` feels like.

In this chapter we'll keep the league in a file and sort it.

## The code so far

We continue from [json v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v5). The parts that matter most:

```rust
/// A player and the number of games they have won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub wins: u32,
}

pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> Vec<Player>;
}
```

`player_server` routes `/league` and `/players/{name}` to handlers that use the store,
`InMemoryPlayerStore` keeps scores in a `RwLock<HashMap>`, and `main.rs` serves everything on port
5000.

## Storing the data

There are plenty of databases we could pick. We'll go with something very simple: the league,
stored as JSON in a file. It's easy to look at, easy to back up, and we already know how to turn a
league into JSON and back.

It won't scale to millions of players, but it's a fine start. And because the server only knows the
`PlayerStore` trait, we can swap in a real database later without touching the handlers.

We'll keep `InMemoryPlayerStore` around while we build the new store, so the integration test stays
green. Once the new store can do everything, we'll switch the integration test over and delete the
old one.

## Write the test first

A store that reads from a file shouldn't need a *file* in its unit tests. It needs something it can
**read** from, and Rust has a trait for that:
[`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html). Files implement it, network
connections implement it, and so does [`std::io::Cursor`](https://doc.rust-lang.org/std/io/struct.Cursor.html),
which wraps some bytes in memory and keeps track of a position in them. That makes `Cursor` perfect
for tests.

We'll write the store in a new file, `src/file_system_store.rs`, and start with `get_league`:

```rust
//! A player store that keeps the league as JSON in a file.

use crate::Player;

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
    }
}
```

- `r#"…"#` is a **raw string**: backslashes and quotes inside it are taken literally, which is handy
  for JSON.
- We write the JSON the same way serde_json writes it: no spaces. Keep that in mind, because we'll
  come back to it.

For the new file to be compiled at all, `lib.rs` has to declare it:

```rust
mod file_system_store;
```

`mod file_system_store;` tells Rust that the module's code lives in `src/file_system_store.rs`. In
that file, `crate::Player` refers to the `Player` defined in `lib.rs`, the root of our crate. We'll
look at modules properly in the command-line chapter.

## Try to run the test

```text
error[E0433]: cannot find type `FileSystemPlayerStore` in this scope
  --> src/file_system_store.rs:14:21
   |
14 |         let store = FileSystemPlayerStore::new(database);
   |                     ^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `FileSystemPlayerStore`
```

## Make it compile, then watch it fail

`FileSystemPlayerStore` will be a `PlayerStore`, so let's say so straight away. The compiler insists
on all three methods. The two we haven't tested yet get bodies that do nothing:

```rust
use std::sync::Mutex;

use crate::{Player, PlayerStore};

/// Stores players in a database.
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

impl<D: Send> PlayerStore for FileSystemPlayerStore<D> {
    fn get_player_score(&self, _name: &str) -> Option<u32> {
        None
    }

    fn record_win(&self, _name: &str) {}

    fn get_league(&self) -> Vec<Player> {
        Vec::new()
    }
}
```

- The store is **generic** over its database `D`. The tests will use a `Cursor`, and `main` will use
  a `File`.
- Why a `Mutex`? Reading moves the reader's position forward, so reading *changes* the reader. Our
  trait methods only get `&self`, and the server calls them from many threads, so we need the same
  interior mutability we used for the in-memory store.
- `PlayerStore` requires `Send + Sync`. A `Mutex<D>` is both as long as `D` is `Send`, hence the
  `D: Send` bound.

```text
thread 'file_system_store::tests::league_from_a_reader' (28476406) panicked at src/file_system_store.rs:48:9:
assertion `left == right` failed
  left: []
 right: [Player { name: "Cleo", wins: 10 }, Player { name: "Chris", wins: 33 }]
```

## Write enough code to make it pass

The previous chapter mentioned `serde_json::from_reader`. Here it is:

```rust
use std::io::Read;
use std::sync::{Mutex, PoisonError};

impl<D: Read + Send> PlayerStore for FileSystemPlayerStore<D> {
    // ...

    fn get_league(&self) -> Vec<Player> {
        let mut database = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        serde_json::from_reader(&mut *database).unwrap_or_default()
    }
}
```

`from_reader` wants a reader it can use, and `&mut *database` gives it a mutable borrow of the value
inside the lock. If the JSON can't be parsed, we fall back to an empty league with
`unwrap_or_default()`. We don't have a plan for broken data yet, and we'll come back to that.

The test passes.

## Refactor

There's a flaw lurking here. Add this to the end of the test:

```rust
// read again
assert_eq!(store.get_league(), want);
```

```text
thread 'file_system_store::tests::league_from_a_reader' (28476703) panicked at src/file_system_store.rs:53:9:
assertion `left == right` failed
  left: []
 right: [Player { name: "Cleo", wins: 10 }, Player { name: "Chris", wins: 33 }]
```

The first read moved the cursor to the end of the data. The second read starts there, finds nothing,
fails to parse, and we get an empty league.

We need to go back to the start before every read. That's what
[`std::io::Seek`](https://doc.rust-lang.org/std/io/trait.Seek.html) is for, and `Cursor` (like a file)
implements it. Its `rewind()` method jumps back to the beginning. Require `Seek` too, and move the
reading into a small function so we can use `?`:

```rust
use std::io::{self, Read, Seek};

impl<D: Read + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
    // ...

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
```

`rewind` can fail with an `io::Error`, and `from_reader` with a `serde_json::Error`. The function
returns `io::Result`, and the second `?` still works because serde_json provides a conversion from its
error type into `io::Error`. `?` calls that conversion for us.

Finally, make the store visible to users of the crate. In `lib.rs`:

```rust
mod file_system_store;

pub use file_system_store::FileSystemPlayerStore;
```

The module stays private, but `pub use` re-exports the type, so users write
`io_v1::FileSystemPlayerStore`.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v1).

## Write the test first

Next up, a player's score:

```rust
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
```

## Try to run the test

The method already exists, so it compiles and fails:

```text
thread 'file_system_store::tests::get_player_score' (28481376) panicked at src/file_system_store.rs:73:9:
assertion `left == right` failed
  left: None
 right: Some(33)
```

## Write enough code to make it pass

Look the player up in the league:

```rust
fn get_player_score(&self, name: &str) -> Option<u32> {
    self.get_league()
        .into_iter()
        .find(|player| player.name == name)
        .map(|player| player.wins)
}
```

`find` returns the first player whose name matches, as an `Option<Player>`. `map` turns that into
their wins. If nobody matches we get `None`, which is exactly what the trait promises.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v2).

## Write the test first

Now for recording wins, starting with a player who's already in the league:

```rust
#[test]
fn store_wins_for_existing_players() {
    // given
    let database = Cursor::new(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
    let store = FileSystemPlayerStore::new(database);

    // when
    store.record_win("Chris");

    // then
    assert_eq!(store.get_player_score("Chris"), Some(34));
}
```

We can't change one "row" of a JSON file in place. Every win means writing the **whole** league
again.

## Try to run the test

```text
thread 'file_system_store::tests::store_wins_for_existing_players' (28483584) panicked at src/file_system_store.rs:89:9:
assertion `left == right` failed
  left: Some(33)
 right: Some(34)
```

## Make it compile, then watch it fail

To write, the database must implement [`Write`](https://doc.rust-lang.org/std/io/trait.Write.html)
as well. Add it to the bounds:

```rust
impl<D: Read + Write + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
```

Now the tests don't compile any more:

```text
error[E0599]: the method `get_league` exists for struct `file_system_store::FileSystemPlayerStore<std::io::Cursor<&str>>`, but its trait bounds were not satisfied
  --> src/file_system_store.rs:56:25
   |
 9 | pub struct FileSystemPlayerStore<D> {
   | ----------------------------------- method `get_league` not found for this struct because it doesn't satisfy `_: PlayerStore`
...
56 |         let got = store.get_league();
   |                         ^^^^^^^^^^ method cannot be called due to unsatisfied trait bounds
   |
note: trait bound `std::io::Cursor<&str>: std::io::Write` was not satisfied
  --> src/file_system_store.rs:21:16
   |
21 | impl<D: Read + Write + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
   |                ^^^^^                -----------     ------------------------
   |                |
   |                unsatisfied trait bound introduced here
```

The message is long, but the important line is the `note`: a `Cursor<&str>` can't be written to. Of
course not, a `&str` is a borrowed, read-only piece of text. A `Cursor<Vec<u8>>` owns its bytes and
*can* be written to, so let's give the tests a helper that makes one:

```rust
/// An in-memory database we can read and write, filled with `json`.
fn database_with(json: &str) -> Cursor<Vec<u8>> {
    Cursor::new(json.as_bytes().to_vec())
}
```

Replace `Cursor::new(…)` with `database_with(…)` in all the tests, and they compile again.

> **Coming from Go:** the Go version hits the same wall (`strings.Reader` has no `Write`) and switches
> to temporary files, because the standard library has no in-memory read-write-seeker. Rust's
> `Cursor<Vec<u8>>` is one, so our unit tests can stay in memory for now.

## Write enough code to make it pass

```rust
fn record_win(&self, name: &str) {
    let mut league = self.get_league();

    for player in league.iter_mut() {
        if player.name == name {
            player.wins += 1;
        }
    }

    let mut database = self.database.lock().unwrap_or_else(PoisonError::into_inner);
    if let Err(err) = write_league(&mut *database, &league) {
        eprintln!("could not save the league: {err}");
    }
}
```

```rust
/// Writes the whole league, starting from the beginning of the database.
fn write_league<D: Write + Seek>(database: &mut D, league: &[Player]) -> io::Result<()> {
    database.rewind()?;
    serde_json::to_writer(database, league)?;
    Ok(())
}
```

- `iter_mut()` hands out a **mutable reference** to each player, so `player.wins += 1` changes the
  player inside the list.
- `serde_json::to_writer` is the twin of `from_reader`: it writes JSON into anything that implements
  `Write`.
- Writing can fail, but `record_win` in our trait returns nothing, so there's no way to tell the
  caller. For now we report the problem on standard error with `eprintln!` instead of silently
  dropping it.

> **Coming from Go:** in Go, `for _, player := range league` hands you *copies*, and changing a copy
> does nothing, which is a classic surprise. In Rust you say what you want: `for player in league`
> takes the players by value, `for player in &league` borrows them read-only, and
> `for player in league.iter_mut()` (or `&mut league`) borrows them so you can change them.

The tests pass.

## Refactor

`get_player_score` and `record_win` both search the league for a player by name. A list of players
is an idea of its own in our domain, so let's give it a type and put the search there. In a new file,
`src/league.rs`, along with `Player`, which moves out of `lib.rs`:

```rust
//! Players and the league they play in.

use serde::{Deserialize, Serialize};

/// A player and the number of games they have won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub wins: u32,
}

impl Player {
    pub fn new(name: &str, wins: u32) -> Self {
        Player {
            name: name.to_string(),
            wins,
        }
    }
}

/// All the players we know about, with their wins.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct League(pub Vec<Player>);

impl League {
    /// Finds a player by name.
    pub fn find(&self, name: &str) -> Option<&Player> {
        self.0.iter().find(|player| player.name == name)
    }

    /// Finds a player by name, so that their wins can be changed.
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Player> {
        self.0.iter_mut().find(|player| player.name == name)
    }
}
```

`League` is a **newtype**: a tuple struct with one field, the `Vec<Player>`, which you reach with
`.0`. It costs nothing at runtime, but now we can give it methods. serde treats a newtype like the
value inside, so a `League` is still a plain JSON array.

You might be tempted to implement `Deref<Target = Vec<Player>>` so that a `League` behaves like a
`Vec`. Remember the [embedding discussion](json.md#embedding): that leaks every `Vec` method into our
type. Write the methods you need instead.

Change the trait to return a `League` and let the compiler walk you through the rest: the handler
returns `Json<League>`, the stub and the in-memory store build a `League`, and the tests compare
`League`s. In `lib.rs`:

```rust
mod file_system_store;
mod league;

pub use file_system_store::FileSystemPlayerStore;
pub use league::{League, Player};

pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
```

The store gets simpler:

```rust
fn get_player_score(&self, name: &str) -> Option<u32> {
    self.get_league().find(name).map(|player| player.wins)
}

fn record_win(&self, name: &str) {
    let mut league = self.get_league();

    if let Some(player) = league.find_mut(name) {
        player.wins += 1;
    }

    if let Err(err) = write_league(&mut *self.lock_database(), &league) {
        eprintln!("could not save the league: {err}");
    }
}
```

`lock_database` is a tiny helper that hides the `lock().unwrap_or_else(PoisonError::into_inner)`
noise. It returns a [`MutexGuard`](https://doc.rust-lang.org/std/sync/struct.MutexGuard.html), the
value that keeps the lock held until it's dropped.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v3).

## Write the test first

What about a player who has never won before?

```rust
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
```

## Try to run the test

```text
thread 'file_system_store::tests::store_wins_for_new_players' (28495861) panicked at src/file_system_store.rs:120:9:
assertion `left == right` failed
  left: None
 right: Some(1)
```

## Write enough code to make it pass

When `find_mut` comes back empty-handed, add the player:

```rust
match league.find_mut(name) {
    Some(player) => player.wins += 1,
    None => league.0.push(Player::new(name, 1)),
}
```

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v4).

## Swapping in the new store

The new store can do everything a `PlayerStore` must, so let's put it into the integration test. The
integration test should use a **real file**, so it checks what the program will really do. The
[tempfile](https://docs.rs/tempfile) crate creates temporary files for us, so add it to
`[dev-dependencies]`:

```toml
[dev-dependencies]
http-body-util = { workspace = true }
tempfile = { workspace = true }
tower = { workspace = true }
```

```rust
async fn server_with_three_wins_for(player: &str) -> Router {
    let database = tempfile::tempfile().unwrap();
    let app = player_server(Arc::new(FileSystemPlayerStore::new(database)));
    for _ in 0..3 {
        app.clone().oneshot(post_win(player)).await.unwrap();
    }
    app
}
```

`tempfile::tempfile()` gives us an ordinary `std::fs::File` in the system's temp folder. The file has
no name we need to care about and is deleted automatically once it's closed, so there's no cleanup
code to write and nothing left behind if a test panics.

The test passes, so `InMemoryPlayerStore` has done its job. Delete it. `main.rs` no longer compiles,
which is our cue to use the new store there too:

```rust
use std::fs::OpenOptions;
use std::sync::Arc;

use io_v5::{FileSystemPlayerStore, player_server};
use tokio::net::TcpListener;

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let database = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(DB_FILE_NAME)?;
    let store = Arc::new(FileSystemPlayerStore::new(database));

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
```

[`OpenOptions`](https://doc.rust-lang.org/std/fs/struct.OpenOptions.html) describes how to open a
file: for reading and writing, and created if it doesn't exist yet. Why the `.truncate(false)`?
Without it, clippy objects:

```text
warning: file opened with `create`, but `truncate` behavior not defined
  --> src/main.rs:14:10
   |
14 |         .create(true)
   |          ^^^^^^^^^^^^- help: add: `.truncate(true)`
   |
   = help: if you intend to overwrite an existing file entirely, call `.truncate(true)`
   = help: if you instead know that you may want to keep some parts of the old file, call `.truncate(false)`
```

Read the help carefully, because its first suggestion would be a disaster here: `truncate(true)`
empties the file on every start, which is exactly the bug we're trying to fix. We want to keep what's
there, so we say `false` out loud.

Run the server, record a few wins, stop it and start it again. The wins are still there.

> **A note on blocking:** the store does ordinary, *blocking* file IO, and it's called from async
> handlers. Writing a few bytes takes microseconds, so that's fine here. For slow or heavy IO you'd
> move the work off tokio's worker threads with
> [`tokio::task::spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v5).

## More refactoring and performance

Every `get_league` and `get_player_score` reads and parses the whole file, and every `record_win`
does it too before writing. That's wasteful. The store is the only thing that writes the file, so it
always knows what's in it. It only needs to **read** the file once, when it starts, and to **write**
it whenever the league changes.

Let `new` do the reading and keep the league in memory next to the database:

```rust
/// Stores players in a database: anything we can read, write and seek in.
///
/// The league is read once, when the store is created, and kept in memory.
pub struct FileSystemPlayerStore<D> {
    state: Mutex<State<D>>,
}

/// Everything the store changes, guarded by one lock.
struct State<D> {
    database: D,
    league: League,
}

impl<D: Read + Seek> FileSystemPlayerStore<D> {
    pub fn new(mut database: D) -> Self {
        // We have no plan for broken data yet, so for now it reads as an empty league.
        let league = read_league(&mut database).unwrap_or_default();

        FileSystemPlayerStore {
            state: Mutex::new(State { database, league }),
        }
    }
}

impl<D: Write + Seek> State<D> {
    fn save(&mut self) -> io::Result<()> {
        write_league(&mut self.database, &self.league)
    }
}
```

The trait methods now work on the copy in memory:

```rust
impl<D: Read + Write + Seek + Send> PlayerStore for FileSystemPlayerStore<D> {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.lock_state().league.find(name).map(|player| player.wins)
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
        self.lock_state().league.clone()
    }
}
```

Putting the database and the league behind **one** lock fixes something else too. Before, `record_win`
read the league under one lock and wrote it under another. Two requests at the same moment could both
read 33 wins and both write 34, losing a win. Now the whole read-change-write happens while we hold the
lock.

The tests already call `new`, so they don't change, and they all pass.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v6).

## Another problem

There's still something naive about how we write. `record_win` jumps back to the start of the file
and writes the new league over the old one. What if the new JSON is **shorter** than the old?

Then the end of the old data is still there after the new data. Suppose the file holds
`[{"name":"Cleo","wins":10}]` and someone renames Cleo to "Cy". We'd write `[{"name":"Cy","wins":10}]`
over it, two bytes shorter, and the file would end in `0}]` twice. Today our league only ever grows,
so this can't happen yet. But it would be irresponsible to leave the trap in place for whoever adds
"delete a player" next.

It's also why our test data has no spaces. serde_json writes JSON without spaces, so if a test started
from spaced-out JSON, the first write would be shorter than the original and leave junk behind.

> **Coming from Go:** in Go, the leftover bytes go unnoticed, because its JSON decoder stops after the
> first complete value. `serde_json::from_reader` is stricter: it fails with "trailing characters" if
> anything but whitespace follows the value. So in Rust, this bug would break the store on the very
> next start.

To test the fix on its own, we'll first separate *how we write* from *what we write*. We'll call the
"always write from the start" part a `Tape`, after the way you record over a cassette. In a new file,
`src/tape.rs`:

```rust
//! A database that is always written from the start, like recording over a tape.

use std::io::{self, Seek, Write};

/// Wraps a database so that every write starts from the beginning.
pub struct Tape<D> {
    database: D,
}

impl<D: Write + Seek> Tape<D> {
    pub fn new(database: D) -> Self {
        Tape { database }
    }

    /// Writes `contents` from the very start of the database.
    pub fn rewrite(&mut self, contents: &[u8]) -> io::Result<()> {
        self.database.rewind()?;
        self.database.write_all(contents)
    }
}
```

Declare it with `mod tape;` in `lib.rs`, but don't re-export it. It's a detail of our crate, not
something users need.

The store keeps a `Tape<D>` instead of the bare database, and `save` turns the league into bytes and
hands them over:

```rust
struct State<D> {
    database: Tape<D>,
    league: League,
}

impl<D: Write + Seek> State<D> {
    fn save(&mut self) -> io::Result<()> {
        let json = serde_json::to_vec(&self.league)?;
        self.database.rewrite(&json)
    }
}
```

> **Why doesn't `Tape` implement `Write`?** It's tempting to make every `write` call jump back to the
> start, and then pass the tape to `serde_json::to_writer`. But `to_writer` doesn't write the JSON in
> one go: it calls `write` many times with small pieces, so each piece would overwrite the one before.
> `serde_json::to_vec` builds the whole JSON in memory first, and `rewrite` stores it in one piece.

## Write the test first

The test creates a file with some content, rewrites it with something shorter and reads back what's
in it. For this one we want a real file with a name, so we can look at it from outside the tape. The
tempfile crate's [`NamedTempFile`](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html)
gives us that:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    #[test]
    fn rewrite_replaces_everything_in_the_file() {
        // given
        let file = NamedTempFile::new().unwrap();
        fs::write(file.path(), "12345").unwrap();
        let mut tape = Tape::new(file.reopen().unwrap());

        // when
        tape.rewrite(b"abc").unwrap();

        // then
        assert_eq!(fs::read_to_string(file.path()).unwrap(), "abc");
    }
}
```

`reopen()` opens a second, independent handle to the same file and gives it to the tape. The test
reads the result by path with `fs::read_to_string`. The file is deleted when `file` goes out of scope
at the end of the test.

## Try to run the test

```text
thread 'tape::tests::rewrite_replaces_everything_in_the_file' (28517574) panicked at src/tape.rs:39:9:
assertion `left == right` failed
  left: "abc45"
 right: "abc"
```

Just as we feared: the new data is there, followed by the remains of the old.

## Write enough code to make it pass

A file can be cut to a given length with
[`File::set_len`](https://doc.rust-lang.org/std/fs/struct.File.html#method.set_len). That's something
only files can do. It's not part of `Write` or `Seek`, so the tape has to hold a `File`:

```rust
//! A file that is always written from the start, like recording over a tape.

use std::fs::File;
use std::io::{self, Seek, Write};

/// Wraps a file so that every write replaces everything that was in it.
pub struct Tape {
    file: File,
}

impl Tape {
    pub fn new(file: File) -> Self {
        Tape { file }
    }

    /// Replaces the whole contents of the file with `contents`.
    pub fn rewrite(&mut self, contents: &[u8]) -> io::Result<()> {
        self.file.set_len(0)?;
        self.file.rewind()?;
        self.file.write_all(contents)
    }
}
```

Now the store must be built from a `File` too. It doesn't need to be generic any more, so
`FileSystemPlayerStore<D>` becomes plain `FileSystemPlayerStore` with `new(mut database: File)`, and
`State` holds a `Tape`. The compiler lets us know the store tests are now out of date:

```text
error[E0308]: mismatched types
  --> src/file_system_store.rs:89:48
   |
89 |         let store = FileSystemPlayerStore::new(database);
   |                     -------------------------- ^^^^^^^^ expected `File`, found `Cursor<Vec<u8>>`
   |                     |
   |                     arguments to this function are incorrect
```

Our `database_with` helper is the only thing that has to change. It now makes a temporary file:

```rust
/// A temporary file filled with `json`. It's deleted when the file is closed.
fn database_with(json: &str) -> File {
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(json.as_bytes()).unwrap();
    file
}
```

One more detail: serde_json reads in very small pieces, which is fine for a `Cursor` but slow for a
file, where every read is a call into the operating system. Wrapping the file in a
[`BufReader`](https://doc.rust-lang.org/std/io/struct.BufReader.html) reads it in big chunks
instead:

```rust
/// Reads the whole league, starting from the beginning of the file.
fn read_league(file: &mut File) -> io::Result<League> {
    file.rewind()?;
    Ok(serde_json::from_reader(BufReader::new(file))?)
}
```

All green, including the tape test.

The code so far is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v7).

## Hang on, is that allowed?

### Testing something private

`Tape` lives in a private module, so it's not part of our crate's public API, and we wrote a test for
it anyway. Usually you should test through the public API, because tests of internals tie you to the
current implementation and get in the way of refactoring.

But tests are there to give us **confidence**, and we weren't confident. Through the store, the
"shorter write" problem would have been awkward to set up, because the league never shrinks. A small,
direct test of the tape captures the requirement for whoever comes next. If the tape ever goes away,
deleting one test is no great loss.

### No trait for the file

We started with `Read`, then needed `Seek`, then `Write`, and finally `set_len`, which belongs to
`File` alone. We could invent a trait for "read, write, seek and truncate" and implement it for both
`File` and `Cursor`. But what would it buy us? We're not mocking the file, and a *file system* store
will only ever be given a file. Temporary files are fast and clean up after themselves, so real files
in the tests cost us almost nothing.

Don't be afraid to change types back and forth like this. Each time, the compiler showed us exactly
which lines to fix.

## Error handling

Before sorting, let's pay off some debt. Our store still turns broken data into an empty league with
`unwrap_or_default()`. That was a sensible shortcut while we had other tests failing, but now it's a
real problem: start the server on a corrupted `game.db.json` and the next win would quietly replace
the whole file with a league of one player.

## Write the test first

A file that isn't a league should be refused:

```rust
#[test]
fn refuses_a_database_that_is_not_a_league() {
    let database = database_with("this is not a league");

    let result = FileSystemPlayerStore::new(database);

    assert!(result.is_err(), "expected an error for a broken database");
}
```

## Try to run the test

```text
error[E0599]: no method named `is_err` found for struct `file_system_store::FileSystemPlayerStore` in the current scope
   --> src/file_system_store.rs:147:24
    |
 13 | pub struct FileSystemPlayerStore {
    | -------------------------------- method `is_err` not found for this struct
...
147 |         assert!(result.is_err(), "expected an error for a broken database");
    |                        ^^^^^^ method not found in `file_system_store::FileSystemPlayerStore`
```

## Make it compile, then watch it fail

The constructor has to be able to fail, so it returns a `Result`:

```rust
pub fn new(mut database: File) -> io::Result<Self> {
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
```

A bare "expected value at line 1 column 1" doesn't tell whoever reads it much, so we add some context
saying what we were doing. `io::Error::new(kind, message)` makes a new error of the same kind with our
message.

Now everything that calls `new` is out of date:

```text
error[E0599]: no method named `get_league` found for enum `Result<T, E>` in the current scope
  --> src/file_system_store.rs:93:25
   |
93 |         let got = store.get_league();
   |                         ^^^^^^^^^^ method not found in `Result<file_system_store::FileSystemPlayerStore, std::io::Error>`
```

In the tests, a helper that builds a store from some JSON keeps the noise down. It uses `expect`, so a
failure shows the error:

```rust
/// A store backed by a temporary file filled with `json`.
#[track_caller]
fn store_with(json: &str) -> FileSystemPlayerStore {
    FileSystemPlayerStore::new(database_with(json)).expect("could not create the store")
}
```

```rust
#[test]
fn get_player_score() {
    // given
    let store = store_with(r#"[{"name":"Cleo","wins":10},{"name":"Chris","wins":33}]"#);
    // ...
}
```

In `main.rs`, `?` passes the error on, and since `main` returns `io::Result<()>`, Rust prints it and
exits with an error code:

```rust
let store = Arc::new(FileSystemPlayerStore::new(database)?);
```

The integration test gets an `.unwrap()`. Our new test passes now, but the integration test fails:

```text
thread 'recording_wins_and_retrieving_the_score' (28523134) panicked at tests/server_integration.rs:41:75:
called `Result::unwrap()` on an `Err` value: Custom { kind: UnexpectedEof, error: "problem loading the league: EOF while parsing a value at line 1 column 0" }
```

Its temporary file is empty, and an empty file isn't valid JSON. We never noticed before, because we
ignored every error. Let's make the integration test start from an empty league, `[]`:

```rust
let mut database = tempfile::tempfile().unwrap();
database.write_all(b"[]").unwrap();
```

That's green again. But think about the first time someone runs the real program: `OpenOptions`
creates `game.db.json` empty, and the server would refuse to start. An empty file has to work.

## Write the test first

```rust
#[test]
fn works_with_an_empty_file() {
    let store = store_with("");

    assert_eq!(store.get_league(), League::default());
}
```

## Try to run the test

```text
thread 'file_system_store::tests::works_with_an_empty_file' (28526299) panicked at src/file_system_store.rs:149:21:
could not create the store: Custom { kind: UnexpectedEof, error: "problem loading the league: EOF while parsing a value at line 1 column 0" }
```

## Write enough code to make it pass

If the file is empty, write an empty league into it before reading. The constructor is getting busy,
so this goes into its own function:

```rust
/// Loads the league from `database`. An empty file counts as an empty league.
pub fn new(mut database: File) -> io::Result<Self> {
    initialise_if_empty(&mut database)?;

    let league = read_league(&mut database).map_err(|err| {
        io::Error::new(err.kind(), format!("problem loading the league: {err}"))
    })?;
    // ...
}

/// Writes an empty league into a brand-new, empty file.
fn initialise_if_empty(file: &mut File) -> io::Result<()> {
    if file.metadata()?.len() == 0 {
        file.write_all(b"[]")?;
    }
    Ok(())
}
```

`metadata()` asks the operating system about the file, including its length. `read_league` rewinds
before reading, so we don't have to.

That leaves one place where an error goes nowhere: `record_win` can only print a failed write. If
losing a win were expensive, we'd change the trait so `record_win` returns a `Result`, and the
handler would answer `500 Internal Server Error`. For our league, a message on standard error is
enough for now.

The code so far is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v8).

## Sorting

The product owner wants `/league` sorted by wins, highest first. Where should that happen? With a real
database you'd ask for sorted results (`ORDER BY` in SQL), because the database can do it quickly. So
the job belongs to the store, not to the handler.

## Write the test first

Change the first store test so the data comes in the wrong order and must come out sorted:

```rust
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
```

## Try to run the test

```text
thread 'file_system_store::tests::league_sorted_by_wins' (28532151) panicked at src/file_system_store.rs:106:9:
assertion `left == right` failed
  left: League([Player { name: "Cleo", wins: 10 }, Player { name: "Chris", wins: 33 }])
 right: League([Player { name: "Chris", wins: 33 }, Player { name: "Cleo", wins: 10 }])
```

## Write enough code to make it pass

```rust
fn get_league(&self) -> League {
    let mut league = self.lock_state().league.clone();
    league.0.sort_by(|a, b| b.wins.cmp(&a.wins));
    league
}
```

[`sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by) takes a closure that
compares two elements and returns an
[`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html): `Less`, `Equal` or `Greater`.
`a.wins.cmp(&b.wins)` would sort from fewest to most wins. Swapping `a` and `b` turns the order
around. We sort a copy, so the cached league is left alone.

## Refactor

Clippy has a suggestion:

```text
warning: consider using `sort_by_key`
  --> src/file_system_store.rs:75:9
   |
75 |         league.0.sort_by(|a, b| b.wins.cmp(&a.wins));
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: try
   |
75 -         league.0.sort_by(|a, b| b.wins.cmp(&a.wins));
75 +         league.0.sort_by_key(|a| std::cmp::Reverse(a.wins));
   |
```

[`sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key) says *what* to
sort by. [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) wraps a value and flips
its ordering, so "by wins, reversed" reads exactly like the requirement:

```rust
use std::cmp::Reverse;

fn get_league(&self) -> League {
    let mut league = self.lock_state().league.clone();
    league.0.sort_by_key(|player| Reverse(player.wins));
    league
}
```

Both sorts are *stable*: players with the same number of wins keep their order.

Run the server, record some wins, restart it, and ask for the league:

```sh
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Chris
curl -X POST http://localhost:5000/players/Chris
# stop the server and start it again
curl http://localhost:5000/league
cat game.db.json
```

```text
[{"name":"Chris","wins":2},{"name":"Pepper","wins":1}]
[{"name":"Pepper","wins":1},{"name":"Chris","wins":2}]
```

The league survived the restart and comes back sorted, while the file keeps the order in which
players first showed up.

The code so far is in [v9](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v9).

## Wrapping up

### Rust

- `Read`, `Write` and `Seek` describe what you can do with a stream of bytes. Files implement all
  three, and `std::io::Cursor` implements them for bytes in memory, which makes it a great test
  double. A `Cursor<&str>` can only be read, while a `Cursor<Vec<u8>>` can be written too.
- `serde_json::from_reader` and `to_writer` work with any reader or writer. `to_vec` builds the whole
  JSON in memory, which matters when every write must contain the complete document.
- `File::set_len` truncates a file, `rewind` goes back to its start, and `OpenOptions` says how to open
  it. Say `truncate(false)` explicitly when you want to keep what's there.
- The tempfile crate gives tests real files that are deleted automatically: `tempfile()` when you only
  need the `File`, `NamedTempFile` when you also need a path.
- A newtype like `League(Vec<Player>)` lets you attach domain methods to a collection without
  exposing all of `Vec`.
- `sort_by` and `sort_by_key` sort slices in place, and `Reverse` flips an ordering.
- Constructors that can fail return a `Result`. `?` converts errors on the way out, and good error
  messages say what was being attempted.

### TDD

- When the code can't be tested easily through its public API, a small direct test of an internal
  part is fine, as long as you know why you're doing it.
- Ignoring errors can be a reasonable short-term step while other tests are red. Write down the debt
  and pay it back once you're green.
- Let the compiler guide big type changes, such as going from a generic database to `File`. Every
  error it reports is a place you'd otherwise have to find yourself.

### Where our software is at

- An HTTP API that records wins for players and reports their scores.
- A league table, sorted by wins, returned as JSON.
- Data that survives restarts, stored as JSON in a file.
