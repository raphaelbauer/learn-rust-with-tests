# Command line & package structure

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/command-line)**

The product owner has a new idea. Not everyone at the poker table wants to open a browser to record a
result, so she'd like a second program: a **command line app**. For now it only has to do one thing.
When someone types `Ruth wins`, it records a win for Ruth.

Both programs must use the same league. A win typed into the terminal should show up on `/league`.

So this chapter is about two things: organising one code base so it can build two programs, and
reading what a user types.

## The code so far

We continue from [io v9](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/io/v9). The heart of it is the `PlayerStore` trait:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
```

`FileSystemPlayerStore` implements it on top of `game.db.json`. The web server only ever talks to the
trait, and that's what will make it easy to reuse the store in the new program.

## Some restructuring first

Before we write any new code, we'll make room for the second program. That means understanding how
Cargo and Rust organise code, which comes down to three words that are easy to mix up.

- A **package** is a folder with a `Cargo.toml`. It's what `cargo new` creates, what you build and
  test, and what you'd publish. Each step of this book is a package, like `io-v9`.
- A **crate** is what the compiler builds in one go: either a **library** or a **binary** (a program
  with a `main` function). A package contains at most one library crate and as many binary crates as
  it likes.
- A **module** is a namespace *inside* a crate. Modules keep related code together and decide what is
  visible to the outside.

Cargo finds the crates in a package by convention:

| File | What it is |
|---|---|
| `src/lib.rs` | the root of the library crate |
| `src/main.rs` | the root of a binary crate named after the package |
| `src/bin/<name>.rs` | the root of another binary crate called `<name>` |

Our io package already had both a library (`src/lib.rs`) and a binary (`src/main.rs`). The binary
used the library like any outsider would, with `use io_v9::{FileSystemPlayerStore, player_server}`.
So the most important split is already in place: the domain code lives in the library, and the program
is a thin layer that wires things together. Now we need a second thin layer.

> **Coming from Go:** in Go, a package is a folder, and programs live in `cmd/<name>/main.go` by
> convention. In Rust, a module is usually a file, and it only exists if its parent declares it with
> `mod`. Programs go in `src/bin/`.

### Modules

`src/lib.rs` has grown. It holds the trait, the router and all its handlers, and a long test module.
Let's move the HTTP code into a module of its own, `src/server.rs`, so `lib.rs` becomes a short
overview of the crate:

```rust
//! Keeps a league table of poker players.
//!
//! The crate is a library shared by two programs: a web server
//! (`src/bin/webserver.rs`) and a command line app (`src/bin/cli.rs`).

mod file_system_store;
mod league;
mod server;
mod tape;

pub use file_system_store::FileSystemPlayerStore;
pub use league::{League, Player};
pub use server::player_server;

/// Stores score information about players.
///
/// The server shares one store between many requests running on different
/// threads, so every store must be `Send + Sync`.
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
```

- `mod server;` declares the module and tells the compiler its code is in `src/server.rs`.
- Every module here is **private**. Code outside our crate can't write `command_line_v1::server::…`.
- `pub use server::player_server;` re-exports one item, so users write
  `command_line_v1::player_server`. We choose exactly what the outside world sees, and we're free to
  rearrange the modules later without breaking anybody.

`src/server.rs` gets the router, the handlers and their tests, unchanged. It only needs to import what
it used to find in `lib.rs`:

```rust
use crate::{League, PlayerStore};
```

`crate::` means "starting from the root of this crate", so this is the `League` that `lib.rs`
re-exports.

### Two programs

Move `src/main.rs` to `src/bin/webserver.rs`, and create the walking skeleton of the new program in
`src/bin/cli.rs`:

```rust
fn main() {
    println!("Let's play poker");
}
```

In a normal project, that's all it takes: Cargo would find two programs called `webserver` and `cli`.
This book is one big Cargo workspace, though, and every program in it must have a unique name. So we
declare ours in `Cargo.toml`. A `[[bin]]` entry for a file in `src/bin/` replaces the one Cargo would
have created for it automatically:

```toml
[[bin]]
name = "command-line-v1-webserver"
path = "src/bin/webserver.rs"

[[bin]]
name = "command-line-v1-cli"
path = "src/bin/cli.rs"
```

The package now looks like this:

```text
command-line/v1
├── Cargo.toml
├── src
│   ├── bin
│   │   ├── cli.rs
│   │   └── webserver.rs
│   ├── file_system_store.rs
│   ├── league.rs
│   ├── lib.rs
│   ├── server.rs
│   └── tape.rs
└── tests
    └── server_integration.rs
```

### Final checks

- `cargo test` should still pass. Nothing changed but the location of the code.
- `cargo run --bin command-line-v1-webserver` starts the server, and `/league` should still answer.

`game.db.json` is a relative path, so each program opens it in the folder you start the program
**from**. For the two programs to share a league, start them from the same folder.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/command-line/v1).

## Write the test first

We'll start with the simplest job: the user types `{name} wins`, and that player gets a win. We
need something that reads the input and records the result in a `PlayerStore`. Let's call it `Cli`,
and its method `play_poker`.

Before we think about input, let's check that the `Cli` talks to the store at all. In a new module,
`src/cli.rs`:

```rust
//! The command line side of the league.

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use crate::testing::StubPlayerStore;

    #[test]
    fn records_a_win() {
        // given
        let store = Arc::new(StubPlayerStore::default());
        let cli = Cli {
            store: store.clone(),
        };

        // when
        cli.play_poker();

        // then
        assert_eq!(
            store.win_calls().len(),
            1,
            "expected a win call but didn't get any"
        );
    }
}
```

We want to reuse the `StubPlayerStore` spy that the server tests already have, so we pretend it lives
in a shared module called `testing`. Don't forget `mod cli;` in `lib.rs`.

## Try to run the test

```text
error[E0432]: unresolved import `crate::testing`
 --> src/cli.rs:8:16
  |
8 |     use crate::testing::StubPlayerStore;
  |                ^^^^^^^ could not find `testing` in the crate root

error[E0422]: cannot find struct, variant or union type `Cli` in this scope
  --> src/cli.rs:14:19
   |
14 |         let cli = Cli {
   |                   ^^^ not found in this scope
```

## Make it compile, then watch it fail

Two things are missing. The first is the shared stub. It's defined inside the server's `tests` module,
and private items are only visible inside the module that defines them (and its children). `cli::tests`
is no child of `server::tests`, so it can't see the stub.

Let's move the stub into its own module, `src/testing.rs`:

```rust
//! Test doubles shared by the tests of several modules.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use crate::{League, PlayerStore};

/// A `PlayerStore` for tests: it answers with canned scores and a canned
/// league, and remembers every win it is asked to record.
#[derive(Default)]
pub struct StubPlayerStore {
    pub scores: HashMap<String, u32>,
    pub win_calls: Mutex<Vec<String>>,
    pub league: League,
}

impl StubPlayerStore {
    /// The names passed to `record_win`, in the order they arrived.
    pub fn win_calls(&self) -> Vec<String> {
        self.win_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl PlayerStore for StubPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        self.win_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(name.to_string());
    }

    fn get_league(&self) -> League {
        self.league.clone()
    }
}
```

The fields are `pub` now, so the server tests in another module can still fill them in with
`StubPlayerStore { scores: …, ..Default::default() }`. The server tests import the stub with
`use crate::testing::StubPlayerStore;`.

In `lib.rs`, we declare the module only for tests:

```rust
#[cfg(test)]
mod testing;
```

`#[cfg(test)]` is **conditional compilation**: the module is compiled when the crate is built to run
its tests, and left out of the real library. Remember that detail, because it will matter soon.

The second missing piece is `Cli` itself. Like the server, it gets its store as an
`Arc<dyn PlayerStore>`:

```rust
use std::sync::Arc;

use crate::PlayerStore;

/// Helps players through a game of poker from the terminal.
pub struct Cli {
    store: Arc<dyn PlayerStore>,
}

impl Cli {
    pub fn play_poker(&self) {}
}
```

```text
thread 'cli::tests::records_a_win' (28660454) panicked at src/cli.rs:35:9:
assertion `left == right` failed: expected a win call but didn't get any
  left: 0
 right: 1
```

## Write enough code to make it pass

```rust
pub fn play_poker(&self) {
    self.store.record_win("Cleo");
}
```

The test passes, but the compiler has a complaint:

```text
warning: struct `Cli` is never constructed
 --> src/cli.rs:8:12
  |
8 | pub struct Cli {
  |            ^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: method `play_poker` is never used
  --> src/cli.rs:14:12
   |
12 | impl Cli {
   | -------- method in this implementation
13 |     /// Plays a game: for now, that just records a win.
14 |     pub fn play_poker(&self) {
   |            ^^^^^^^^^^
```

`Cli` is marked `pub`, but it sits in a private module, and nothing outside the module uses it. As far
as the compiler can tell, nobody ever could. Re-export it in `lib.rs`, so it's part of the crate's
public API:

```rust
pub use cli::Cli;
```

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/command-line/v2).

## Write the test first

Now for the user's input. In the real program it comes from the terminal's standard input. In tests,
we want to hand in some text of our own.

Reading line by line is the job of the
[`std::io::BufRead`](https://doc.rust-lang.org/std/io/trait.BufRead.html) trait. It extends `Read`
with a buffer, and that buffer lets it offer handy methods like `read_line`. Two types we care about
implement it:

- the locked standard input you get from `std::io::stdin().lock()`, for the real program, and
- `std::io::Cursor`, which we met in the previous chapter, for the tests.

So the `Cli` gets an input of a type that implements `BufRead`. Replace the test with this one:

```rust
use std::io::Cursor;

#[test]
fn records_chris_win_from_user_input() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let cli = Cli {
        store: store.clone(),
        input,
    };

    // when
    cli.play_poker();

    // then
    assert_eq!(store.win_calls(), vec!["Chris"]);
}
```

Comparing the whole list of win calls checks two things at once: that exactly one win was recorded,
and for whom.

## Try to run the test

```text
error[E0560]: struct `cli::Cli` has no field named `input`
  --> src/cli.rs:33:13
   |
33 |             input,
   |             ^^^^^ `cli::Cli` does not have this field
   |
   = note: all struct fields are already assigned
```

## Make it compile, then watch it fail

`Cli` becomes **generic** over its input, just like `FileSystemPlayerStore` was generic over its
database for a while:

```rust
use std::io::BufRead;

/// Helps players through a game of poker from the terminal.
pub struct Cli<R> {
    store: Arc<dyn PlayerStore>,
    input: R,
}

impl<R: BufRead> Cli<R> {
    pub fn play_poker(&self) {
        self.store.record_win("Cleo");
    }
}
```

Why generic and not `Box<dyn BufRead>`? Either would work. A type parameter is the simpler choice
when, as here, each `Cli` value only ever uses one kind of input.

```text
thread 'cli::tests::records_chris_win_from_user_input' (28647610) panicked at src/cli.rs:42:9:
assertion `left == right` failed
  left: ["Cleo"]
 right: ["Chris"]
```

## Write enough code to make it pass

The easiest way to green is still a hard-coded name:

```rust
self.store.record_win("Chris");
```

We'll add a test that forces us to read the input in a moment, but first, a refactor.

## Refactor

The server's `records_wins_on_post` test checks recorded wins in exactly the same way. Let's give that
check a name and put it in `src/testing.rs`, next to the stub:

```rust
/// Checks that the store was asked to record exactly one win, for `winner`.
#[track_caller]
pub fn assert_player_win(store: &StubPlayerStore, winner: &str) {
    assert_eq!(
        store.win_calls(),
        vec![winner],
        "did not record the right winner"
    );
}
```

Both tests now end with a line that reads like the requirement:

```rust
// then
assert_player_win(&store, "Chris");
```

## Write the test first

A second test with a different name will force us to stop cheating:

```rust
#[test]
fn records_cleo_win_from_user_input() {
    // given
    let input = Cursor::new("Cleo wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let cli = Cli {
        store: store.clone(),
        input,
    };

    // when
    cli.play_poker();

    // then
    assert_player_win(&store, "Cleo");
}
```

## Try to run the test

```text
thread 'cli::tests::records_cleo_win_from_user_input' (28648631) panicked at src/cli.rs:59:9:
assertion `left == right` failed: did not record the right winner
  left: ["Chris"]
 right: ["Cleo"]
```

Thanks to `#[track_caller]`, the panic points at the test, not into the helper.

## Write enough code to make it pass

Read one line, cut it down to the name, and record the win:

```rust
use std::io::{self, BufRead};

impl<R: BufRead> Cli<R> {
    /// Plays a game: reads who won from the input and records the win.
    pub fn play_poker(&mut self) -> io::Result<()> {
        let mut line = String::new();
        self.input.read_line(&mut line)?;
        self.store.record_win(extract_winner(&line));
        Ok(())
    }
}

/// Turns "Cleo wins" into "Cleo".
fn extract_winner(line: &str) -> &str {
    line.trim_end().trim_end_matches(" wins")
}
```

- [`read_line`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.read_line) appends
  everything up to and **including** the newline to `line`. `trim_end()` removes the newline (and any
  `\r` a Windows terminal adds) before we remove `" wins"`.
- Reading moves the input forward, so it changes the input. That's why `play_poker` now takes
  `&mut self`.
- Reading can fail, so `play_poker` returns `io::Result<()>` and passes errors on with `?`.

`extract_winner` returns a `&str` that borrows from `line`. Trimming just points at a smaller part of
the same text, so nothing gets copied.

The compiler has two remarks about the tests. The first:

```text
error[E0596]: cannot borrow `cli` as mutable, as it is not declared as mutable
  --> src/cli.rs:47:9
   |
47 |         cli.play_poker();
   |         ^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
41 |         let mut cli = Cli {
   |             +++
```

Once that's fixed with `let mut cli`, the second shows up:

```text
warning: unused `Result` that must be used
  --> src/cli.rs:47:9
   |
47 |         cli.play_poker();
   |         ^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
```

Rust doesn't let you ignore an error by accident. In a test, an error means the test should fail, so
`cli.play_poker().unwrap();` is exactly right. Now both tests pass.

## Wiring it up

We have working code, so let's get it in front of a user as soon as possible. `src/bin/cli.rs`:

```rust
use std::fs::OpenOptions;
use std::io;
use std::sync::Arc;

use command_line_v3::{Cli, FileSystemPlayerStore};

const DB_FILE_NAME: &str = "game.db.json";

fn main() -> io::Result<()> {
    let database = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(DB_FILE_NAME)?;
    let store = Arc::new(FileSystemPlayerStore::new(database)?);

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    let mut cli = Cli {
        store,
        input: io::stdin().lock(),
    };
    cli.play_poker()
}
```

(In a format string, `{{` and `}}` print literal braces.)

```text
error[E0451]: fields `store` and `input` of struct `Cli` are private
  --> src/bin/cli.rs:22:9
   |
21 |     let mut cli = Cli {
   |                   --- in this type
22 |         store,
   |         ^^^^^ private field
23 |         input: io::stdin().lock(),
   |         ^^^^^ private field
```

Struct fields are private unless marked `pub`, and that's what we want: the store and the input are
the `Cli`'s business. But we never gave anyone *else* a way to build a `Cli`. Our tests could, because
they live inside the `cli` module and see its private parts. The program in `src/bin/cli.rs` is a
separate crate and sees only the public API.

Could we have noticed this sooner?

## Testing from the outside

Rust has a place for tests that see a crate exactly the way its users do: the `tests/` folder. We
already use it for the server integration test. Every file in `tests/` is compiled as a **separate
crate** that depends on our library, so it can only use what the library makes public.

Those tests don't have to be slow end-to-end tests. Our CLI tests are fast and use a stub, and they
can live in `tests/` just as well. That way they would have caught the missing constructor before
`main` did. Tests are the first users of our code, so let them use it like everybody else.

Move the two tests into `tests/cli.rs`:

```rust
//! Tests the command line app from the outside, through the crate's public API.

use std::io::Cursor;
use std::sync::Arc;

use command_line_v3::Cli;
use command_line_v3::testing::{StubPlayerStore, assert_player_win};

#[test]
fn records_chris_win_from_user_input() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let mut cli = Cli {
        store: store.clone(),
        input,
    };

    // when
    cli.play_poker().unwrap();

    // then
    assert_player_win(&store, "Chris");
}

// records_cleo_win_from_user_input looks the same, with Cleo
```

```text
error[E0432]: unresolved import `command_line_v3::testing`
  --> tests/cli.rs:7:22
   |
 7 | use command_line_v3::testing::{StubPlayerStore, assert_player_win};
   |                      ^^^^^^^ could not find `testing` in `command_line_v3`
   |
note: found an item that was configured out
  --> src/lib.rs:12:5
   |
11 | #[cfg(test)]
   |       ---- the item is gated here
12 | mod testing;
   |     ^^^^^^^
```

Here's the detail we noted earlier. `#[cfg(test)]` is only true while the crate is compiled for its
**own** unit tests. The files in `tests/` link against the ordinary library, and in the ordinary
library the `testing` module doesn't exist. The compiler is even kind enough to point at the attribute
that removed it.

### Should test helpers be public?

That's a judgement call. One view says a library's public API is for production code only, and test
doubles don't belong in it. The other view is that a stub for your own trait is useful to everybody
who uses that trait. Without it, every user of our crate who wants to test against a `PlayerStore`
writes the same spy again. Many libraries ship their test helpers for exactly that reason.

We'll go with sharing. In `lib.rs`, the module loses its `cfg` and becomes public:

```rust
pub mod testing;
```

…and its doc comment explains why it's there:

```rust
//! Test doubles for code that works with a `PlayerStore`.
//!
//! They are public so that our own tests in `tests/`, and anyone else who
//! uses this crate, can use them instead of writing their own.
```

> If you'd rather not ship test code to every user, there are two common alternatives. You can put
> the module behind a [Cargo feature](https://doc.rust-lang.org/cargo/reference/features.html) that
> only tests enable, or you can move the helpers into a small separate crate, such as
> `poker-testing`, that is only ever a dev-dependency. Both cost a bit of extra setup. For a module
> this small, `pub mod` is fine.

Now the test crate meets the same wall as `main`:

```text
error[E0451]: fields `store` and `input` of struct `Cli` are private
  --> tests/cli.rs:15:9
   |
14 |     let mut cli = Cli {
   |                   --- in this type
15 |         store: store.clone(),
   |         ^^^^^ private field
16 |         input,
   |         ^^^^^ private field
```

Good, that's the error `main` showed us, now caught by a test. The fix is a constructor:

```rust
impl<R: BufRead> Cli<R> {
    /// Creates a `Cli` that reads what the user types from `input` and
    /// records wins in `store`.
    pub fn new(store: Arc<dyn PlayerStore>, input: R) -> Self {
        Cli { store, input }
    }

    // play_poker as before
}
```

The tests use it:

```rust
let mut cli = Cli::new(store.clone(), input);
```

And so does `main`:

```rust
Cli::new(store, io::stdin().lock()).play_poker()
```

`play_poker` returns an `io::Result<()>`, just like `main`, so its result can be the last expression
of `main`. If reading fails, the program prints the error and exits with a failure code.

Everything is green. Try it: run `cargo run --bin command-line-v3-cli` and type `Bob wins`.

## Refactor

Both programs now start the same way: open `game.db.json` with the right options, then build the store
from the file. That repetition hints that our library is missing something. Opening the database is
the store's job, so let's give the store a second constructor that takes a path.

## Write the test first

In the tests of `src/file_system_store.rs`:

```rust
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
```

[`tempfile::tempdir()`](https://docs.rs/tempfile/latest/tempfile/fn.tempdir.html) creates an empty
temporary folder, and deletes it along with everything in it when `folder` goes out of scope.

## Try to run the test

```text
error[E0599]: no associated function or constant named `from_path` found for struct `file_system_store::FileSystemPlayerStore` in the current scope
   --> src/file_system_store.rs:167:44
    |
 14 | pub struct FileSystemPlayerStore {
    | -------------------------------- associated function or constant `from_path` not found for this struct
...
167 |         let store = FileSystemPlayerStore::from_path(&path).unwrap();
    |                                            ^^^^^^^^^ associated function or constant not found in `file_system_store::FileSystemPlayerStore`
```

## Write enough code to make it pass

The opening code moves out of `main` and into the store:

```rust
use std::fs::{File, OpenOptions};
use std::path::Path;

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

    // new as before
}
```

- `impl AsRef<Path>` accepts anything that can be viewed as a path: a `&str`, a `String`, a `&Path`
  or a `PathBuf`. `File::open` and `OpenOptions::open` take their path the same way.
- A bare "No such file or directory" leaves the reader guessing which file was meant, so the error
  message now names the path.

Both programs shrink to the part that is really theirs. `src/bin/cli.rs`:

```rust
use std::io;
use std::sync::Arc;

use command_line_v3::{Cli, FileSystemPlayerStore};

const DB_FILE_NAME: &str = "game.db.json";

fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    Cli::new(store, io::stdin().lock()).play_poker()
}
```

`src/bin/webserver.rs`:

```rust
use std::io;
use std::sync::Arc;

use command_line_v3::{FileSystemPlayerStore, player_server};
use tokio::net::TcpListener;

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
```

The two `main` functions look alike even though one serves HTTP and the other talks to a terminal.
They create the same store and hand it to a different front end. That's a good sign for the design.

> **Coming from Go:** the Go version returns a "close" function along with the store, so that `main`
> can close the file. In Rust there's nothing to remember: the store owns the `File`, and the file is
> closed when the store is dropped.

Let's see both programs share the league. From the same folder:

```sh
echo "Ruth wins" | cargo run -q --bin command-line-v3-cli
echo "Ruth wins" | cargo run -q --bin command-line-v3-cli
cargo run -q --bin command-line-v3-webserver &
curl http://localhost:5000/league
```

```text
Let's play poker
Type {Name} wins to record a win
Let's play poker
Type {Name} wins to record a win
[{"name":"Ruth","wins":2}]
```

`echo … |` feeds the text to the program's standard input, as if you had typed it.

One word of warning: each program reads the league **once**, when it starts (that was our caching
step in the last chapter). If the server is running while you record a win in the terminal, the server
won't see it, and its next write will overwrite it. For now, run one program at a time. Sharing data
between running processes is a job for a real database.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/command-line/v3).

## Wrapping up

### Package structure

- A **package** is a `Cargo.toml` and its sources. It holds at most one **library crate** and any
  number of **binary crates**. **Modules** organise the code inside a crate.
- Put the domain code in the library and keep each program in `src/bin/` thin: create the
  dependencies, wire them together, run.
- Modules are private by default. `pub use` re-exports exactly the items that make up your public
  API, so the internal layout can change freely.
- `[[bin]]` entries give programs explicit names. You only need them when the names Cargo picks by
  itself don't suit you.

### Testing from the outside

- Unit tests inside a module can see its private parts. Tests in `tests/` are separate crates and
  see only the public API, just like real users. Writing tests there shows you early whether your
  code can be used at all.
- `#[cfg(test)]` code only exists while the crate runs its own unit tests. Helpers that `tests/` needs
  must be compiled into the library, for example as a public `testing` module.
- Publishing a stub for your own trait saves everyone who uses your crate from writing it again.

### Reading user input

- `BufRead` reads text line by line. Standard input (`io::stdin().lock()`) and `Cursor` both implement
  it, so the same `Cli` runs against the terminal and against a test.
- `read_line` keeps the newline. Trim it before you use the text.
- Rust won't let you drop a `Result` without a warning, so errors from reading can't get lost.

### Small, honest abstractions pay off

Adding a second program took almost no new domain code. The `PlayerStore` trait and the stub we
already had made the new front end easy to build and easy to test.
