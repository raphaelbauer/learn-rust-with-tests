# PostgreSQL with sqlx

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql)**

At the end of the WebSockets chapter one wish was left over. Our poker league lives in a JSON file,
`game.db.json`. That's fine for a group of friends sharing one laptop, but most real services keep
their data in a database. A database survives a crash in the middle of a write, lets many programs
use the same data at once, and comes with tools to back it up and look inside. In this last chapter
of the application we move the league into [PostgreSQL](https://www.postgresql.org).

We'll talk to it with the [sqlx](https://docs.rs/sqlx) crate and stay close to the metal. There's
no ORM and no code generation: we write the SQL ourselves, send it with sqlx, and turn the rows that
come back into our own types. That's a bit more typing, but nothing is hidden. The Go book has no
chapter like this one, so it's written for Rust from scratch.

By the end, the web server and the command line app both keep the league in PostgreSQL, and you
will have seen:

- how to start a throwaway PostgreSQL from a test with `testcontainers`, and how to wait for it
  properly
- connection pools, the `fetch_*` functions of sqlx, and turning rows into structs
- why "read, then write" breaks as soon as two requests arrive together, and how a single SQL
  statement fixes it
- why gluing SQL together with `format!` is dangerous, and how sqlx tries to stop you
- what happens when a trait that the whole program uses becomes `async`, and why `dyn` has to make
  way for generics
- one contract that keeps two very different stores honest

You'll need [Docker](https://www.docker.com) running, as in the
[Scaling acceptance tests](scaling-acceptance-tests.md) chapter. Every step is a crate of its own,
`sql-v1` to `sql-v6`, so the library is imported as `sql_v1`, `sql_v2` and so on. In a real project
the crate would simply be called `poker`.

## Where we are

We continue from [websockets v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/websockets/v2).
Everything that touches the league goes through one trait:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> League;
}
```

`FileSystemPlayerStore` implements it on top of the JSON file, and `StubPlayerStore` in the
`testing` module fakes it for tests. The web server keeps an `Arc<dyn PlayerStore>`, and so does
`TexasHoldem`, the game that records the winner.

So the plan sounds simple: write a `PostgresPlayerStore`, test it against a real database, and swap
it in. There's a catch, though. sqlx is asynchronous all the way through, and our trait isn't. We'll
deal with that when we get there. First, let's make sure we can talk to a database at all.

## Hello, database

The smallest question we can ask PostgreSQL is a sum. Tests that need Docker go into the `tests/`
folder, where tests use the crate from the outside, like any other program would. That keeps the
slow tests apart from the fast unit tests in `src/`. The first one goes into
`tests/postgres_store.rs`.

### Write the test first

```rust
//! Tests that talk to a real PostgreSQL, running in Docker.

use sqlx::PgPool;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{GenericImage, ImageExt};

#[tokio::test]
#[ignore = "needs Docker"]
async fn postgres_adds_numbers() {
    // given
    let container = GenericImage::new("postgres", "18-alpine")
        .with_exposed_port(5432.tcp())
        .with_wait_for(WaitFor::message_on_stdout(
            "database system is ready to accept connections",
        ))
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .start()
        .await
        .unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = PgPool::connect(&url).await.unwrap();

    // when
    let sum: i32 = sqlx::query_scalar("SELECT 1 + 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    // then
    assert_eq!(sum, 2);
}
```

That's a lot of code for `1 + 1`, so let's go through it:

- **The container.** `GenericImage` runs any image from Docker Hub, here the official
  [postgres](https://hub.docker.com/_/postgres) image on the small Alpine Linux base. The image
  refuses to start without a password for its default user `postgres`, which we pass with
  `with_env_var`. Docker maps the container's port 5432, PostgreSQL's usual port, to a free port on
  your machine, and `get_host_port_ipv4` tells us which one. The wait message is copied from the
  server's log, the same trick we used for our own servers in earlier chapters.
- **The connection string.** `postgres://user:password@host:port/database` is the usual way to say
  where a database is. The image creates a database called `postgres` for us.
- **The pool.** A [`PgPool`](https://docs.rs/sqlx/latest/sqlx/type.PgPool.html) is a *pool* of
  connections. Opening a connection is slow: a network round trip, a login, and a new server
  process on the other side. So the pool keeps connections open and lends them out, one query at a
  time. `PgPool::connect` opens the first connection straight away, so a wrong address or password
  fails here and not at the first query.
- **The query.** [`sqlx::query_scalar`](https://docs.rs/sqlx/latest/sqlx/fn.query_scalar.html) is
  for queries that return a single value: it takes the first column of the first row.
  `fetch_one(&pool)` borrows a connection from the pool, sends the query and returns the row that
  comes back. Rust can't know what type PostgreSQL will send, so we say what we expect with
  `let sum: i32`.
- **Async.** Every sqlx call waits for the network, so it returns a future. The test is an
  `async fn`, run by `#[tokio::test]`, so it can `.await` them.

> **Coming from Go:** `PgPool` plays the role of `*sql.DB`. Both are pools rather than single
> connections, both are safe to share between tasks, and in both cases you create one when the
> program starts and hand it around.

### Try to run the test

```text
error[E0432]: unresolved import `sqlx`
 --> tests/postgres_store.rs:3:5
  |
3 | use sqlx::PgPool;
  |     ^^^^ use of unresolved module or unlinked crate `sqlx`
  |
  = help: if you wanted to use a crate named `sqlx`, use `cargo add sqlx` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `testcontainers` in this scope
 --> tests/postgres_store.rs:4:5
  |
4 | use testcontainers::core::{IntoContainerPort, WaitFor};
  |     ^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `testcontainers`
```

### Make it compile, then watch it fail

Only tests use the two crates so far, so they become dev-dependencies, next to the ones we already
have:

```toml
[dev-dependencies]
sqlx = { workspace = true }
testcontainers = { workspace = true }
```

The workspace enables sqlx's `runtime-tokio` and `postgres` features: sqlx supports several
runtimes and databases, and only the ones you ask for get compiled.

```text
running 1 test
test postgres_adds_numbers ... ignored, needs Docker

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

As in the acceptance test chapters, a test that needs Docker is marked `#[ignore = "needs Docker"]`,
so a plain `cargo test` works on any machine. In this chapter we'll want both kinds at once:

```sh
cargo test -- --include-ignored
```

`--include-ignored` runs the ignored tests *and* the normal ones, while `--ignored` runs only the
ignored ones. The first run downloads the PostgreSQL image, so give it a minute.

```text
thread 'postgres_adds_numbers' (30968582) panicked at tests/postgres_store.rs:23:44:
called `Result::unwrap()` on an `Err` value: Io(Os { code: 54, kind: ConnectionReset, message: "Connection reset by peer" })
```

The container started and the wait finished, but connecting failed. On my machine this happens every
time. On yours it might only happen now and then, which would be worse: a flaky test.

### The database is ready. Twice.

Start the image by hand and read its log:

```sh
docker run --rm -e POSTGRES_PASSWORD=postgres postgres:18-alpine
```

Here are the interesting lines:

```text
2026-12-11 12:04:42.952 UTC [46] LOG:  listening on Unix socket "/var/run/postgresql/.s.PGSQL.5432"
2026-12-11 12:04:42.955 UTC [46] LOG:  database system is ready to accept connections
 done
server started
...
waiting for server to shut down....2026-12-11 12:04:43.052 UTC [46] LOG:  received fast shutdown request
...
server stopped

PostgreSQL init process complete; ready for start up.

2026-12-11 12:04:43.177 UTC [1] LOG:  listening on IPv4 address "0.0.0.0", port 5432
...
2026-12-11 12:04:43.182 UTC [1] LOG:  database system is ready to accept connections
```

Our message shows up **twice**. On its first start, the image creates an empty database and runs a
*temporary* server to set it up: it creates the user and the database and runs any setup scripts
you put into the image. That server only listens on a Unix socket inside the container, not on the
network. Then the image stops it and starts the real server, which listens on port 5432.

Our test went ahead after the first message, the temporary server's, when nothing was listening on
the port yet. Docker's port forwarding accepted the connection and then dropped it, hence "Connection
reset by peer". sqlx retries a connection that's *refused*, because that's what a server does while
it starts, but a reset looks like a real error, so it gives up.

So we wait until the message has appeared twice. `WaitFor::message_on_stdout` can't count, but the
[`LogWaitStrategy`](https://docs.rs/testcontainers/latest/testcontainers/core/wait/struct.LogWaitStrategy.html)
behind it can:

```rust
use testcontainers::core::wait::LogWaitStrategy;
```

```rust
.with_wait_for(WaitFor::log(
    LogWaitStrategy::stdout_or_stderr("database system is ready to accept connections")
        .with_times(2),
))
```

`stdout_or_stderr` watches both output streams, because the two messages don't even go to the same
one: the temporary server's log ends up on stdout, the real server writes to stderr. Run the test a
few times:

```text
test postgres_adds_numbers ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
```

It passes every time, in about a second: start the container, set up the database, connect, query
and remove the container again. Whenever you test against something that takes a while to start,
find out exactly what "ready" means, and don't settle for a wait that works most of the time.

### See it fail on purpose

The test is green now, but it has never been red for a reason that has to do with our query. Let's
break it on purpose. PostgreSQL has several integer types, and `1 + 1` adds two `integer`s. What if
we ask for an `i64`?

```rust
let sum: i64 = sqlx::query_scalar("SELECT 1 + 1")
```

```text
thread 'postgres_adds_numbers' (30970726) panicked at tests/postgres_store.rs:31:10:
called `Result::unwrap()` on an `Err` value: ColumnDecode { index: "0", source: "mismatched types; Rust type `i64` (as SQL type `INT8`) is not compatible with SQL type `INT4`" }
```

The query itself ran fine. The failure came when sqlx tried to **decode** column 0 into the type we
asked for. With plain query strings, sqlx can't check types at compile time, because the compiler
can't see inside the database. It checks them when the row arrives, and it refuses to convert
silently. The common types map like this:

| PostgreSQL                     | Rust     |
|--------------------------------|----------|
| `INTEGER` (`INT4`)             | `i32`    |
| `BIGINT` (`INT8`)              | `i64`    |
| `TEXT`, `VARCHAR`              | `String` |
| `BOOLEAN`                      | `bool`   |

The [sqlx docs](https://docs.rs/sqlx/latest/sqlx/postgres/types/index.html) have the full list. Put
the `i32` back.

### Refactor

Every database test will need a fresh database, so the container setup moves into a helper that
all test files in `tests/` can share. Cargo treats every `.rs` file directly in `tests/` as a test
crate of its own, so shared code goes into a folder instead: `tests/common/mod.rs`.

```rust
//! A throwaway PostgreSQL database for tests, running in Docker.

use sqlx::PgPool;
use testcontainers::core::wait::LogWaitStrategy;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, GenericImage, ImageExt};

/// The official image logs this line once for a temporary server that sets up
/// the database, and once more when the real server is ready.
const READY: &str = "database system is ready to accept connections";

/// A PostgreSQL server in a Docker container, and a pool of connections to it.
///
/// The container lives as long as this value. When a test ends and drops it,
/// the container is removed.
pub struct TestDb {
    pub pool: PgPool,
    _container: ContainerAsync<GenericImage>,
}

impl TestDb {
    /// Starts a fresh, empty database and connects to it.
    pub async fn start() -> TestDb {
        let container = GenericImage::new("postgres", "18-alpine")
            .with_exposed_port(5432.tcp())
            .with_wait_for(WaitFor::log(
                LogWaitStrategy::stdout_or_stderr(READY).with_times(2),
            ))
            .with_env_var("POSTGRES_PASSWORD", "postgres")
            .start()
            .await
            .expect("could not start PostgreSQL");
        let port = container
            .get_host_port_ipv4(5432)
            .await
            .expect("PostgreSQL's port is not mapped");

        let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
        let pool = PgPool::connect(&url)
            .await
            .expect("could not connect to PostgreSQL");

        TestDb {
            pool,
            _container: container,
        }
    }
}
```

The important part is the `_container` field. The container is removed when its
[`ContainerAsync`](https://docs.rs/testcontainers/latest/testcontainers/struct.ContainerAsync.html)
is dropped, so `TestDb` holds on to it even though nobody reads it, and the underscore says that's
on purpose. (`let _ = container;` would be a mistake: a bare `_` isn't a variable, so it drops the
container on the spot.)

The test file declares the module and shrinks to what it's about:

```rust
//! Tests that talk to a real PostgreSQL, running in Docker.

mod common;

use common::TestDb;

#[tokio::test]
#[ignore = "needs Docker"]
async fn postgres_adds_numbers() {
    // given
    let db = TestDb::start().await;

    // when
    let sum: i32 = sqlx::query_scalar("SELECT 1 + 1")
        .fetch_one(&db.pool)
        .await
        .unwrap();

    // then
    assert_eq!(sum, 2);
}
```

A panicking test drops its `TestDb` too, so failed tests clean up after themselves. Only if you kill
the run, with Ctrl+C for example, can a container be left behind. testcontainers labels its
containers, so `docker ps --filter label=org.testcontainers.managed-by=testcontainers` finds them.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v1).

## Recording a win

Now for the store. It gets the same method names as the trait, because it will implement the trait
in the end. For now they're plain async methods of their own, so that we can work on the store
without touching the rest of the program.

### Write the test first

The sum has done its job, and its place in `tests/postgres_store.rs` goes to the first real test:

```rust
use common::TestDb;
use sql_v2::PostgresPlayerStore;

#[tokio::test]
#[ignore = "needs Docker"]
async fn records_a_win_and_reads_the_score() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone());

    // when
    store.record_win("Pepper").await.unwrap();

    // then
    assert_eq!(store.get_player_score("Pepper").await.unwrap(), Some(1));
}
```

Cloning the pool is cheap: a `PgPool` is a handle, and all its clones share the same connections,
much like an `Arc`.

### Try to run the test

```text
error[E0432]: unresolved import `sql_v2::PostgresPlayerStore`
 --> tests/postgres_store.rs:6:5
  |
6 | use sql_v2::PostgresPlayerStore;
  |     ^^^^^^^^-------------------
  |             |
  |             no `PostgresPlayerStore` in the root
```

### Make it compile, then watch it fail

The library itself needs sqlx now, so it moves from `[dev-dependencies]` to `[dependencies]`. The
store gets a module of its own, `src/postgres_store.rs`, declared in `lib.rs` with
`mod postgres_store;` and exported with `pub use postgres_store::PostgresPlayerStore;`. A first try:

```rust
//! A player store that keeps the league in PostgreSQL.

use sqlx::PgPool;

/// Stores players in a PostgreSQL database.
pub struct PostgresPlayerStore {
    pool: PgPool,
}

impl PostgresPlayerStore {
    pub fn new(pool: PgPool) -> Self {
        PostgresPlayerStore { pool }
    }

    pub async fn record_win(&self, name: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO players (name, wins) VALUES ($1, 1)")
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_player_score(&self, name: &str) -> Result<Option<u32>, sqlx::Error> {
        let wins: u32 = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
            .bind(name)
            .fetch_one(&self.pool)
            .await?;
        Ok(Some(wins))
    }
}
```

- **`&self`.** The pool does all the bookkeeping about connections and is safe to share, so one
  store can serve many requests at once.
- **Placeholders.** `$1` is PostgreSQL's way of marking "a value goes here", and `.bind(name)`
  supplies it. The SQL text never changes, whatever the name is. That will matter later.
- **`execute`** is for statements that don't return rows. Every sqlx call can fail, so for now both
  methods pass `sqlx::Error` on with `?`.

The compiler stops us at `u32`:

```text
error[E0277]: the trait bound `u32: sqlx::Decode<'_, Postgres>` is not satisfied
   --> src/postgres_store.rs:26:14
    |
 26 |             .fetch_one(&self.pool)
    |              ^^^^^^^^^ the trait `sqlx::Decode<'_, Postgres>` is not implemented for `u32`
    |
    = help: the following other types implement trait `sqlx::Decode<'r, DB>`:
              `f32` implements `sqlx::Decode<'_, Postgres>`
...
              `i32` implements `sqlx::Decode<'_, Postgres>`
              `i32` implements `sqlx::Decode<'_, sqlx::Any>`
            and 3 others
```

PostgreSQL has no unsigned integers at all, so there's nothing a `u32` could be decoded from. Our
`wins` column will be an `INTEGER`, which is an `i32` in Rust. But a number of wins can't be
negative, and our `League` rightly uses `u32`. So we read an `i32` and convert it with
`u32::try_from`, which fails for negative numbers.

What should happen when it fails? `as u32` would quietly turn -1 into 4294967295, a poker legend.
We'd rather report it. Neither `sqlx::Error` nor `io::Error` describes "the database holds a number
that makes no sense", and callers shouldn't have to dig through sqlx's errors anyway. So the store
gets an error type of its own, in `src/error.rs`, built like the errors in the
[Error types](error-types.md) chapter:

```rust
//! What can go wrong when we store and read players.

use std::error::Error;
use std::fmt;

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
        }
    }
}

impl Error for StoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            StoreError::Database(err) => Some(err),
            StoreError::InvalidWins { .. } => None,
        }
    }
}

/// Lets `?` turn an `sqlx::Error` into a `StoreError`.
impl From<sqlx::Error> for StoreError {
    fn from(err: sqlx::Error) -> Self {
        StoreError::Database(err)
    }
}
```

`Display` describes this error only, and `source` hands out the sqlx error underneath, so whoever
reports the error can walk down the chain. `lib.rs` exports it with `pub use error::StoreError;`.
Both methods now return `Result<…, StoreError>`, and thanks to the `From` implementation the `?`s
convert sqlx's errors on the way out. The score is read as an `i32` and converted:

```rust
pub async fn get_player_score(&self, name: &str) -> Result<Option<u32>, StoreError> {
    let wins: i32 = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
        .bind(name)
        .fetch_one(&self.pool)
        .await?;
    Ok(Some(wins_from_column(name, wins)?))
}
```

```rust
/// Turns the wins stored for `name` into a number of wins for the league.
///
/// The column is a signed `INTEGER`, because Postgres has no unsigned
/// numbers. A negative number of wins makes no sense, so it's an error.
fn wins_from_column(name: &str, wins: i32) -> Result<u32, StoreError> {
    u32::try_from(wins).map_err(|_| StoreError::InvalidWins {
        name: name.to_string(),
        wins,
    })
}
```

It compiles. Run it:

```text
thread 'records_a_win_and_reads_the_score' (30988485) panicked at tests/postgres_store.rs:16:38:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "42P01", message: "relation \"players\" does not exist", detail: None, hint: None, position: Some(Original(13)), where: None, schema: None, table: None, column: None, data_type: None, constraint: None, file: Some("parse_relation.c"), line: Some(1498), routine: Some("parserOpenTable") }))
```

A good red: our code compiled, the SQL reached PostgreSQL, and PostgreSQL answered. "Relation" is
database-speak for a table, and `position: 13` points at the 13th character of our SQL, where
`players` starts. Every PostgreSQL error carries a five-character code, here `42P01`, "undefined
table". The [list of codes](https://www.postgresql.org/docs/current/errcodes-appendix.html) is worth
a bookmark. The doubled `Database(Database(…))` is our variant, wrapping sqlx's variant, wrapping
the error PostgreSQL sent.

### Write enough code to make it pass

The database is empty. The table goes into a file of its own, `schema.sql`, next to `Cargo.toml`:

```sql
-- The table of our poker league. Safe to run more than once.

CREATE TABLE IF NOT EXISTS players (
    name TEXT    PRIMARY KEY,
    wins INTEGER NOT NULL CHECK (wins >= 0)
);
```

- `PRIMARY KEY` means every name appears at most once, and the database can find a name quickly.
- `NOT NULL` means a row always has a number of wins. Without it, Rust would need an
  `Option<i32>` to read the column.
- `CHECK (wins >= 0)` is the rule a `u32` would have given us for free: the database refuses
  negative wins.

Who creates the table? The store needs it, so the store makes sure it's there when it's created:

```rust
/// A store that keeps its players in the database behind `pool`. Creates
/// the table it needs, unless it's already there.
pub async fn new(pool: PgPool) -> Result<Self, StoreError> {
    sqlx::raw_sql(include_str!("../schema.sql"))
        .execute(&pool)
        .await?;
    Ok(PostgresPlayerStore { pool })
}
```

- [`include_str!`](https://doc.rust-lang.org/std/macro.include_str.html) pastes the file into the
  program at compile time, like the HTML page in the WebSockets chapter. There's no file to find at
  runtime.
- [`sqlx::raw_sql`](https://docs.rs/sqlx/latest/sqlx/fn.raw_sql.html) sends SQL as it is. It may
  contain several statements, but it can't take bind parameters. `sqlx::query` is the opposite: one
  statement, with parameters.
- Creating the store now talks to the database, so `new` is async and can fail. The test's `given`
  line becomes `PostgresPlayerStore::new(db.pool.clone()).await.unwrap()`.

`IF NOT EXISTS` makes the script safe to run every time the program starts. It also means the
script can never *change* a table that's already there. Real projects use **migrations** for that,
numbered SQL files that are applied one after the other, for example with
[`sqlx::migrate!`](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html). Our single table doesn't
need them yet.

```text
test records_a_win_and_reads_the_score ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s
```

### Write the test first

What's the score of someone who never won? The trait says `None`:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn an_unknown_player_has_no_score() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    let score = store.get_player_score("Apollo").await.unwrap();

    // then
    assert_eq!(score, None);
}
```

### Try to run the test

```text
thread 'an_unknown_player_has_no_score' (31004495) panicked at tests/postgres_store.rs:30:56:
called `Result::unwrap()` on an `Err` value: Database(RowNotFound)
```

`fetch_one` insists on a row, and when there's none it fails with `RowNotFound`.

### Write enough code to make it pass

[`fetch_optional`](https://docs.rs/sqlx/latest/sqlx/query/struct.Query.html#method.fetch_optional)
returns `None` instead:

```rust
/// The number of wins of `name`, or `None` if they have never won.
pub async fn get_player_score(&self, name: &str) -> Result<Option<u32>, StoreError> {
    let wins: Option<i32> = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

    match wins {
        Some(wins) => Ok(Some(wins_from_column(name, wins)?)),
        None => Ok(None),
    }
}
```

> **Coming from Go:** `database/sql` reports a missing row as the error `sql.ErrNoRows`. In sqlx you
> say up front how many rows you expect: `fetch_one` when there must be one, `fetch_optional` when
> there may be none, `fetch_all` for any number. "No row" then shows up as `None` or an empty `Vec`,
> and the type system makes you deal with it.

### Write the test first

Players win more than once:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn records_every_win() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    for _ in 0..3 {
        store.record_win("Floyd").await.unwrap();
    }

    // then
    assert_eq!(store.get_player_score("Floyd").await.unwrap(), Some(3));
}
```

### Try to run the test

```text
thread 'records_every_win' (31013342) panicked at tests/postgres_store.rs:45:41:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "23505", message: "duplicate key value violates unique constraint \"players_pkey\"", detail: Some("Key (name)=(Floyd) already exists."), hint: None, position: None, where: None, schema: Some("public"), table: Some("players"), column: None, data_type: None, constraint: Some("players_pkey"), file: Some("nbtinsert.c"), line: Some(666), routine: Some("_bt_check_unique") }))
```

The second `INSERT` breaks the primary key. Code `23505` means "unique violation", and PostgreSQL
named the rule for us: `players_pkey`.

### Write enough code to make it pass

The obvious fix: look first, then either add a win or insert the player.

```rust
/// Records a win for `name`. A player we haven't seen before starts with
/// one win.
pub async fn record_win(&self, name: &str) -> Result<(), StoreError> {
    if self.get_player_score(name).await?.is_some() {
        sqlx::query("UPDATE players SET wins = wins + 1 WHERE name = $1")
            .bind(name)
            .execute(&self.pool)
            .await?;
    } else {
        sqlx::query("INSERT INTO players (name, wins) VALUES ($1, 1)")
            .bind(name)
            .execute(&self.pool)
            .await?;
    }
    Ok(())
}
```

`wins = wins + 1` lets the database do the arithmetic on the value it has right now, rather than us
reading the number, adding one in Rust, and writing it back. All three tests pass.

### Refactor

The conversion from `i32` to `u32` has a failure case that we can't reach through the database: the
`CHECK` refuses negative wins. That's no reason to leave it untested. `wins_from_column` is a plain
function, so it gets plain unit tests in `src/postgres_store.rs`, which run in no time and without
Docker:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_a_number_of_wins_from_the_database_into_a_u32() {
        assert!(matches!(wins_from_column("Cleo", 3), Ok(3)));
    }

    #[test]
    fn refuses_a_negative_number_of_wins() {
        let result = wins_from_column("Cleo", -1);

        assert!(
            matches!(&result, Err(StoreError::InvalidWins { name, wins: -1 }) if name == "Cleo"),
            "got {result:?}"
        );
    }
}
```

`sqlx::Error` doesn't implement `PartialEq`, and so neither can `StoreError`. The
[`matches!`](https://doc.rust-lang.org/std/macro.matches.html) macro checks a value against a
pattern instead, and the `if` after the pattern adds a condition, here on the name.

Test at the lowest level that can see the behaviour. The SQL needs a real database. The arithmetic
around it doesn't.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v2).

## Many wins at once

Our web server handles many requests at the same time, and so does the database. One player's wins
can easily arrive together: two browsers, or a browser and the command line app. Does the store
still count correctly?

### Write the test first

```rust
use futures_util::future::join_all;
```

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn counts_every_win_when_many_arrive_at_once() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    // when
    let results = join_all((0..20).map(|_| store.record_win("Chris"))).await;

    // then
    for result in results {
        result.unwrap();
    }
    assert_eq!(store.get_player_score("Chris").await.unwrap(), Some(20));
}
```

[`join_all`](https://docs.rs/futures-util/latest/futures_util/future/fn.join_all.html), from the
futures-util crate we already use for the WebSocket tests, takes a list of futures, runs them all at
the same time and waits until every one has finished. Each `record_win` borrows its own connection
from the pool for every query. By default a pool holds up to ten connections, so up to ten queries
are on their way to the database at any moment.

### Try to run the test

```text
thread 'counts_every_win_when_many_arrive_at_once' (31031473) panicked at tests/postgres_store.rs:65:16:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "23505", message: "duplicate key value violates unique constraint \"players_pkey\"", detail: Some("Key (name)=(Chris) already exists."), hint: None, position: None, where: None, schema: Some("public"), table: Some("players"), column: None, data_type: None, constraint: Some("players_pkey"), file: Some("nbtinsert.c"), line: Some(666), routine: Some("_bt_check_unique") }))
```

It failed in five runs out of five. Here's what happens when two wins for Chris arrive together:

```text
win A: SELECT wins FROM players WHERE name = 'Chris'   -> no row
win B: SELECT wins FROM players WHERE name = 'Chris'   -> no row
win A: INSERT INTO players ... ('Chris', 1)            -> ok
win B: INSERT INTO players ... ('Chris', 1)            -> duplicate key!
```

Each request makes its decision on information that's out of date by the time it acts. This is
called a **race condition**, and "read, then write" is its classic shape. Notice that our tests from
the previous section never saw it. They send one request at a time, and one request at a time the
code is correct.

### What about a transaction?

A **transaction** groups statements so that they take effect together or not at all. It sounds like
exactly what we need, so let's try. [`pool.begin()`](https://docs.rs/sqlx/latest/sqlx/struct.Pool.html#method.begin)
takes a connection from the pool and starts a transaction on it. All statements of a transaction
have to run on that one connection, so the queries get the transaction instead of the pool:

```rust
let mut tx = self.pool.begin().await?;

let wins: Option<i32> = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
    .bind(name)
    .fetch_optional(&mut tx)
    .await?;
```

```text
error[E0277]: the trait bound `&mut Transaction<'_, Postgres>: Executor<'_>` is not satisfied
   --> src/postgres_store.rs:29:29
    |
 29 |             .fetch_optional(&mut tx)
    |              -------------- ^^^^^^^ the trait `Executor<'_>` is not implemented for `&mut Transaction<'_, Postgres>`
    |              |
    |              required by a bound introduced by this call
    |
help: the following other types implement trait `Executor<'c>`
...
444 |   impl<'c> Executor<'c> for &'c mut PgConnection {
...
 12 | / impl<'p, DB: Database> Executor<'p> for &'_ Pool<DB>
```

The `fetch_*` and `execute` methods accept an
[`Executor`](https://docs.rs/sqlx/latest/sqlx/trait.Executor.html), something that can run a query.
The list shows a `&Pool`, which we've used all along, and a `&mut PgConnection`. A `Transaction` isn't,
but it *derefs* to the connection it runs on, the way a `String` derefs to a `str`. So `*tx` is that
connection, and `&mut *tx` borrows it for one query. It must be `&mut` because a connection does one
thing at a time. Here's the whole attempt:

```rust
pub async fn record_win(&self, name: &str) -> Result<(), StoreError> {
    let mut tx = self.pool.begin().await?;

    let wins: Option<i32> = sqlx::query_scalar("SELECT wins FROM players WHERE name = $1")
        .bind(name)
        .fetch_optional(&mut *tx)
        .await?;

    if wins.is_some() {
        sqlx::query("UPDATE players SET wins = wins + 1 WHERE name = $1")
            .bind(name)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("INSERT INTO players (name, wins) VALUES ($1, 1)")
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(())
}
```

There's no rollback in sight. If any `?` returns early, `tx` is dropped, and a transaction that's
dropped before `commit` **rolls back**. Ownership does the cleanup, so no code path can forget it.
`commit` takes `tx` by value, so after committing, the compiler won't let you use it again.

> **Coming from Go:** you'd write `defer tx.Rollback()` right after `BeginTx`, relying on `Rollback`
> doing nothing after a successful `Commit`. In Rust, the transaction's `Drop` does that job.

Run the test:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.18s
```

Three runs, three passes. Fixed? Be suspicious of a race that goes away. The pool starts with a
single open connection and opens more only when they're asked for, which takes a few milliseconds
each: a network round trip, a login, a new server process. Our first transaction grabbed the one
open connection and was done before the others had even connected. By then Chris existed, and
everybody else took the `UPDATE` path. The test passed because it wasn't really concurrent.

A concurrency test should make things happen at the same time, so let's open all the connections
before the wins arrive (with `use sqlx::PgPool;` at the top of the test file):

```rust
/// Opens as many connections as the pool may hold, so that the queries that
/// follow run at the same time instead of waiting for new connections.
async fn open_all_connections(pool: &PgPool) {
    let max = pool.options().get_max_connections();
    let connections = join_all((0..max).map(|_| pool.acquire())).await;
    for connection in connections {
        connection.expect("could not open a connection");
    }
}
```

```rust
// given
let db = TestDb::start().await;
let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
open_all_connections(&db.pool).await;
```

`acquire` borrows a connection from the pool, opening it if needed, and dropping it gives it back
open. The store shares the pool with `db.pool`, so it gets warm connections. And now:

```text
thread 'counts_every_win_when_many_arrive_at_once' (31043214) panicked at tests/postgres_store.rs:68:16:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "23505", message: "duplicate key value violates unique constraint \"players_pkey\"", detail: Some("Key (name)=(Chris) already exists."), hint: None, position: None, where: None, schema: Some("public"), table: Some("players"), column: None, data_type: None, constraint: Some("players_pkey"), file: Some("nbtinsert.c"), line: Some(666), routine: Some("_bt_check_unique") }))
```

The same error, in spite of the transaction. A transaction makes its statements *all or nothing*,
but it doesn't put other transactions on hold. With PostgreSQL's default settings, two transactions
can both look for Chris, both find nothing, and both insert. The second `INSERT` waits for the first
transaction to finish and then fails. (Stricter
[isolation levels](https://www.postgresql.org/docs/current/transaction-iso.html) exist, but then you
have to retry transactions that the database aborts.)

### Write enough code to make it pass

The real problem is that we split one decision over two statements. PostgreSQL can do both in one,
with an "upsert":

```rust
/// Records a win for `name`. A player we haven't seen before starts with
/// one win.
pub async fn record_win(&self, name: &str) -> Result<(), StoreError> {
    sqlx::query(
        "INSERT INTO players (name, wins) VALUES ($1, 1)
         ON CONFLICT (name) DO UPDATE SET wins = players.wins + 1",
    )
    .bind(name)
    .execute(&self.pool)
    .await?;
    Ok(())
}
```

`INSERT … ON CONFLICT (name) DO UPDATE` tries to insert the player, and if a row with that name
already exists, it updates that row instead. `players.wins` is the value already in the table. A
single statement is checked and applied by the database in one step, and the database sorts out who
goes first. The transaction is gone again: one statement doesn't need one.

```text
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.01s
```

The test passes, over and over. So when *do* you need a transaction? When several changes belong
together, say recording a whole tournament with its results, and nobody may ever see half of them.
Then `pool.begin()`, `&mut *tx` and `commit` are what you reach for. They don't turn "read, then
write" into something safe, though. Let the database make the decision, in one statement or with a
constraint.

### Write the test first

Player names come from people typing into a browser or a terminal. Let's give the store some
awkward ones:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn stores_names_exactly_as_they_are_written() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    let names = ["O'Brien", "Robert'); DROP TABLE players;--"];

    // when
    for name in names {
        store.record_win(name).await.unwrap();
    }

    // then
    for name in names {
        assert_eq!(
            store.get_player_score(name).await.unwrap(),
            Some(1),
            "wins of {name}"
        );
    }
}
```

It passes straight away. To see why, let's write `record_win` the way many people first try, by
putting the name straight into the SQL:

```rust
let sql = format!(
    "INSERT INTO players (name, wins) VALUES ('{name}', 1)
     ON CONFLICT (name) DO UPDATE SET wins = players.wins + 1"
);
sqlx::query(&sql).execute(&self.pool).await?;
```

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
   --> src/postgres_store.rs:29:21
    |
 29 |         sqlx::query(&sql).execute(&self.pool).await?;
    |         ----------- ^^^^ dynamic SQL string
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `SqlSafeStr` is not implemented for `&std::string::String`
    = note: prefer literal SQL strings with bind parameters or `QueryBuilder` to add dynamic data to a query.
            
            To bypass this error, manually audit for potential injection vulnerabilities and wrap with `AssertSqlSafe()`.
            For details, see the docs for `SqlSafeStr`.
            
    = note: this trait is only implemented for `&'static str`, not all `&str` like the compiler error may suggest
```

sqlx won't take it. Since version 0.9, `query`, `query_as` and friends only accept SQL that
implements [`SqlSafeStr`](https://docs.rs/sqlx/latest/sqlx/trait.SqlSafeStr.html), and the only
string type that does is `&'static str`: text written into the program, like all our queries so far
and the `include_str!` schema. A `String` built at runtime could contain anything. The compiler also
suggests writing `&*sql`, but as the last note says, that would only give us a `&str` that isn't
`'static`, and it fails the same way.

You can overrule the check by wrapping the string in `sqlx::AssertSqlSafe`, which means "I've
checked this, trust me". Let's do it, to see what sqlx protects us from:

```rust
sqlx::query(sqlx::AssertSqlSafe(sql)).execute(&self.pool).await?;
```

```text
thread 'stores_names_exactly_as_they_are_written' (31046231) panicked at tests/postgres_store.rs:83:38:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "42601", message: "syntax error at or near \"Brien\"", detail: None, hint: None, position: Some(Original(45)), where: None, schema: None, table: None, column: None, data_type: None, constraint: None, file: Some("scan.l"), line: Some(1236), routine: Some("scanner_yyerror") }))
```

In SQL a single quote ends a string, so `VALUES ('O'Brien', 1)` reads as the string `'O'` followed by
the word `Brien`, which makes no sense to PostgreSQL. Mr O'Brien can't win a game.

Robert's name was written to do damage. With `format!`, the first line of our SQL becomes
`… VALUES ('Robert'); DROP TABLE players;--', 1)`: his quote and bracket close our `VALUES`, then
comes a statement of his own, and `--` turns the rest of the line into a comment. We were lucky. The
line break before `ON CONFLICT` left a broken statement behind, and PostgreSQL refused it with a
`syntax error at or near "ON"`.

Don't count on luck. An attack doesn't need a second statement. Record a win for a player called
`Cheater', 1000) --` with the `format!` version: the comment swallows the rest of the first line,
the `ON CONFLICT` line still fits, and afterwards `get_player_score("Cheater")` returns
`Some(1000)`. That's **SQL injection**: text from a user becomes part of the SQL and changes what it
does. It's one of the oldest and most common security holes there is.

Escaping quotes by hand is a game you'll eventually lose. The fix is the one we had all along, so
take `format!` and `AssertSqlSafe` out again and bind the value. sqlx sends the SQL with its `$1` to
PostgreSQL in one message, and PostgreSQL parses it before it has seen any value. The values follow
separately, as plain data. By then there's nothing left to parse, so no value can change the shape
of the query, however many quotes it contains. If you ever need to build SQL at runtime, say a
`WHERE` with a varying number of filters, use sqlx's
[`QueryBuilder`](https://docs.rs/sqlx/latest/sqlx/struct.QueryBuilder.html), which adds the values
as bind parameters as it goes.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v3).

## The league

The last method of the trait lists every player, most wins first.

### Write the test first

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn the_league_lists_players_with_the_most_wins_first() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    record_wins(&store, "Cleo", 1).await;
    record_wins(&store, "Chris", 3).await;
    record_wins(&store, "Tiest", 2).await;

    // when
    let league = store.get_league().await.unwrap();

    // then
    let want = League(vec![
        Player::new("Chris", 3),
        Player::new("Tiest", 2),
        Player::new("Cleo", 1),
    ]);
    assert_eq!(league, want);
}

/// Records `wins` wins for `name`, one after the other.
async fn record_wins(store: &PostgresPlayerStore, name: &str, wins: u32) {
    for _ in 0..wins {
        store.record_win(name).await.unwrap();
    }
}
```

### Try to run the test

```text
error[E0599]: no method named `get_league` found for struct `PostgresPlayerStore` in the current scope
   --> tests/postgres_store.rs:106:24
    |
106 |     let league = store.get_league().await.unwrap();
    |                        ^^^^^^^^^^ method not found in `PostgresPlayerStore`
```

### Make it compile, then watch it fail

`fetch_all` returns every row, as a `Vec` of
[`PgRow`](https://docs.rs/sqlx/latest/sqlx/postgres/struct.PgRow.html). `try_get`, a method of the
[`Row`](https://docs.rs/sqlx/latest/sqlx/trait.Row.html) trait, reads a column by name and decodes
it, checking the type the way `query_scalar` did:

```rust
use sqlx::{PgPool, Row};

use crate::{League, Player, StoreError};
```

```rust
/// Every player, with the most wins first.
pub async fn get_league(&self) -> Result<League, StoreError> {
    let rows = sqlx::query("SELECT name, wins FROM players")
        .fetch_all(&self.pool)
        .await?;

    let mut players = Vec::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        let wins: i32 = row.try_get("wins")?;
        let wins = wins_from_column(&name, wins)?;
        players.push(Player { name, wins });
    }
    Ok(League(players))
}
```

The doc comment promises an order, but the SQL doesn't ask for one:

```text
thread 'the_league_lists_players_with_the_most_wins_first' (31052799) panicked at tests/postgres_store.rs:114:5:
assertion `left == right` failed
  left: League([Player { name: "Cleo", wins: 1 }, Player { name: "Chris", wins: 3 }, Player { name: "Tiest", wins: 2 }])
 right: League([Player { name: "Chris", wins: 3 }, Player { name: "Tiest", wins: 2 }, Player { name: "Cleo", wins: 1 }])
```

Without `ORDER BY`, SQL makes no promise about the order of rows. We got them in the order they were
first inserted, which is what usually happens with a small, fresh table. A bigger table, an index or
a new version of PostgreSQL can change that.

### Write enough code to make it pass

```rust
sqlx::query("SELECT name, wins FROM players ORDER BY wins DESC")
```

`DESC` sorts from high to low. The test passes. What about players with as many wins as each other?

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn players_with_as_many_wins_are_listed_by_name() {
    // given
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();
    for name in ["Tiest", "Cleo", "Chris"] {
        store.record_win(name).await.unwrap();
    }

    // when
    let league = store.get_league().await.unwrap();

    // then
    let want = League(vec![
        Player::new("Chris", 1),
        Player::new("Cleo", 1),
        Player::new("Tiest", 1),
    ]);
    assert_eq!(league, want);
}
```

```text
thread 'players_with_as_many_wins_are_listed_by_name' (31053553) panicked at tests/postgres_store.rs:136:5:
assertion `left == right` failed
  left: League([Player { name: "Tiest", wins: 1 }, Player { name: "Cleo", wins: 1 }, Player { name: "Chris", wins: 1 }])
 right: League([Player { name: "Chris", wins: 1 }, Player { name: "Cleo", wins: 1 }, Player { name: "Tiest", wins: 1 }])
```

Rows that are equal by `ORDER BY` can come back in any order, and a league table that reshuffles
itself on every page load looks broken. A second sort key settles ties:

```rust
sqlx::query("SELECT name, wins FROM players ORDER BY wins DESC, name")
```

Both tests pass.

### Refactor

Copying columns into fields by hand is a chore we'd repeat for every query that returns players.
sqlx can write that code for us:
[`#[derive(sqlx::FromRow)]`](https://docs.rs/sqlx/latest/sqlx/derive.FromRow.html) reads one column
per field, by the field's name, and [`sqlx::query_as`](https://docs.rs/sqlx/latest/sqlx/fn.query_as.html)
works like `query` but turns every row into such a type.

Why not derive it on `Player` directly? Because `Player` belongs to our domain. It's what the server
sends as JSON and what the game works with, and its wins are a `u32`, which sqlx can't decode. So
the database gets a struct of its own, which says exactly what a row looks like and stays private
to the module:

```rust
/// A row of the `players` table, exactly as the database sends it.
#[derive(sqlx::FromRow)]
struct PlayerRow {
    name: String,
    wins: i32,
}

impl PlayerRow {
    /// Turns the row into a player of our league.
    fn into_player(self) -> Result<Player, StoreError> {
        let wins = wins_from_column(&self.name, self.wins)?;
        Ok(Player {
            name: self.name,
            wins,
        })
    }
}
```

```rust
/// Every player, with the most wins first. Players with as many wins are
/// sorted by name.
pub async fn get_league(&self) -> Result<League, StoreError> {
    let rows: Vec<PlayerRow> =
        sqlx::query_as("SELECT name, wins FROM players ORDER BY wins DESC, name")
            .fetch_all(&self.pool)
            .await?;

    let players = rows
        .into_iter()
        .map(PlayerRow::into_player)
        .collect::<Result<Vec<Player>, StoreError>>()?;
    Ok(League(players))
}
```

Collecting an iterator of `Result`s into a `Result<Vec<_>, _>` stops at the first error and returns
it. If every row converts, you get them all in a `Vec`. The `Row` import can go, and `into_player`
gets a unit test of its own, `turns_a_row_into_a_player`, next to the ones for `wins_from_column`.

The derive doesn't change *when* things are checked. Names and types are still matched when the
rows arrive. Leave `wins` out of the `SELECT`, and the league test fails with
`Database(ColumnNotFound("wins"))`. That's also a reason to name the columns rather than write
`SELECT *`: the query says exactly what the struct needs, and a column added to the table later
changes nothing.

All tests pass. The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v4).

## Plugging it in

`PostgresPlayerStore` can do everything a `PlayerStore` does, but it can't *be* one. Its methods are
async and return `Result`s, and the trait's methods are neither. A database call takes time and can
fail, and the file store can fail too: today it prints save errors with `eprintln!` and carries on.
So it's the trait that has to change.

### The trait becomes async

```rust
pub trait PlayerStore: Send + Sync + 'static {
    fn get_player_score(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Option<u32>, StoreError>> + Send;
    fn record_win(&self, name: &str) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn get_league(&self) -> impl Future<Output = Result<League, StoreError>> + Send;
}
```

This is the shape you saw in the [Context](context.md) chapter. Each method is a plain `fn` that
returns `impl Future<…> + Send`, rather than an `async fn`, so that the trait can promise that the
futures may move between threads, which axum needs. Implementations can still be written with
`async fn`. The new `'static` says that a store can't borrow anything short-lived. The server keeps
its store for as long as it runs, and saying it once on the trait saves repeating it on every
generic function that takes a store.

Compiling gives 17 errors of two kinds. The implementations don't match any more:

```text
error[E0277]: `std::option::Option<u32>` is not a future
  --> src/file_system_store.rs:75:47
   |
75 |     fn get_player_score(&self, name: &str) -> Option<u32> {
   |                                               ^^^^^^^^^^^ `std::option::Option<u32>` is not a future
```

And every `dyn PlayerStore` is now an error:

```text
error[E0038]: the trait `PlayerStore` is not dyn compatible
  --> src/texas_holdem.rs:17:16
   |
17 |     store: Arc<dyn PlayerStore>,
   |                ^^^^^^^^^^^^^^^ `PlayerStore` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> src/lib.rs:37:10
   |
33 | pub trait PlayerStore: Send + Sync + 'static {
   |           ----------- this trait is not dyn compatible...
...
37 |     ) -> impl Future<Output = Result<Option<u32>, StoreError>> + Send;
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ ...because method `get_player_score` references an `impl Trait` type in its return type
...
   = help: the following types implement `PlayerStore`:
             file_system_store::FileSystemPlayerStore
             testing::StubPlayerStore
           consider defining an enum where each variant holds one of these types,
           implementing `PlayerStore` for this new enum and using it instead
```

### Why `dyn` stops working

An `Arc<dyn PlayerStore>` doesn't know which store it holds. Calls go through a *vtable*, a table of
function pointers that the compiler builds for each implementation, and every entry needs a
signature it knows in advance. `impl Future` doesn't name a type. It means "some future type that
each implementation picks", and every `async fn` produces a future type of its own, with its own
size. There's no single signature to put in the table, so the trait can't be used behind `dyn`.

There are three ways out:

- **Generics.** Instead of `Arc<dyn PlayerStore>`, code takes an `Arc<S>` where `S: PlayerStore`.
  The compiler then builds a copy of the code for each store type it's used with, and knows every
  future type exactly. You met this in the [Generics](generics.md) chapter.
- **Boxing the futures.** If every method returned a `Pin<Box<dyn Future<…> + Send + '_>>`, there
  would be one signature again. The [async-trait](https://docs.rs/async-trait) crate writes that
  boxing for you, and the [Revisiting HTTP handlers](http-handlers-revisited.md) chapter mentioned
  it. It costs an allocation per call, and the signatures get noisy if you write them by hand.
- **An enum** with one variant per store, as the compiler suggests. It works when you know every
  implementation in advance, but our test doubles live in the `testing` module, and anyone using the
  crate may write their own.

Each of our programs picks one store when it starts and keeps it, so we never need to swap stores
at runtime. Generics cost nothing at runtime, need no extra crate, and the compiler checks
everything. That's our choice. The price is a few type parameters, and that's what the rest of this
section is about.

### Working through the list

**The stores.** The file store's methods become `async fn`s that return `Ok(…)`. Its `record_win`
now passes save errors on, so `StoreError` gets a variant for them, with its own line in `Display`,
`source` returning the inner error, and a `From<io::Error>` for `?`:

```rust
/// The league could not be saved to its file.
File(io::Error),
```

```rust
async fn record_win(&self, name: &str) -> Result<(), StoreError> {
    let mut state = self.lock_state();

    match state.league.find_mut(name) {
        Some(player) => player.wins += 1,
        None => state.league.0.push(Player::new(name, 1)),
    }

    state.save()?;
    Ok(())
}
```

The `eprintln!` is gone, and the callers decide what a failed save means. A test pins this down. A
file that's opened read-only can be read but not written, which makes saving fail:

```rust
#[tokio::test]
async fn reports_an_error_when_the_league_cannot_be_saved() {
    // given
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "[]").unwrap();
    let read_only = File::open(file.path()).unwrap();
    let store = FileSystemPlayerStore::new(read_only).unwrap();

    // when
    let result = store.record_win("Chris").await;

    // then
    assert!(
        matches!(result, Err(StoreError::File(_))),
        "got {result:?}"
    );
}
```

The `std::sync::Mutex` in the file store is fine in an `async fn` as long as no lock is held across
an `.await`, and these methods don't await anything. `StubPlayerStore` changes the same way.

**`TexasHoldem`** becomes generic over its store:

```rust
pub struct TexasHoldem<S> {
    alerter: Arc<dyn BlindAlerter>,
    store: Arc<S>,
}

impl<S: PlayerStore> TexasHoldem<S> {
    pub fn new(alerter: Arc<dyn BlindAlerter>, store: Arc<S>) -> Self {
        TexasHoldem { alerter, store }
    }
}
```

`BlindAlerter` is still a plain, synchronous trait, so it stays behind `dyn`. The two styles mix
without trouble.

**The server** gets the same treatment. Its state and every handler take a type parameter for the
store, `player_server<S: PlayerStore>(store: Arc<S>, …)`, and the routes name the version of each
handler they want, as in `get(league::<S>)`. The state used to be `#[derive(Clone)]`, and that's
where the compiler stops us:

```text
error[E0277]: the trait bound `S: Clone` is not satisfied
   --> src/server.rs:25:5
    |
 25 |     Router::new()
    |     ^^^^^^^^^^^^^ the trait `Clone` is not implemented for `S`
    |
note: required for `ServerState<S>` to implement `Clone`
   --> src/server.rs:18:8
    |
 17 | #[derive(Clone)]
    |          ----- in this derive macro expansion
 18 | struct ServerState<S> {
    |        ^^^^^^^^^^^ - type parameter would need to implement `Clone`
    = help: consider manually implementing `Clone` to avoid undesired bounds caused by "imperfect derives"
```

axum clones the state for every request. Our state holds an `Arc<S>`, and cloning an `Arc` never
needs `S: Clone`. But `#[derive(Clone)]` doesn't look at the fields. It simply requires every type
parameter to be `Clone`, and our stores aren't. (Before this, axum reported the same problem as an
unreadable "`Handler<_, _>` is not satisfied" on each route. When you see that one, check the
state.) As the help says, we write `Clone` by hand:

```rust
/// axum clones the state for every request. Cloning an `Arc` only counts one
/// more user, so this works for any `S` and `G`, cloneable or not.
impl<S, G> Clone for ServerState<S, G> {
    fn clone(&self) -> Self {
        ServerState {
            store: Arc::clone(&self.store),
            game: Arc::clone(&self.game),
        }
    }
}
```

(That's already the final version with a `G` in it. You'll see where it comes from in a moment.)

The handlers have to decide what a store error means for the client. It's our fault, not theirs,
so it's a `500 Internal Server Error`. The details go to the server's log, for whoever runs it:

```rust
async fn league<S: PlayerStore, G: Game>(
    State(state): State<ServerState<S, G>>,
) -> Result<Json<League>, StatusCode> {
    let league = state.store.get_league().await.map_err(internal_error)?;
    Ok(Json(league))
}

/// Tells the client that the problem is on our side, and logs what went
/// wrong for whoever runs the server.
fn internal_error(err: StoreError) -> StatusCode {
    log_error(&err);
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Prints `err` and everything that caused it to standard error.
fn log_error(err: &StoreError) {
    eprintln!("the player store failed: {err}");
    let mut source = err.source();
    while let Some(cause) = source {
        eprintln!("  caused by: {cause}");
        source = cause.source();
    }
}
```

`show_score` and `process_win` match on the result the same way: `Ok(None)` is still a 404, and
`Err(err)` becomes `internal_error(err)`. `log_error` walks down the chain of `source`s, as in the
[Error types](error-types.md) chapter, so the log shows our message *and* what sqlx said.

**The game.** With the store and the server fixed, the library compiles, with one warning:

```text
warning: unused implementer of `Future` that must be used
  --> src/texas_holdem.rs:41:9
   |
41 |         self.store.record_win(winner);
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: futures do nothing unless you `.await` or poll them
```

Take that warning seriously. Calling an async function only *creates* a future, and a future that's
never awaited never runs. This line would record nothing. Adding `.await` isn't allowed in a plain
`fn`, though:

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
  --> src/texas_holdem.rs:41:39
   |
41 |         self.store.record_win(winner).await;
   |                                       ^^^^^ only allowed inside `async` functions and blocks
```

So `Game::finish` becomes async as well, and it passes the store's error on:

```rust
pub trait Game: Send + Sync + 'static {
    /// Starts the game. Blind alerts are sent to `alerts_to` as they come up.
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>);
    /// Finishes the game and records the winner.
    fn finish(&self, winner: &str) -> impl Future<Output = Result<(), StoreError>> + Send;
}
```

```rust
async fn finish(&self, winner: &str) -> Result<(), StoreError> {
    self.store.record_win(winner).await
}
```

Async is contagious: whoever awaits must be async too. `Game` is no longer dyn compatible either,
and the compiler lists 15 places that use `dyn Game`, in the server and in the CLI. They get the
same medicine. The server's state becomes `ServerState<S, G>` with an `Arc<G>`,
`player_server<S: PlayerStore, G: Game>` takes an `Arc<G>`, every handler gets the second
parameter, and `run_game<G: Game>` awaits `finish`. If recording the winner fails, there's no HTTP
response to turn into a 500, so the error goes to the log:

```rust
winner = next_text(&mut socket) => {
    let Some(winner) = winner else {
        return;
    };
    if let Err(err) = game.finish(&winner).await {
        log_error(&err);
    }
    return;
}
```

**The CLI** becomes `Cli<R, W, G>` with an `Arc<G>`, and `play_poker` has to be async to await
`finish`. So far it read from a `std::io::BufRead`, which blocks the thread while it waits for the
user. That's why the CLI's `main` ran it with `spawn_blocking`. Blocking inside async code holds up
one of tokio's worker threads, so the input switches to tokio's asynchronous version,
[`AsyncBufRead`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncBufRead.html), whose
`read_line` comes from `AsyncBufReadExt`:

```rust
use tokio::io::{AsyncBufRead, AsyncBufReadExt};
```

```rust
impl<R: AsyncBufRead + Unpin, W: Write, G: Game> Cli<R, W, G> {
    // ...

    pub async fn play_poker(&mut self) -> io::Result<()> {
        self.tell_user(PLAYER_PROMPT)?;

        let Ok(number_of_players) = self.read_line().await?.trim().parse() else {
            return self.tell_user(BAD_PLAYER_INPUT_ERR_MSG);
        };
        self.game.start(number_of_players, self.alerts_to.clone());

        let winner_input = self.read_line().await?;
        let Some(winner) = extract_winner(&winner_input) else {
            return self.tell_user(BAD_WINNER_INPUT_MSG);
        };
        self.game.finish(winner).await.map_err(io::Error::other)
    }

    async fn read_line(&mut self) -> io::Result<String> {
        let mut line = String::new();
        self.input.read_line(&mut line).await?;
        Ok(line)
    }
}
```

`Unpin` is a technical requirement of `read_line`: the reader must be safe to move around between
polls, and every reader we use is. The output stays a `std::io::Write`. Writing a short line to the
terminal is quick, and our tests keep collecting it in a `Vec<u8>`. A store error becomes an
`io::Error` with [`io::Error::other`](https://doc.rust-lang.org/std/io/struct.Error.html#method.other),
which keeps the original as its source. The CLI's `main` loses its `spawn_blocking`:

```rust
let stdin = BufReader::new(tokio::io::stdin());
Cli::new(stdin, io::stdout(), alerts_to, game)
    .play_poker()
    .await
```

**The tests.** The GameSpy's `finish` becomes `async` and returns `Ok(())`. Tests that call async
methods become `#[tokio::test] async fn` and await them. Forget an `.await`, and the compiler finds
you comparing a future with a value:

```text
error[E0369]: binary operation `==` cannot be applied to type `impl futures_util::Future<Output = Result<league::League, error::StoreError>>`
   --> src/file_system_store.rs:127:9
    |
127 |         assert_eq!(got, want);
    |         ^^^^^^^^^^^^^^^^^^^^^
    |         |
    |         impl futures_util::Future<Output = Result<league::League, error::StoreError>>
    |         league::League
```

`tokio::io::AsyncBufRead` is implemented for `std::io::Cursor`, so the `user_sends` helper in
`tests/cli.rs` doesn't change at all. The tests only gain `#[tokio::test]` and an `.await`. The
server tests don't change either, because the compiler infers `S` and `G` from the `Arc`s they pass
in. Everything is green again, and both programs still use the JSON file.

### Write the test first

The handlers now have a path we've never tested: a failing store. A test double that fails at
everything goes into the `testing` module:

```rust
/// A `PlayerStore` for tests that fails at everything, like a database that
/// can't be reached.
pub struct BrokenPlayerStore;

impl PlayerStore for BrokenPlayerStore {
    async fn get_player_score(&self, _name: &str) -> Result<Option<u32>, StoreError> {
        Err(database_is_down())
    }

    // record_win and get_league fail the same way.
}

/// What sqlx says when no connection to the database came free in time.
fn database_is_down() -> StoreError {
    StoreError::Database(sqlx::Error::PoolTimedOut)
}
```

And a test for each handler in `src/server.rs`, like this one:

```rust
#[tokio::test]
async fn returns_500_when_the_store_fails_to_get_the_league() {
    let app = player_server(Arc::new(BrokenPlayerStore), dummy_game());

    let response = send(app, new_league_request()).await;

    assert_status(&response, StatusCode::INTERNAL_SERVER_ERROR);
}
```

### Try to run the test

All three pass, because we wrote the error handling while fixing compiler errors. A test that has
never failed hasn't proven anything yet, so let `internal_error` return `StatusCode::OK` for a
moment:

```text
the player store failed: the database failed
  caused by: pool timed out while waiting for an open connection
thread 'server::tests::returns_500_when_the_store_fails_to_get_the_league' (31089551) panicked at src/server.rs:280:9:
assertion `left == right` failed: did not get correct status
  left: 200
 right: 500
```

All three fail, and the captured output shows what an operator would see in the log. Put the 500
back.

### Write enough code to make it pass

Now `PostgresPlayerStore` can implement the trait. Its three methods move from the `impl
PostgresPlayerStore` block into an `impl PlayerStore for PostgresPlayerStore` block and lose their
`pub`, because a trait's methods are as public as the trait. Only `new` stays behind. The doc
comments move onto the trait, where they describe what *every* store promises.

The library compiles, but the database tests don't:

```text
error[E0599]: no method named `record_win` found for struct `PostgresPlayerStore` in the current scope
  --> tests/postgres_store.rs:18:11
   |
18 |     store.record_win("Pepper").await.unwrap();
   |           ^^^^^^^^^^ method not found in `PostgresPlayerStore`
   |
  ::: src/lib.rs:38:8
   |
38 |     fn record_win(&self, name: &str) -> impl Future<Output = Result<(), StoreError>> + Send;
   |        ---------- the method is available for `PostgresPlayerStore` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `PlayerStore` which provides `record_win` is implemented but not in scope; perhaps you want to import it
   |
 3 + use sql_v5::PlayerStore;
   |
```

A trait's methods can only be called where the trait is in scope, and the compiler even tells us
which import is missing. With `use sql_v5::PlayerStore;` everything passes.

### Refactor

We now have two real stores, and nothing makes sure they behave the same. The file store sorts the
league in Rust, the Postgres store with `ORDER BY`. Each has tests of its own, written at different
times. As in the [Working without mocks](working-without-mocks.md) chapter, the promises of the
trait go into a **contract**, one set of checks that runs against every implementation. It lives in
the public `testing` module, so that the tests in `tests/` can use it too:

```rust
/// Checks that `store` does what every `PlayerStore` promises.
///
/// The checks share one store, because a fresh database for every check
/// would be slow. So each check uses players of its own. Like the assertions
/// above, the contract panics when the store breaks a promise.
pub async fn player_store_contract(store: &impl PlayerStore) {
    a_player_who_never_won_has_no_score(store).await;
    counts_every_win_of_a_player(store).await;
    the_league_lists_the_most_wins_first(store).await;
}

async fn a_player_who_never_won_has_no_score(store: &impl PlayerStore) {
    let score = store.get_player_score("Apollo").await;

    assert!(
        matches!(score, Ok(None)),
        "a player who never won has no score, got {score:?}"
    );
}

// counts_every_win_of_a_player records three wins for "Ruth" and expects Ok(Some(3)).

async fn the_league_lists_the_most_wins_first(store: &impl PlayerStore) {
    record_wins(store, "Leia", 1).await;
    record_wins(store, "Han", 3).await;
    record_wins(store, "Chewie", 2).await;

    let league = store
        .get_league()
        .await
        .unwrap_or_else(|err| panic!("could not get the league: {err}"));

    // Other checks add players too. Only ours matter here.
    let ours: Vec<Player> = league
        .0
        .into_iter()
        .filter(|player| ["Leia", "Han", "Chewie"].contains(&player.name.as_str()))
        .collect();
    let want = vec![
        Player::new("Han", 3),
        Player::new("Chewie", 2),
        Player::new("Leia", 1),
    ];
    assert_eq!(ours, want, "the league lists the most wins first");
}
```

`record_wins` records a number of wins and panics with a message if one fails. The pantry contract
in Working without mocks gave every check a fresh pantry. Here that would mean a fresh database per
check, so the checks share one store, and the league check only looks at its own three players.

Each store gets a one-line test. The file store's runs on every `cargo test`:

```rust
#[tokio::test]
async fn honours_the_player_store_contract() {
    player_store_contract(&store_with("")).await;
}
```

and the Postgres store's needs Docker:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn honours_the_player_store_contract() {
    let db = TestDb::start().await;
    let store = PostgresPlayerStore::new(db.pool.clone()).await.unwrap();

    player_store_contract(&store).await;
}
```

Both pass. To see the contract catch something, comment out the line that sorts the file store's
league:

```text
thread 'file_system_store::tests::honours_the_player_store_contract' (31092716) panicked at src/testing.rs:254:5:
assertion `left == right` failed: the league lists the most wins first
  left: [Player { name: "Leia", wins: 1 }, Player { name: "Han", wins: 3 }, Player { name: "Chewie", wins: 2 }]
 right: [Player { name: "Han", wins: 3 }, Player { name: "Chewie", wins: 2 }, Player { name: "Leia", wins: 1 }]
```

The contract now says what our first Postgres tests said, for both stores at once. So
`tests/postgres_store.rs` keeps only what's specific to PostgreSQL: the contract, the concurrent
wins, the awkward names and the tie-breaking by name. Each Docker test costs a container start, so
there's no point in paying twice for the same check. The tie-breaking is a promise only the Postgres
store makes. The file store keeps players with as many wins in the order it met them. Nothing
depends on that yet. If something ever does, the promise goes into the contract first, and the
contract shows which store has to change.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v5).

## A fully working app

All the pieces exist. What's left is to put them together the way the programs will: connect to
a database given by a URL, and run the server on it.

### Write the test first

A new test file, `tests/server_postgres.rs`, wires the server up as the web server's `main` will,
and talks to it over HTTP with `oneshot`, like the tests in `tests/server_integration.rs` do for the
file store:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn remembers_the_wins_after_a_restart() {
    // given
    let db = TestDb::start().await;
    let first_run = server_on(&db.url).await;
    send(&first_run, post_win("Pepper")).await;
    drop(first_run);

    // when
    let second_run = server_on(&db.url).await;
    let response = send(&second_run, get_score("Pepper")).await;

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "1");
}

/// The server, wired up like the web server program does it, with its
/// league in the database at `database_url`.
async fn server_on(database_url: &str) -> Router {
    let store = Arc::new(PostgresPlayerStore::connect(database_url).await.unwrap());
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));
    player_server(store, game)
}
```

This test is the reason we wanted a database in the first place: the league has to outlive the
program. A second test, `records_wins_and_shows_them_in_the_score_and_the_league`, posts three wins
and checks the score and the league over HTTP. `send`, `post_win`, `get_score` and `body_text` are
small helpers like the ones in the other server tests.

### Try to run the test

```text
error[E0599]: no associated function or constant named `connect` found for struct `PostgresPlayerStore` in the current scope
  --> tests/server_postgres.rs:64:47
   |
64 |     let store = Arc::new(PostgresPlayerStore::connect(database_url).await.unwrap());
   |                                               ^^^^^^^ associated function or constant not found in `PostgresPlayerStore`

error[E0609]: no field `url` on type `TestDb`
  --> tests/server_postgres.rs:21:29
   |
21 |     let app = server_on(&db.url).await;
   |                             ^^^ unknown field
   |
   = note: available field is: `pool`
```

### Write enough code to make it pass

`connect` creates the pool and hands it to `new`:

```rust
/// Connects to the database at `database_url`, for example
/// `postgres://user:password@localhost:5432/poker`, and creates the table
/// the store needs, unless it's already there.
pub async fn connect(database_url: &str) -> Result<Self, StoreError> {
    let pool = PgPool::connect(database_url).await?;
    PostgresPlayerStore::new(pool).await
}
```

A unit test, `refuses_a_database_url_it_cannot_understand`, checks that
`connect("not a url")` returns a `StoreError::Database` instead of panicking. sqlx rejects that URL
before it touches the network, so the test needs no Docker.

`TestDb` gets a `url` field next to its `pool`, and both tests pass. But now there are warnings:

```text
warning: field `pool` is never read
  --> tests/common/mod.rs:19:9
   |
17 | pub struct TestDb {
   |            ------ field in this struct
18 |     pub url: String,
19 |     pub pool: PgPool,
   |         ^^^^
```

and the same for `url` in the other test file. Every file in `tests/` is a crate of its own, with its
own copy of `mod common`, and the compiler checks each copy separately. `server_postgres.rs` never
reads `pool`, and `postgres_store.rs` never reads `url`. Rather than silence the warning, let's
listen to it. A URL is all a test needs, because the stores can connect by themselves now. So
`TestDb` keeps only the URL and no longer connects at all:

```rust
/// A PostgreSQL server in a Docker container, and the URL to connect to it.
///
/// The container lives as long as this value. When a test ends and drops it,
/// the container is removed.
pub struct TestDb {
    pub url: String,
    _container: ContainerAsync<GenericImage>,
}
```

The tests in `tests/postgres_store.rs` create their stores with
`PostgresPlayerStore::connect(&db.url)`, the way the programs will. The concurrency test, which
needs to warm up the pool first, connects a `PgPool` itself and passes it to `new`.

### See it fail on purpose

The new tests passed as soon as they compiled, because every piece had been tested on its own
before. That's normal for a test that checks the wiring, but let's make sure the restart test can
fail. A tempting "fix" for messy test data is to start every program with a clean table. Put
`DROP TABLE IF EXISTS players;` at the top of `schema.sql`:

```text
test records_wins_and_shows_them_in_the_score_and_the_league ... ok
test remembers_the_wins_after_a_restart ... FAILED
thread 'remembers_the_wins_after_a_restart' (31105861) panicked at tests/server_postgres.rs:57:5:
assertion `left == right` failed
  left: 404
 right: 200
```

Every restart would wipe the league, and only the restart test notices. Take the line out again.

### Wiring up the programs

Both programs read the database's URL from the `DATABASE_URL` environment variable, a common
convention that sqlx's own tools use too. Here's the web server:

```rust
use std::error::Error;
use std::sync::Arc;
use std::{env, process};

use sql_v6::{PostgresPlayerStore, TexasHoldem, alert_when_due, player_server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let Ok(database_url) = env::var("DATABASE_URL") else {
        eprintln!("Please set DATABASE_URL to the PostgreSQL database of the league, like this:");
        eprintln!("DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres");
        process::exit(1);
    };

    let store = Arc::new(PostgresPlayerStore::connect(&database_url).await?);
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store, game)).await?;
    Ok(())
}
```

`main` can fail with a `StoreError` or an `io::Error` now, so it returns `Box<dyn Error>`, which
`?` converts both into. A missing variable deserves a friendlier message than an error value, so it
gets one. The command line app starts the same way, with `TexasHoldem::new(Arc::new(alert_when_due),
store)`, and then runs the `Cli` as before.

### Taking it for a spin

Start a PostgreSQL that stays up between runs:

```sh
docker run --rm --name poker-db -e POSTGRES_PASSWORD=secret -p 5432:5432 postgres:18-alpine
```

Forget the URL, and the server tells you what it needs:

```text
Please set DATABASE_URL to the PostgreSQL database of the league, like this:
DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres
```

With the URL, it starts:

```sh
DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres cargo run --bin sql-v6-webserver
```

```sh
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Floyd
curl -i http://localhost:5000/league
```

```text
HTTP/1.1 200 OK
content-type: application/json
content-length: 54
date: Fri, 11 Dec 2026 12:18:48 GMT

[{"name":"Pepper","wins":2},{"name":"Floyd","wins":1}]
```

Now a game in the terminal, with the same `DATABASE_URL`. Here the player's answers come from a
pipe instead of the keyboard, which is why they don't show up in the output:

```sh
printf '3\nRuth wins\n' | DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres cargo run --bin sql-v6-cli
```

```text
Let's play poker
Type {Name} wins to record a win
Please enter the number of players: Blind is now 100
```

Stop the web server, start it again, and Ruth is in the league next to everyone else:

```text
[{"name":"Pepper","wins":2},{"name":"Floyd","wins":1},{"name":"Ruth","wins":1}]
```

You can look at the data with PostgreSQL's own command line client, which is inside the container:

```sh
docker exec poker-db psql -U postgres -c 'SELECT * FROM players ORDER BY wins DESC, name'
```

```text
  name  | wins 
--------+------
 Pepper |    2
 Floyd  |    1
 Ruth   |    1
(3 rows)
```

Finally, stop the database while the server keeps running, and ask for the league again. After a
while the answer is a `500 Internal Server Error`, and the server's log says why:

```text
the player store failed: the database failed
  caused by: pool timed out while waiting for an open connection
```

"A while" was 30 seconds: that's how long a pool waits for a connection by default. A real service
would choose a shorter `acquire_timeout` with
[`PgPoolOptions`](https://docs.rs/sqlx/latest/sqlx/postgres/type.PgPoolOptions.html). Notice that
the log looks exactly like the one from our `BrokenPlayerStore` test. Our test double told the
truth.

The code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v6).

## Wrapping up

The poker league now lives in PostgreSQL. The web server, the browser game and the command line app
all record wins in the same database, the league survives restarts and crashes, and wins that arrive
together are all counted. The JSON file store is still there, still tested, and a contract makes
sure both stores keep the same promises.

### Rust

- `PgPool` is a pool of connections. Create one when the program starts, clone it freely, and pass
  `&pool` to queries.
- `sqlx::query`, `query_scalar` and `query_as` send one statement with `$1`, `$2`, … placeholders.
  `.bind` supplies the values. `fetch_one`, `fetch_optional`, `fetch_all` and `execute` say how many
  rows you expect, and `raw_sql` runs a script without parameters.
- Rows become structs with `Row::try_get` or `#[derive(sqlx::FromRow)]`. Names and types are
  checked when the rows arrive. A private row struct keeps sqlx's types out of the domain, and
  PostgreSQL has no unsigned integers, so `u32::try_from` converts at the border.
- sqlx 0.9 accepts only `&'static str` as SQL. Values always go in as bind parameters, never with
  `format!`.
- `pool.begin()` starts a transaction, `&mut *tx` runs a query in it, `commit()` ends it, and
  dropping it rolls back. A transaction makes changes all or nothing, but it doesn't make "read,
  then write" safe. `INSERT … ON CONFLICT DO UPDATE` does it in one statement.
- A trait with `fn … -> impl Future<Output = …> + Send` methods can't be used as `dyn`. Generics
  replace it: `TexasHoldem<S>`, `ServerState<S, G>`, `Cli<R, W, G>`. `#[derive(Clone)]` on a generic
  struct demands `Clone` of its type parameters, so write `Clone` by hand when the fields are `Arc`s.
- A future does nothing until it's awaited. Async spreads upwards: whoever awaits must be async too.
- `testcontainers` waits for the second "ready" of the PostgreSQL image with
  `LogWaitStrategy::with_times(2)`, and a struct that owns the container keeps the database alive
  for exactly one test.

### TDD

- Test code that talks to a database against a real database. Only a real one tells you whether
  the SQL is valid, whether the constraints hold and what the rows look like.
- Many of our reds came from PostgreSQL itself: a missing table, a missing row, a duplicate key, a
  syntax error. Real error messages say more than any mock could.
- Ask the awkward questions: a player who never won, a second win, twenty wins at once, a name with
  a quote. Each one found a real bug.
- A concurrency test that passes may simply not be concurrent. Make sure things really happen at the
  same time, and watch the test fail before you trust it.
- When a trait changes, let the compiler make the to-do list, and the tests tell you when you're
  done. That's what made turning half the program async a series of small steps.
- A contract that runs against every implementation keeps them honest, and lets each store's own
  tests focus on what's special about it. Only the parts that need Docker pay for it.
