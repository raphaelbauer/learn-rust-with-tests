# SQL with sqlx and PostgreSQL

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql)**

Sooner or later most programs need to remember things, and very often they remember them in a
relational database. In this chapter we'll write the code that talks to one: a **repository** for a
small library that stores books and lends them out, backed by a real PostgreSQL running in Docker.

We'll stay close to the metal. There's no ORM and no code generation: we write SQL by hand, send it
with the [sqlx](https://docs.rs/sqlx) crate, and copy the rows that come back into our own structs.
That's more typing than an ORM, but nothing is hidden, and you'll understand what any higher-level
tool does for you afterwards. The Go book has no chapter like this one, so it's written for Rust
from scratch.

By the end of this chapter you will have seen:

- how to start a throwaway PostgreSQL from a test with `testcontainers`, and how to wait for it
  properly
- connection pools, connection strings, and the `fetch_*` family of sqlx functions
- `INSERT … RETURNING`, bind parameters, and turning rows into structs, first by hand and then
  with `#[derive(sqlx::FromRow)]`
- why gluing SQL together with `format!` is dangerous, and how sqlx tries to stop you
- a domain error type that hides `sqlx::Error` from callers
- transactions that roll back on their own when something fails
- where a repository sits in an application, with a fake and a contract to keep it honest

You'll need [Docker](https://www.docker.com) running, as in the
[Scaling acceptance tests](scaling-acceptance-tests.md) chapter. The crates are called `sql-v1`,
`sql-v2` and so on, one per step. In a project of your own, the crate would just be `library`.

## Hello, database

Before we store anything, let's prove we can start a database from a test and talk to it. The
smallest question we can ask PostgreSQL is a sum.

### Write the test first

```rust
#[cfg(test)]
mod tests {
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
}
```

That's a lot for `1 + 1`, so let's go through it:

- **The container.** `GenericImage` runs any image from Docker Hub, here the official
  [postgres](https://hub.docker.com/_/postgres) image with the small Alpine Linux base. The image
  refuses to start without a password for the default user `postgres`, which we set with
  `with_env_var`. The port setup is the same as in the previous chapters: Docker maps the container's
  port 5432, PostgreSQL's default, to a free port on your machine, and `get_host_port_ipv4` tells us
  which one. The wait message is copied from the server's log, the same trick we used for our own
  servers before.
- **The connection string.** `postgres://user:password@host:port/database` is the usual way to say
  where a database is. The image creates a database called `postgres` for us.
- **The pool.** A [`PgPool`](https://docs.rs/sqlx/latest/sqlx/type.PgPool.html) is a *pool* of
  connections to PostgreSQL. Opening a connection is slow: a network round trip, a login, and a new
  server process on the other side. So a pool keeps connections open and lends them out, one query
  at a time. `PgPool::connect` opens the first connection straight away, so a wrong address or
  password fails here and not at the first query.
- **The query.** [`sqlx::query_scalar`](https://docs.rs/sqlx/latest/sqlx/fn.query_scalar.html) is
  for queries that return a single value: it takes the first column of the row.
  `fetch_one(&pool)` sends the query using a connection from the pool and returns the first row
  that comes back. Rust can't know what type PostgreSQL will send, so we say what we expect with
  `let sum: i32`.
- **Async.** Talking to a database means waiting for the network. Every sqlx call returns a future,
  and the test is an `async fn` run by `#[tokio::test]` so it can `.await` them.

> **Coming from Go:** `PgPool` plays the role of `*sql.DB`. Both are pools rather than single
> connections, both are safe to use from many tasks at once, and in both cases you create one when
> the program starts and share it.

### Try to run the test

```text
error[E0432]: unresolved import `sqlx`
 --> src/lib.rs:3:9
  |
3 |     use sqlx::PgPool;
  |         ^^^^ use of unresolved module or unlinked crate `sqlx`
  |
  = help: if you wanted to use a crate named `sqlx`, use `cargo add sqlx` to add it to your `Cargo.toml`
```

The compiler says the same about `testcontainers` and `tokio`.

### Make it compile, then watch it fail

Add the three crates. So far only the test uses them, so they're dev-dependencies:

```toml
[dev-dependencies]
sqlx = { workspace = true }
testcontainers = { workspace = true }
tokio = { workspace = true }
```

In the book's workspace, sqlx is version 0.9 with the features `runtime-tokio` (run on the tokio
runtime) and `postgres` (include the PostgreSQL driver). sqlx supports several databases and
runtimes, and you only compile the ones you ask for. Run the tests:

```text
running 1 test
test tests::postgres_adds_numbers ... ignored, needs Docker

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The test didn't run, because it's marked `#[ignore = "needs Docker"]`. Every test in this book that
needs Docker is marked like that, so a plain `cargo test` works on any machine, even without
Docker. To run them as well, ask for it:

```sh
cargo test -- --include-ignored
```

`--include-ignored` runs the ignored tests *and* the normal ones. (`--ignored`, which you met in the
previous chapters, runs *only* the ignored ones.) Use it throughout this chapter. The first run
downloads the PostgreSQL image, so give it a minute.

```text
thread 'tests::postgres_adds_numbers' (29121540) panicked at src/lib.rs:23:48:
called `Result::unwrap()` on an `Err` value: Io(Os { code: 54, kind: ConnectionReset, message: "Connection reset by peer" })
```

The container started and the wait finished, but the connection failed. On my machine this happens
every time. On yours it might fail only now and then, which would be worse: a flaky test.

### The database is ready. Twice.

Start the image by hand and read its log:

```sh
docker run --rm -e POSTGRES_PASSWORD=postgres postgres:18-alpine
```

Here are the interesting lines:

```text
2026-12-10 09:53:18.369 UTC [46] LOG:  listening on Unix socket "/var/run/postgresql/.s.PGSQL.5432"
2026-12-10 09:53:18.372 UTC [46] LOG:  database system is ready to accept connections
server started
waiting for server to shut down....2026-12-10 09:53:18.479 UTC [46] LOG:  received fast shutdown request
server stopped

PostgreSQL init process complete; ready for start up.

2026-12-10 09:53:18.607 UTC [1] LOG:  listening on IPv4 address "0.0.0.0", port 5432
2026-12-10 09:53:18.613 UTC [1] LOG:  database system is ready to accept connections
```

The message we waited for appears **twice**. On its first start, the image creates a fresh database
and then runs a *temporary* server to set it up: it creates users and databases and runs any
setup scripts you put in the image. That server only listens on a Unix socket inside the
container, not on the network. Then the image stops it and starts the real server, which listens on
port 5432.

Our test waited for the first message, the temporary server's, and connected while there was nothing
listening on the port yet. On my machine, Docker's port forwarding accepted the connection and then
dropped it, hence "Connection reset by peer". sqlx retries a connection that's *refused*, because
a server that's starting up does that, but a reset looks like a real error, so it gives up.

The fix is to wait until the message has appeared twice. `WaitFor::message_on_stdout` can't count,
but the [`LogWaitStrategy`](https://docs.rs/testcontainers/latest/testcontainers/core/wait/struct.LogWaitStrategy.html)
behind it can:

```rust
use testcontainers::core::wait::LogWaitStrategy;
```

```rust
let container = GenericImage::new("postgres", "18-alpine")
    .with_exposed_port(5432.tcp())
    .with_wait_for(WaitFor::log(
        LogWaitStrategy::stdout_or_stderr("database system is ready to accept connections")
            .with_times(2),
    ))
    .with_env_var("POSTGRES_PASSWORD", "postgres")
    .start()
    .await
    .unwrap();
```

`stdout_or_stderr` looks at both output streams, because the two messages don't even go to the same
one. The temporary server's log ends up on stdout, while the real server writes to stderr. That's
why waiting for the message on *stderr* only would also work, and it's what the Postgres image in
the [testcontainers-modules](https://docs.rs/testcontainers-modules) crate does. Counting to two
says more clearly what we mean.

Run the test a few times:

```text
running 1 test
test tests::postgres_adds_numbers ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
```

It passes every time, and it takes about a second: starting the container, setting up the database,
connecting, querying and removing the container again. When you test against anything that takes a
while to start, find out exactly what "ready" means, and don't settle for a wait that works most of
the time.

### See it fail on purpose

The test went green without ever going red for the right reason, so let's break it. Postgres has
several integer types, and `1 + 1` adds two `integer`s. What if we guess `i64` instead of `i32`?

```rust
let sum: i64 = sqlx::query_scalar("SELECT 1 + 1")
```

```text
thread 'tests::postgres_adds_numbers' (29122600) panicked at src/lib.rs:31:14:
called `Result::unwrap()` on an `Err` value: ColumnDecode { index: "0", source: "mismatched types; Rust type `i64` (as SQL type `INT8`) is not compatible with SQL type `INT4`" }
```

The query ran fine. The failure came when sqlx tried to **decode** column 0 of the row into the
type we asked for. With plain query strings, sqlx can't check types at compile time, because the
compiler can't see inside the database. It checks them at runtime, when the row arrives, and it
refuses to silently convert. Here's how the most common Postgres types map to Rust:

| PostgreSQL                    | Rust     |
|-------------------------------|----------|
| `INTEGER` (`INT4`)            | `i32`    |
| `BIGINT` (`INT8`), `BIGSERIAL`| `i64`    |
| `TEXT`, `VARCHAR`             | `String` |
| `BOOLEAN`                     | `bool`   |

The [sqlx docs](https://docs.rs/sqlx/latest/sqlx/postgres/types/index.html) have the full list.
Change it back to `i32`.

### Refactor

Every test in this chapter needs a fresh database, so the container setup moves into a helper. It
goes into its own module, compiled only for tests:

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
is dropped, so `TestDb` has to keep it, even though nobody ever reads it. The underscore tells both
the compiler and the reader that this is on purpose. Be careful with a similar-looking line,
`let _ = container;`. The bare `_` isn't a variable, so it drops the value on the spot, and the
database would vanish before the test even starts. Struct fields are dropped in the order they're
declared, so `pool` closes its connections before the container goes away.

`lib.rs` declares the module only for tests, and the test shrinks:

```rust
#[cfg(test)]
mod test_db;

#[cfg(test)]
mod tests {
    use crate::test_db::TestDb;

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
}
```

The test still passes, in about a second. A panicking test also drops its `TestDb`, so failed tests
clean up after themselves too. Only if you kill the test run, with Ctrl+C for example, can a
container be left behind. `testcontainers` labels its containers, so you can find them with
`docker ps --filter label=org.testcontainers.managed-by=testcontainers`.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v1).

## Storing a book

Our library needs books. A book has a title, an author and a number of copies on the shelf. Once
it's stored, it also has an id.

### Write the test first

The repository will live in a new module, `src/books.rs`, declared with `pub mod books;` in
`lib.rs`. We start with its test:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_db::TestDb;

    #[tokio::test]
    #[ignore = "needs Docker"]
    async fn inserting_a_book_returns_it_with_an_id() {
        // given
        let db = TestDb::start().await;
        let repository = BookRepository::new(db.pool.clone());
        let dune = NewBook {
            title: "Dune".to_string(),
            author: "Frank Herbert".to_string(),
            copies_available: 2,
        };

        // when
        let book = repository.insert(&dune).await.unwrap();

        // then
        assert!(book.id > 0, "the database should give the book an id");
        assert_eq!(book.title, dune.title);
        assert_eq!(book.author, dune.author);
        assert_eq!(book.copies_available, dune.copies_available);
    }
}
```

There are two book types here, `NewBook` going in and `Book` coming out. The difference is the id.
The database hands out ids, so a book we haven't stored yet doesn't have one. We could use a single
`Book` with `id: Option<i64>`, but then every piece of code that reads a book would have to deal
with a missing id, even though a book we loaded from the database always has one. Two types make
the wrong state impossible to write down.

Cloning the pool for the repository is cheap. A `PgPool` is a handle to the pool, and its clones
all share the same connections, much like an `Arc`.

### Try to run the test

```text
error[E0422]: cannot find struct, variant or union type `NewBook` in this scope
  --> src/books.rs:12:20
   |
12 |         let dune = NewBook {
   |                    ^^^^^^^ not found in this scope

error[E0433]: cannot find type `BookRepository` in this scope
  --> src/books.rs:11:26
   |
11 |         let repository = BookRepository::new(db.pool.clone());
   |                          ^^^^^^^^^^^^^^ use of undeclared type `BookRepository`
```

### Make it compile, then watch it fail

The library code needs sqlx now, so move it from `[dev-dependencies]` to `[dependencies]`. tokio
stays where it is: the library never mentions tokio itself, because sqlx's `runtime-tokio` feature
takes care of that. Only the tests need it, for `#[tokio::test]`.

```toml
[dependencies]
sqlx = { workspace = true }

[dev-dependencies]
testcontainers = { workspace = true }
tokio = { workspace = true }
```

Then the two types, and a repository that holds a pool:

```rust
//! Books, and the repository that stores them in PostgreSQL.

use sqlx::{PgPool, Row};

/// A book we want to store. It has no id yet: the database hands that out.
#[derive(Debug, Clone, PartialEq)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}

/// A book that is stored in the database.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}

/// Stores books in PostgreSQL, using plain SQL.
pub struct BookRepository {
    pool: PgPool,
}
```

Now the method. It sends an `INSERT` and copies the row that comes back into a `Book`:

```rust
impl BookRepository {
    pub fn new(pool: PgPool) -> BookRepository {
        BookRepository { pool }
    }

    /// Stores `new_book` and returns it as a `Book`, with the id the database gave it.
    pub async fn insert(&self, new_book: &NewBook) -> Result<Book, sqlx::Error> {
        let row = sqlx::query(
            "INSERT INTO books (title, author, copies_available)
             VALUES ($1, $2, $3)
             RETURNING id, title, author, copies_available",
        )
        .bind(&new_book.title)
        .bind(&new_book.author)
        .bind(new_book.copies_available)
        .fetch_one(&self.pool)
        .await?;

        Ok(Book {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            author: row.try_get("author")?,
            copies_available: row.try_get("copies_available")?,
        })
    }
}
```

There's a lot packed in here:

- **`&self`.** The method doesn't change the repository. The pool does all the bookkeeping about
  connections, and it's safe to share. So many tasks can use one repository at the same time,
  for example the handlers of a web server. Compare that with the `Pantry` of the
  [previous chapter](working-without-mocks.md), whose methods needed `&mut self` because the pantry
  itself changed.
- **Placeholders.** `$1`, `$2` and `$3` are placeholders, PostgreSQL's way of marking "a value goes
  here". (MySQL and SQLite write them as `?`.) Each `.bind(…)` supplies the next value, in order.
  The SQL text itself never changes. We'll see why that matters a lot later in the chapter.
- **`RETURNING`.** A Postgres `INSERT` can send back columns of the row it just wrote, so we get the
  new id without a second query.
- **`fetch_one`** returns the first row and fails if there's none. `INSERT … RETURNING` gives us
  exactly one row for one book. The row is a
  [`PgRow`](https://docs.rs/sqlx/latest/sqlx/postgres/struct.PgRow.html).
- **`try_get`** reads a column by name and decodes it into the type the field needs. Like
  `query_scalar` before, it checks the type when it runs, and fails if they don't match. It's a
  method of the [`Row`](https://docs.rs/sqlx/latest/sqlx/trait.Row.html) trait, which is why we
  import `Row`.
- **`?`** passes any `sqlx::Error` up to the caller: a lost connection, an error from PostgreSQL, a
  column that doesn't decode. For now our method returns `sqlx::Error` too.

You might wonder why `copies_available` is an `i32`. A number of copies can't be negative, so `u32`
seems a better fit. Try it, and the compiler stops you where the value is bound:

```text
error[E0277]: the trait bound `u32: sqlx::Encode<'_, _>` is not satisfied
  --> src/books.rs:41:15
   |
41 |         .bind(new_book.copies_available)
   |          ---- ^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `sqlx::Encode<'_, _>` is not implemented for `u32`
   |          |
   |          required by a bound introduced by this call
   |
   = help: the following other types implement trait `sqlx::Encode<'q, DB>`:
             `f32` implements `sqlx::Encode<'_, Postgres>`
             `f32` implements `sqlx::Encode<'_, sqlx::Any>`
             `f64` implements `sqlx::Encode<'_, Postgres>`
             `f64` implements `sqlx::Encode<'_, sqlx::Any>`
             `i16` implements `sqlx::Encode<'_, Postgres>`
             `i16` implements `sqlx::Encode<'_, sqlx::Any>`
             `i32` implements `sqlx::Encode<'_, Postgres>`
             `i32` implements `sqlx::Encode<'_, sqlx::Any>`
           and 3 others
```

PostgreSQL has no unsigned integer types, so sqlx has nothing to turn a `u32` into. We'll use an
`INTEGER` column and an `i32`, and later we'll let the database itself refuse negative numbers.

Run the test:

```text
thread 'books::tests::inserting_a_book_returns_it_with_an_id' (29128262) panicked at src/books.rs:72:51:
called `Result::unwrap()` on an `Err` value: Database(PgDatabaseError { severity: Error, code: "42P01", message: "relation \"books\" does not exist", detail: None, hint: None, position: Some(Original(13)), where: None, schema: None, table: None, column: None, data_type: None, constraint: None, file: Some("parse_relation.c"), line: Some(1498), routine: Some("parserOpenTable") })
```

That's a good red. Our Rust code compiled and the SQL reached PostgreSQL, which answered with an
error. "Relation" is database-speak for a table, and `position: 13` points at the 13th character of
our SQL, where `books` starts. Every PostgreSQL error has a five-character code, here `42P01`,
"undefined table". The [list of codes](https://www.postgresql.org/docs/current/errcodes-appendix.html)
is worth a bookmark.

### Write enough code to make it pass

The database is empty. We need to create the table, and we'll keep its definition in a file of its
own, `schema.sql`, next to `Cargo.toml`:

```sql
-- The tables of our little library. Safe to run more than once.

CREATE TABLE IF NOT EXISTS books (
    id               BIGSERIAL PRIMARY KEY,
    title            TEXT      NOT NULL,
    author           TEXT      NOT NULL,
    copies_available INTEGER   NOT NULL
);
```

`BIGSERIAL` is a `BIGINT` that the database fills in from a counter, 1, 2, 3 and so on, which is
why `Book::id` is an `i64`. `NOT NULL` means a column must always have a value. Without it, Rust
would need an `Option` to read the column.

A function in `lib.rs` runs the file:

```rust
use sqlx::PgPool;

pub mod books;

#[cfg(test)]
mod test_db;

/// Creates the tables in `schema.sql`, unless they already exist.
pub async fn create_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("../schema.sql"))
        .execute(pool)
        .await?;
    Ok(())
}
```

- [`include_str!`](https://doc.rust-lang.org/std/macro.include_str.html) reads the file at
  compile time and pastes its contents into the program as a string. The SQL travels inside the
  binary, so there's no file to find at runtime.
- [`sqlx::raw_sql`](https://docs.rs/sqlx/latest/sqlx/fn.raw_sql.html) sends SQL as it is, and it
  may contain several statements. It can't take bind parameters, which is fine for a fixed script
  like this one. `sqlx::query` is the opposite: one statement, with parameters.
- `execute` is for statements that don't return rows.

`create_schema` is library code, not test code. A real program has to create its tables too. Call it
in `TestDb::start`, right after connecting, so every test starts with the tables in place:

```rust
let pool = PgPool::connect(&url)
    .await
    .expect("could not connect to PostgreSQL");
create_schema(&pool)
    .await
    .expect("could not create the tables");
```

```text
running 1 test
test books::tests::inserting_a_book_returns_it_with_an_id ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s
```

Our first struct went into a database and came back with an id.

`IF NOT EXISTS` makes the script safe to run against a database that already has the table. It
also means the script can never *change* a table that exists. That's fine here, because every test
starts with an empty database. Real projects use migrations instead, which we'll come back to at
the end.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v2).

## Reading books back

Storing books isn't much use if we can't find them again. We'll add two ways to read: one book by
its id, and all books.

### Write the test first

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn finds_a_book_by_its_id() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let stored = repository
        .insert(&new_book("Dune", "Frank Herbert", 2))
        .await
        .unwrap();

    // when
    let found = repository.find_by_id(stored.id).await.unwrap();

    // then
    assert_eq!(found, Some(stored));
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn finds_nothing_for_an_unknown_id() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());

    // when
    let found = repository.find_by_id(42).await.unwrap();

    // then
    assert_eq!(found, None);
}

fn new_book(title: &str, author: &str, copies_available: i32) -> NewBook {
    NewBook {
        title: title.to_string(),
        author: author.to_string(),
        copies_available,
    }
}
```

Looking up an id that doesn't exist isn't an error. It's a perfectly normal question with the
answer "no such book", so `find_by_id` returns an `Option<Book>`. The `new_book` helper keeps the
tests short, and the first test uses it too now.

### Try to run the test

```text
error[E0599]: no method named `find_by_id` found for struct `books::BookRepository` in the current scope
  --> src/books.rs:89:32
   |
23 | pub struct BookRepository {
   | ------------------------- method `find_by_id` not found for this struct
...
89 |         let found = repository.find_by_id(stored.id).await.unwrap();
   |                                ^^^^^^^^^^ method not found in `books::BookRepository`
```

### Make it compile, then watch it fail

We already know `fetch_one`, so a first attempt might copy `insert`:

```rust
/// The book with this `id`, or `None` if there isn't one.
pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, sqlx::Error> {
    let row =
        sqlx::query("SELECT id, title, author, copies_available FROM books WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

    Ok(Some(Book {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        author: row.try_get("author")?,
        copies_available: row.try_get("copies_available")?,
    }))
}
```

```text
test books::tests::inserting_a_book_returns_it_with_an_id ... ok
test books::tests::finds_nothing_for_an_unknown_id ... FAILED
test books::tests::finds_a_book_by_its_id ... ok

---- books::tests::finds_nothing_for_an_unknown_id stdout ----

thread 'books::tests::finds_nothing_for_an_unknown_id' (29130558) panicked at src/books.rs:119:53:
called `Result::unwrap()` on an `Err` value: RowNotFound
```

`fetch_one` insists on a row. When there's none, it returns the error `RowNotFound`.

### Write enough code to make it pass

[`fetch_optional`](https://docs.rs/sqlx/latest/sqlx/query/struct.Query.html#method.fetch_optional)
gives us `Option<PgRow>` instead, with `None` for no row. We now copy columns into a `Book` in two
places, so that becomes a function of its own, and `insert` ends with `book_from_row(&row)` as
well:

```rust
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
```

```rust
/// The book with this `id`, or `None` if there isn't one.
pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, sqlx::Error> {
    let row =
        sqlx::query("SELECT id, title, author, copies_available FROM books WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

    match row {
        Some(row) => Ok(Some(book_from_row(&row)?)),
        None => Ok(None),
    }
}
```

and, outside the `impl` block:

```rust
/// Copies the columns of a row from the `books` table into a `Book`.
fn book_from_row(row: &PgRow) -> Result<Book, sqlx::Error> {
    Ok(Book {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        author: row.try_get("author")?,
        copies_available: row.try_get("copies_available")?,
    })
}
```

All three tests pass.

> **Coming from Go:** `database/sql` reports a missing row as the error `sql.ErrNoRows`, and you
> check for it with `errors.Is`. In sqlx you decide up front how many rows you expect:
> `fetch_one` when there must be a row, `fetch_optional` when there may be none, `fetch_all` for
> any number. "No row" then shows up as `None` or an empty `Vec`, and the type system makes you
> handle it.

### Listing all books

The next test stores two books and expects them back sorted by title:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn lists_all_books_sorted_by_title() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    for book in [
        new_book("Dune", "Frank Herbert", 2),
        new_book("Brave New World", "Aldous Huxley", 1),
    ] {
        repository.insert(&book).await.unwrap();
    }

    // when
    let books = repository.find_all().await.unwrap();

    // then
    let titles: Vec<&str> = books.iter().map(|book| book.title.as_str()).collect();
    assert_eq!(titles, ["Brave New World", "Dune"]);
}
```

`fetch_all` collects every row into a `Vec<PgRow>`:

```rust
/// Every book, sorted by title.
pub async fn find_all(&self) -> Result<Vec<Book>, sqlx::Error> {
    let rows = sqlx::query("SELECT id, title, author, copies_available FROM books")
        .fetch_all(&self.pool)
        .await?;

    rows.iter().map(book_from_row).collect()
}
```

The last line turns each row into a `Result<Book, sqlx::Error>`. Collecting an iterator of
`Result`s into a `Result<Vec<Book>, _>` stops at the first error and returns it. If every row is
fine, you get them all in a `Vec`.

The doc comment promises sorting, but the SQL doesn't ask for it. The test notices:

```text
thread 'books::tests::lists_all_books_sorted_by_title' (29131260) panicked at src/books.rs:156:9:
assertion `left == right` failed
  left: ["Dune", "Brave New World"]
 right: ["Brave New World", "Dune"]
```

Without `ORDER BY`, SQL makes no promise about the order of rows. Here we got them in the order we
inserted them, which is what usually happens with a small, fresh table. "Usually" is the
dangerous part. A bigger table, an index, or a new version of PostgreSQL can change it. So
whenever order matters, say so:

```rust
sqlx::query("SELECT id, title, author, copies_available FROM books ORDER BY title")
```

All four tests pass.

### Refactor

`book_from_row` is a chore we'd have to repeat for every struct we store. sqlx can write it for us.
[`#[derive(sqlx::FromRow)]`](https://docs.rs/sqlx/latest/sqlx/derive.FromRow.html) generates the
same code, reading one column per field by the field's name:

```rust
/// A book that is stored in the database.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub copies_available: i32,
}
```

and [`sqlx::query_as`](https://docs.rs/sqlx/latest/sqlx/fn.query_as.html) works like `query`, but
turns each row into a type that implements `FromRow`. `book_from_row` and the `Row` import can go:

```rust
impl BookRepository {
    pub fn new(pool: PgPool) -> BookRepository {
        BookRepository { pool }
    }

    /// Stores `new_book` and returns it as a `Book`, with the id the database gave it.
    pub async fn insert(&self, new_book: &NewBook) -> Result<Book, sqlx::Error> {
        sqlx::query_as(
            "INSERT INTO books (title, author, copies_available)
             VALUES ($1, $2, $3)
             RETURNING id, title, author, copies_available",
        )
        .bind(&new_book.title)
        .bind(&new_book.author)
        .bind(new_book.copies_available)
        .fetch_one(&self.pool)
        .await
    }

    /// The book with this `id`, or `None` if there isn't one.
    pub async fn find_by_id(&self, id: i64) -> Result<Option<Book>, sqlx::Error> {
        sqlx::query_as("SELECT id, title, author, copies_available FROM books WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Every book, sorted by title.
    pub async fn find_all(&self) -> Result<Vec<Book>, sqlx::Error> {
        sqlx::query_as("SELECT id, title, author, copies_available FROM books ORDER BY title")
            .fetch_all(&self.pool)
            .await
    }
}
```

We never write `Book` in the calls. Rust infers it from the return type: `fetch_optional` has to
produce an `Option<Book>`, so `query_as` must build `Book`s.

The derive changes nothing about *when* things are checked. The column names and types are still
matched against the struct at runtime. Leave `copies_available` out of a `SELECT` and the test
fails with a `ColumnNotFound` error. That's one reason to list the columns rather than write
`SELECT *`. The query says exactly what the struct needs, and a column added to the table later
won't change what the query returns.

The tests still pass. The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v3).

## Changing and removing books

Copies get bought and lost, and books get removed from the catalogue. Time for `UPDATE` and
`DELETE`.

### Write the test first

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn updates_a_book() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let stored = repository
        .insert(&new_book("Dune", "Frank Herbert", 2))
        .await
        .unwrap();
    let changed = Book {
        copies_available: 5,
        ..stored.clone()
    };

    // when
    repository.update(&changed).await.unwrap();

    // then
    let found = repository.find_by_id(stored.id).await.unwrap();
    assert_eq!(found, Some(changed));
}
```

`..stored.clone()` is the **struct update syntax**: take every field we didn't name from this other
value.

### Write enough code to make it pass

After the compiler complains about the missing method, we write it:

```rust
/// Saves the title, author and copies of `book`, which must already be stored.
pub async fn update(&self, book: &Book) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE books SET title = $1, author = $2, copies_available = $3 WHERE id = $4",
    )
    .bind(&book.title)
    .bind(&book.author)
    .bind(book.copies_available)
    .bind(book.id)
    .execute(&self.pool)
    .await?;

    Ok(())
}
```

`UPDATE` returns no rows, so we use `execute` again. The test passes.

### Updating a book that isn't there

What should happen when we update a book that doesn't exist? Nothing gets updated, and the caller
should hear about it. We want an error, and we want a *specific* one, so the caller can tell
"no such book" from "the database is down".

sqlx has an error that looks right, `sqlx::Error::RowNotFound`, but using it would tie every
caller to sqlx. Code that uses the repository shouldn't need to know which crate talks to the
database, or that there's a database at all. So the repository gets an error type of its own, in
`src/error.rs`, declared with `pub mod error;` in `lib.rs`. The test says what we want:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn updating_an_unknown_book_fails_with_not_found() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let unknown = Book {
        id: 42,
        title: "The Book of Sand".to_string(),
        author: "Jorge Luis Borges".to_string(),
        copies_available: 1,
    };

    // when
    let result = repository.update(&unknown).await;

    // then
    assert!(
        matches!(result, Err(RepositoryError::NotFound)),
        "expected NotFound, got {result:?}"
    );
}
```

`sqlx::Error` doesn't implement `PartialEq`, so we can't compare results with `assert_eq!`. The
[`matches!`](https://doc.rust-lang.org/std/macro.matches.html) macro checks a value against a
pattern instead, and the message after the condition shows what we got if the check fails.

It's built like the `DictionaryError` from the [Maps](maps.md) chapter: an enum, `Display` for
people and `Error` so it fits in with other errors. This one also wraps another error, so `source`
gives access to the cause. The [Error types](error-types.md) chapter goes deeper into that.

```rust
//! What can go wrong when we store and read books.

use std::error::Error;
use std::fmt;

/// Why a repository operation failed.
///
/// Callers match on these variants. They never have to look inside an `sqlx::Error`.
#[derive(Debug)]
pub enum RepositoryError {
    /// There's no book with that id.
    NotFound,
    /// Anything else: the database is down, the SQL is wrong, ...
    Database(sqlx::Error),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryError::NotFound => write!(f, "no such book"),
            RepositoryError::Database(_) => write!(f, "the database failed"),
        }
    }
}

impl Error for RepositoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            RepositoryError::Database(err) => Some(err),
            _ => None,
        }
    }
}

/// Lets `?` turn an `sqlx::Error` into a `RepositoryError`.
impl From<sqlx::Error> for RepositoryError {
    fn from(err: sqlx::Error) -> Self {
        RepositoryError::Database(err)
    }
}
```

Every method now returns `Result<…, RepositoryError>`. Thanks to the `From` implementation, the `?`
after each `.await` converts sqlx's errors for us. The methods that ended with a bare `.await` need
a `?` and an `Ok` now, for example:

```rust
/// Every book, sorted by title.
pub async fn find_all(&self) -> Result<Vec<Book>, RepositoryError> {
    let books =
        sqlx::query_as("SELECT id, title, author, copies_available FROM books ORDER BY title")
            .fetch_all(&self.pool)
            .await?;
    Ok(books)
}
```

The tests compile again, and the new one fails:

```text
thread 'books::tests::updating_an_unknown_book_fails_with_not_found' (29150812) panicked at src/books.rs:225:9:
expected NotFound, got Ok(())
```

An `UPDATE` that matches no rows isn't an error to PostgreSQL. It updated everything we asked for:
nothing. But it does tell us how many rows it changed, and `execute` passes that on:

```rust
/// Saves the title, author and copies of `book`, which must already be stored.
pub async fn update(&self, book: &Book) -> Result<(), RepositoryError> {
    let result = sqlx::query(
        "UPDATE books SET title = $1, author = $2, copies_available = $3 WHERE id = $4",
    )
    .bind(&book.title)
    .bind(&book.author)
    .bind(book.copies_available)
    .bind(book.id)
    .execute(&self.pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(RepositoryError::NotFound);
    }
    Ok(())
}
```

Green. `DELETE` works the same way. Its two tests, `deletes_a_book` and
`deleting_an_unknown_book_fails_with_not_found`, look just like the ones for `update`:

```rust
/// Removes the book with this `id`.
pub async fn delete(&self, id: i64) -> Result<(), RepositoryError> {
    let result = sqlx::query("DELETE FROM books WHERE id = $1")
        .bind(id)
        .execute(&self.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(RepositoryError::NotFound);
    }
    Ok(())
}
```

### One title, one book

A library catalogue shouldn't list the same title twice. Let's say so in a test:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn refuses_a_second_book_with_the_same_title() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    repository
        .insert(&new_book("Dune", "Frank Herbert", 2))
        .await
        .unwrap();

    // when
    let result = repository
        .insert(&new_book("Dune", "Someone Else", 1))
        .await;

    // then
    assert!(
        matches!(result, Err(RepositoryError::DuplicateTitle)),
        "expected DuplicateTitle, got {result:?}"
    );
}
```

Add a `DuplicateTitle` variant to the enum (and a line for it in `Display`) to make it compile, and
run it:

```text
thread 'books::tests::refuses_a_second_book_with_the_same_title' (29136443) panicked at src/books.rs:286:9:
expected DuplicateTitle, got Ok(Book { id: 2, title: "Dune", author: "Someone Else", copies_available: 1 })
```

We could check for an existing title in Rust before inserting, with a `SELECT` first. But between
our `SELECT` and our `INSERT`, another request could insert the same title, and we'd have two
copies anyway. The database is the one place that sees every write, so we let it enforce the rule
with a `UNIQUE` constraint in `schema.sql`:

```sql
    title            TEXT      NOT NULL UNIQUE,
```

```text
thread 'books::tests::refuses_a_second_book_with_the_same_title' (29136704) panicked at src/books.rs:286:9:
expected DuplicateTitle, got Err(Database(Database(PgDatabaseError { severity: Error, code: "23505", message: "duplicate key value violates unique constraint \"books_title_key\"", detail: Some("Key (title)=(Dune) already exists."), hint: None, position: None, where: None, schema: Some("public"), table: Some("books"), column: None, data_type: None, constraint: Some("books_title_key"), file: Some("nbtinsert.c"), line: Some(666), routine: Some("_bt_check_unique") })))
```

The database refuses the second book. The doubled `Database(Database(…))` is our variant wrapping
sqlx's `Error::Database` variant, which wraps the error PostgreSQL sent. It has everything we need:
code `23505` means "unique violation", and the `constraint` field names the rule that was broken.
PostgreSQL named it `books_title_key` for us, from the table and the column.

The `From` implementation is where sqlx's errors turn into ours, so that's where this one gets its
variant:

```rust
/// Lets `?` turn an `sqlx::Error` into a `RepositoryError`.
///
/// Errors that break one of our constraints get their own variant.
/// Postgres names the constraint in the error.
impl From<sqlx::Error> for RepositoryError {
    fn from(err: sqlx::Error) -> Self {
        let constraint = err
            .as_database_error()
            .and_then(|db_err| db_err.constraint());
        match constraint {
            Some("books_title_key") => RepositoryError::DuplicateTitle,
            _ => RepositoryError::Database(err),
        }
    }
}
```

[`as_database_error`](https://docs.rs/sqlx/latest/sqlx/enum.Error.html#method.as_database_error)
gives us the database's error, if this is one, and
[`constraint`](https://docs.rs/sqlx/latest/sqlx/error/trait.DatabaseError.html#method.constraint)
the name of the constraint it broke, if any. sqlx also offers
`is_unique_violation()`, and `code()` for the raw `23505`. Those tell you *some* unique constraint
was broken, but our table already has two (a primary key is unique too). The constraint's name
says exactly which rule it was. All tests pass.

From now on, callers of the repository can write `Err(RepositoryError::DuplicateTitle) => …` and
never see an `sqlx::Error`, except wrapped inside `Database` for problems they can't do anything
about anyway.

### Quotes, and SQL injection

Every query so far has been a fixed string with placeholders. You may have wondered why we bother.
Wouldn't it be simpler to put the values straight into the SQL with `format!`? Let's find out with
a new feature: finding the books by an author.

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn finds_books_by_an_author_with_a_quote_in_their_name() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    for book in [
        new_book("The Third Policeman", "Flann O'Brien", 1),
        new_book("Dune", "Frank Herbert", 2),
        new_book("At Swim-Two-Birds", "Flann O'Brien", 1),
    ] {
        repository.insert(&book).await.unwrap();
    }

    // when
    let books = repository.find_by_author("Flann O'Brien").await.unwrap();

    // then
    assert_eq!(titles(&books), ["At Swim-Two-Birds", "The Third Policeman"]);
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn an_author_name_is_never_run_as_sql() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    repository
        .insert(&new_book("Dune", "Frank Herbert", 2))
        .await
        .unwrap();

    // when
    let books = repository
        .find_by_author("nobody' OR 'a' = 'a")
        .await
        .unwrap();

    // then
    assert_eq!(books, []);
}

fn titles(books: &[Book]) -> Vec<&str> {
    books.iter().map(|book| book.title.as_str()).collect()
}
```

The second test looks odd, but bear with it. (`titles` also tidies up
`lists_all_books_sorted_by_title`.) Here's the `format!` version:

```rust
/// Every book by `author`, sorted by title.
pub async fn find_by_author(&self, author: &str) -> Result<Vec<Book>, RepositoryError> {
    let sql = format!(
        "SELECT id, title, author, copies_available FROM books
         WHERE author = '{author}'
         ORDER BY title"
    );
    let books = sqlx::query_as(&sql).fetch_all(&self.pool).await?;
    Ok(books)
}
```

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
   --> src/books.rs:75:36
    |
 75 |         let books = sqlx::query_as(&sql).fetch_all(&self.pool).await?;
    |                     -------------- ^^^^ dynamic SQL string
    |                     |
    |                     required by a bound introduced by this call
    |
    = help: the trait `SqlSafeStr` is not implemented for `&std::string::String`
    = note: prefer literal SQL strings with bind parameters or `QueryBuilder` to add dynamic data to a query.

            To bypass this error, manually audit for potential injection vulnerabilities and wrap with `AssertSqlSafe()`.
            For details, see the docs for `SqlSafeStr`.

    = note: this trait is only implemented for `&'static str`, not all `&str` like the compiler error may suggest
```

sqlx won't take it. Since version 0.9, `query`, `query_as` and friends accept only SQL that
implements [`SqlSafeStr`](https://docs.rs/sqlx/latest/sqlx/trait.SqlSafeStr.html), and the only
string type that does is `&'static str`: text written into the program, like all our queries so
far. A `String` built at runtime might contain anything. You can override the check by wrapping
the string in `AssertSqlSafe` (from `use sqlx::AssertSqlSafe;`), which means "I have checked
this, trust me". Let's do that, to see what sqlx is protecting us from:

```rust
let books = sqlx::query_as(AssertSqlSafe(sql))
    .fetch_all(&self.pool)
    .await?;
```

It compiles, and both tests fail:

```text
---- books::tests::an_author_name_is_never_run_as_sql stdout ----

thread 'books::tests::an_author_name_is_never_run_as_sql' (29137811) panicked at src/books.rs:331:9:
assertion `left == right` failed
  left: [Book { id: 1, title: "Dune", author: "Frank Herbert", copies_available: 2 }]
 right: []

---- books::tests::finds_books_by_an_author_with_a_quote_in_their_name stdout ----

thread 'books::tests::finds_books_by_an_author_with_a_quote_in_their_name' (29137812) panicked at src/books.rs:307:70:
called `Result::unwrap()` on an `Err` value: Database(Database(PgDatabaseError { severity: Error, code: "42601", message: "syntax error at or near \"Brien\"", detail: None, hint: None, position: Some(Original(92)), where: None, schema: None, table: None, column: None, data_type: None, constraint: None, file: Some("scan.l"), line: Some(1236), routine: Some("scanner_yyerror") }))
```

Look at the SQL that `format!` built for Flann O'Brien:

```sql
WHERE author = 'Flann O'Brien'
```

In SQL a single quote ends a string. PostgreSQL reads `'Flann O'` as the string, then finds the
word `Brien` where it expected the end of the condition, and gives up with a syntax error.

The second test is worse, because there's no error at all. Our "author" contains quotes in just the
right places:

```sql
WHERE author = 'nobody' OR 'a' = 'a'
```

That's valid SQL, and the condition is true for every row, so we got every book in the library.
This is **SQL injection**: text from a user becomes part of the SQL and changes what it does. Here
it lists some books. In a table of users and passwords, the same trick logs someone in without a
password. It's one of the oldest and most common security holes there is.

Escaping quotes by hand (writing `''` for `'`) is a race you'll eventually lose: there are other
special characters, other encodings, and other databases with other rules. The real fix is the one
we've used all along. Take `AssertSqlSafe` and `format!` out again and bind the value:

```rust
/// Every book by `author`, sorted by title.
pub async fn find_by_author(&self, author: &str) -> Result<Vec<Book>, RepositoryError> {
    let books = sqlx::query_as(
        "SELECT id, title, author, copies_available FROM books
         WHERE author = $1
         ORDER BY title",
    )
    .bind(author)
    .fetch_all(&self.pool)
    .await?;
    Ok(books)
}
```

Both tests pass. Why is this safe, where `format!` wasn't? Because the SQL text and the values
never get mixed. sqlx sends PostgreSQL the query with its `$1` in one message, and PostgreSQL
parses it before it has seen any values. The values follow in a separate message, as plain data.
By then there's no parsing left to do, so no value can change the shape of the query, however many
quotes it contains.

The `SqlSafeStr` check is only a speed bump, but it's a good one. If you ever really need to
build SQL at runtime, say a `WHERE` clause with a varying number of filters, use sqlx's
[`QueryBuilder`](https://docs.rs/sqlx/latest/sqlx/struct.QueryBuilder.html), which adds values as
bind parameters as you go.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v4).

## Lending books: transactions

Now the library opens its doors. Members borrow books, and every loan has to be recorded. A
second table holds the loans:

```sql
CREATE TABLE IF NOT EXISTS loans (
    id      BIGSERIAL PRIMARY KEY,
    book_id BIGINT    NOT NULL REFERENCES books (id),
    member  TEXT      NOT NULL
);
```

`REFERENCES books (id)` is a **foreign key**: the database refuses a loan for a book that doesn't
exist. A loan comes back from the database as a struct, like a book:

```rust
/// One copy of a book, lent to a member of the library.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Loan {
    pub id: i64,
    pub book_id: i64,
    pub member: String,
}
```

### Write the test first

Lending a book does two things: it records a loan, and it takes a copy off the shelf.

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn lending_a_book_records_a_loan_and_takes_a_copy() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let book = repository
        .insert(&new_book("Dune", "Frank Herbert", 2))
        .await
        .unwrap();

    // when
    let loan = repository.lend(book.id, "alice").await.unwrap();

    // then
    assert_eq!(repository.loans_of("alice").await.unwrap(), [loan]);
    assert_eq!(copies_available(&repository, book.id).await, 1);
}

async fn copies_available(repository: &BookRepository, id: i64) -> i32 {
    let book = repository.find_by_id(id).await.unwrap().unwrap();
    book.copies_available
}
```

### Write enough code to make it pass

Two statements, one for each thing lending does, and a query to list a member's loans:

```rust
/// Lends a copy of the book to `member`: records a loan and takes a copy
/// off the shelf.
pub async fn lend(&self, book_id: i64, member: &str) -> Result<Loan, RepositoryError> {
    let loan = sqlx::query_as(
        "INSERT INTO loans (book_id, member) VALUES ($1, $2) RETURNING id, book_id, member",
    )
    .bind(book_id)
    .bind(member)
    .fetch_one(&self.pool)
    .await?;

    sqlx::query("UPDATE books SET copies_available = copies_available - 1 WHERE id = $1")
        .bind(book_id)
        .execute(&self.pool)
        .await?;

    Ok(loan)
}

/// The loans of `member`, oldest first.
pub async fn loans_of(&self, member: &str) -> Result<Vec<Loan>, RepositoryError> {
    let loans =
        sqlx::query_as("SELECT id, book_id, member FROM loans WHERE member = $1 ORDER BY id")
            .bind(member)
            .fetch_all(&self.pool)
            .await?;
    Ok(loans)
}
```

`copies_available - 1` lets the database do the arithmetic on the value it has right now, instead
of us reading the number, subtracting in Rust and writing it back. That's both shorter and safe
when two loans happen at once, as we'll see. The test passes.

### No copies left

What if every copy is already lent out?

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn lending_a_book_without_copies_fails_and_leaves_no_loan_behind() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let book = repository
        .insert(&new_book("Dune", "Frank Herbert", 0))
        .await
        .unwrap();

    // when
    let result = repository.lend(book.id, "alice").await;

    // then
    assert!(
        matches!(result, Err(RepositoryError::NoCopiesLeft)),
        "expected NoCopiesLeft, got {result:?}"
    );
    assert_eq!(repository.loans_of("alice").await.unwrap(), []);
}
```

With a `NoCopiesLeft` variant added to the error, it compiles and fails:

```text
thread 'books::tests::lending_a_book_without_copies_fails_and_leaves_no_loan_behind' (29142502) panicked at src/books.rs:405:9:
expected NoCopiesLeft, got Ok(Loan { id: 1, book_id: 1, member: "alice" })
```

Alice got a book that wasn't there, and Dune now has -1 copies. Back when the compiler wouldn't let
us use `u32`, we said the database should refuse negative numbers. A `CHECK` constraint does that:

```sql
    copies_available INTEGER   NOT NULL CHECK (copies_available >= 0)
```

```text
thread 'books::tests::lending_a_book_without_copies_fails_and_leaves_no_loan_behind' (29142668) panicked at src/books.rs:405:9:
expected NoCopiesLeft, got Err(Database(Database(PgDatabaseError { severity: Error, code: "23514", message: "new row for relation \"books\" violates check constraint \"books_copies_available_check\"", detail: Some("Failing row contains (1, Dune, Frank Herbert, -1)."), hint: None, position: None, where: None, schema: Some("public"), table: Some("books"), column: None, data_type: None, constraint: Some("books_copies_available_check"), file: Some("execMain.c"), line: Some(2076), routine: Some("ExecConstraints") })))
```

The `UPDATE` would have made the row `(1, Dune, Frank Herbert, -1)`, and the database refused. We
know where to turn that into our own error:

```rust
match constraint {
    Some("books_title_key") => RepositoryError::DuplicateTitle,
    Some("books_copies_available_check") => RepositoryError::NoCopiesLeft,
    _ => RepositoryError::Database(err),
}
```

```text
thread 'books::tests::lending_a_book_without_copies_fails_and_leaves_no_loan_behind' (29142880) panicked at src/books.rs:409:9:
assertion `left == right` failed
  left: [Loan { id: 1, book_id: 1, member: "alice" }]
 right: []
```

Now we get the right error, but look at the second assertion. Alice has a loan for a book she never
got. The `INSERT` worked, the `UPDATE` failed, and nothing undid the `INSERT`. Our library's records
say a copy is lent out that's still on the shelf.

You could swap the two statements, so the `UPDATE` fails before anything is inserted. That fixes
this test, but not the problem: any failure between two statements leaves half of the change behind.
The program could crash, the connection could drop, or the second statement could break a different
rule. We need both statements to happen, or neither. That's what a **transaction** is for.

### Write enough code to make it pass

[`pool.begin()`](https://docs.rs/sqlx/latest/sqlx/struct.Pool.html#method.begin) takes a connection
from the pool and starts a transaction on it. Every statement of the transaction has to run on that
one connection, so we pass the transaction to the queries instead of the pool:

```rust
let mut tx = self.pool.begin().await?;

let loan = sqlx::query_as(
    "INSERT INTO loans (book_id, member) VALUES ($1, $2) RETURNING id, book_id, member",
)
.bind(book_id)
.bind(member)
.fetch_one(&mut tx)
.await?;
```

```text
error[E0277]: the trait bound `&mut Transaction<'_, Postgres>: Executor<'_>` is not satisfied
   --> src/books.rs:130:20
    |
130 |         .fetch_one(&mut tx)
    |          --------- ^^^^^^^ the trait `Executor<'_>` is not implemented for `&mut Transaction<'_, Postgres>`
    |          |
    |          required by a bound introduced by this call
    |
help: the following other types implement trait `Executor<'c>`
...
   ::: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/sqlx-postgres-0.9.1/src/connection/executor.rs:444:1
    |
444 |   impl<'c> Executor<'c> for &'c mut PgConnection {
    |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `&'c mut PgConnection` implements `Executor<'c>`
```

The `fetch_*` and `execute` methods accept an
[`Executor`](https://docs.rs/sqlx/latest/sqlx/trait.Executor.html): something that can run a query.
A `&Pool` is one, as we've been using all along, and the list shows that a `&mut PgConnection` is
another. A `Transaction` isn't, but it *derefs* to the connection it runs on, the same way a
`String` derefs to a `str`. So `*tx` is that `PgConnection`, and `&mut *tx` borrows it mutably for
one query. It has to be `&mut` because a connection can only do one thing at a time. Here's the
whole method:

```rust
/// Lends a copy of the book to `member`: records a loan and takes a copy
/// off the shelf. Either both happen, or neither does.
pub async fn lend(&self, book_id: i64, member: &str) -> Result<Loan, RepositoryError> {
    let mut tx = self.pool.begin().await?;

    let loan = sqlx::query_as(
        "INSERT INTO loans (book_id, member) VALUES ($1, $2) RETURNING id, book_id, member",
    )
    .bind(book_id)
    .bind(member)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query("UPDATE books SET copies_available = copies_available - 1 WHERE id = $1")
        .bind(book_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(loan)
}
```

The tests pass. There's no explicit rollback anywhere, so how did the loan disappear? When the
`UPDATE` fails, `?` returns early, `tx` goes out of scope and is dropped, and a `Transaction` that's
dropped before `commit` **rolls back**. Until `commit`, nobody else can see the new loan, and after
a rollback it's as if it never existed. The ownership rules you've been learning do the cleanup:
there's no code path that forgets it.

> **Coming from Go:** in Go you'd write `defer tx.Rollback()` right after `db.BeginTx`, and rely on
> `Rollback` doing nothing after a successful `Commit`. In Rust the `Drop` of the transaction does
> that job, so you can't forget it. Note that `commit` takes `tx` by value: after committing, the
> compiler won't let you use the transaction again.

### Two members, one copy

There's one more thing our database now does for us. Suppose Alice and Bob ask for the last copy of
Dune at the same moment:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn only_one_of_two_members_gets_the_last_copy() {
    // given
    let db = TestDb::start().await;
    let repository = BookRepository::new(db.pool.clone());
    let book = repository
        .insert(&new_book("Dune", "Frank Herbert", 1))
        .await
        .unwrap();

    // when
    let (alice, bob) = tokio::join!(
        repository.lend(book.id, "alice"),
        repository.lend(book.id, "bob"),
    );

    // then
    assert!(
        alice.is_ok() != bob.is_ok(),
        "expected exactly one loan, got {alice:?} and {bob:?}"
    );
    assert_eq!(copies_available(&repository, book.id).await, 0);
}
```

[`tokio::join!`](https://docs.rs/tokio/latest/tokio/macro.join.html) runs both futures at the same
time and waits for both, and each loan gets its own connection and its own transaction from the
pool. The `!=` between the two booleans means "exactly one of them".

The test passes straight away. Whichever `UPDATE` comes second finds zero copies, breaks the
`CHECK`, and its transaction rolls back, including its loan. To see that the test can fail, take the
`CHECK` out of `schema.sql` for a moment:

```text
thread 'books::tests::only_one_of_two_members_gets_the_last_copy' (29166332) panicked at src/books.rs:433:9:
expected exactly one loan, got Ok(Loan { id: 1, book_id: 1, member: "alice" }) and Ok(Loan { id: 2, book_id: 1, member: "bob" })
```

Put it back. This is the payoff of putting rules into the database. A check in Rust code
(`if copies > 0 { … }`) would read the number, and then act on it while another request might be
changing it. The database checks and changes the row in one step, while other transactions wait
their turn.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v5).

## Where the repository fits

Look at what the repository does: it turns method calls into SQL and rows into structs, and it lets
the database enforce rules that are about the *data* itself: unique titles, no negative copies, no
half-done loans. It doesn't know anything about how the library is run. That's on purpose. The
repository is the lowest layer of an application, and rules about *behaviour* belong in a layer
above it.

Here's such a rule: **a member may borrow at most three books at a time**. We'll put it into a small
service, the `Librarian`, and test it without a database at all.

### Write the test first

```rust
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
```

There's no `#[ignore]`, because this test won't need Docker. The librarian works with an
`InMemoryLibrary`, a fake like the ones in [Working without mocks](working-without-mocks.md). In
this file, `new_book(title)` is a helper that gives a book ten copies, so that copies never get in
the way. Two more tests check that a member can borrow a book at all, and that the limit is per
member.

To make the librarian work with both the fake and the real repository, we describe what it needs in
a trait, in `src/library.rs`:

```rust
//! What the librarian needs from the place where books and loans are kept.

use crate::books::{Book, Loan, NewBook};
use crate::error::RepositoryError;

/// Somewhere to keep books and loans.
///
/// `BookRepository` keeps them in PostgreSQL. Tests use a fake that keeps them
/// in memory. The contract in `contract.rs` checks that both behave the same.
pub trait Library {
    /// Stores `new_book` and returns it with its id.
    fn insert(
        &self,
        new_book: &NewBook,
    ) -> impl Future<Output = Result<Book, RepositoryError>> + Send;

    /// Lends a copy of the book to `member`.
    /// Fails with `NoCopiesLeft`, and records nothing, when every copy is lent out.
    fn lend(
        &self,
        book_id: i64,
        member: &str,
    ) -> impl Future<Output = Result<Loan, RepositoryError>> + Send;

    /// The loans of `member`, oldest first.
    fn loans_of(
        &self,
        member: &str,
    ) -> impl Future<Output = Result<Vec<Loan>, RepositoryError>> + Send;
}
```

The methods are async, written the way you saw in
[Scaling acceptance tests](scaling-acceptance-tests.md): a plain `fn` that returns
`impl Future<…> + Send`. That promises callers that the futures can move between threads, which a
web server will need. Implementations can still use `async fn`.

The librarian only needs `lend` and `loans_of`. `insert` is in the trait so that tests, and the
contract below, can put books into any library.

`BookRepository` already has these three methods. They move out of its own `impl` block into an
`impl Library for BookRepository` block, without the `pub`, since a trait's methods are as public as
the trait. Nothing else changes, and the other methods stay where they are. The tests in `books.rs`
keep working because `use super::*` brings the `Library` trait into scope, and a trait's methods can
only be called where the trait is in scope.

The fake keeps books and loans in two `Vec`s:

```rust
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
```

`insert` pushes a `Book` with the next id, and `loans_of` filters the loans by member. `lend`
does what the repository does, in Rust:

```rust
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
```

The trait's methods take `&self`, like the repository's, so the fake keeps its state behind a
[`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), and `self.state()` locks it.
`expect` is fine here, because the fake is test code: it lives in `src/in_memory.rs`, declared with
`#[cfg(test)]`. A `std::sync::Mutex` works in async code as long as you never hold the lock across
an `.await`, and the fake never awaits anything.

The first version of the librarian passes every request straight on, so we can watch the test fail:

```text
thread 'librarian::tests::a_member_cannot_borrow_more_than_three_books' (29148002) panicked at src/librarian.rs:100:9:
expected LimitReached, got Ok(Loan { id: 4, book_id: 4, member: "alice" })
```

### Write enough code to make it pass

```rust
/// How many books a member may have at the same time.
pub const MAX_LOANS: usize = 3;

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
```

`LendingError` has two variants: `LimitReached`, and `Library(RepositoryError)` for whatever the
library reports, with a `From<RepositoryError>` so `?` can convert. Like `RepositoryError`, it
implements `Display` and `Error`. All three librarian tests pass.

`Librarian` is generic over its library, so in production it's a `Librarian<BookRepository>` and
in tests a `Librarian<InMemoryLibrary>`. A program would create one `PgPool` when it starts, from a
URL in its configuration, wrap it in a `BookRepository`, and hand that to the `Librarian`.

### Keeping the fake honest

The librarian's tests are only as good as the fake. If the fake lent out copies it didn't have, they
would happily pass while production behaved differently. So, as in
[Working without mocks](working-without-mocks.md), we write down what every `Library` must do as a
contract, and run it against both implementations. It goes into `src/contract.rs`, compiled only
for tests:

```rust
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
```

The pantry contract in the previous chapter took a factory and gave every check a fresh pantry.
Here, a fresh library would mean a fresh container for every check. Instead, the contract takes one
library, and each check uses its own titles and members, so the checks can't see each other's data.
That's the "own clean space" idea the previous chapter mentioned for databases.

Each implementation gets a one-line test. The fake's runs on every `cargo test`:

```rust
#[tokio::test]
async fn in_memory_library_honours_the_library_contract() {
    library_contract(&InMemoryLibrary::default()).await;
}
```

and the repository's needs Docker:

```rust
#[tokio::test]
#[ignore = "needs Docker"]
async fn book_repository_honours_the_library_contract() {
    let db = TestDb::start().await;
    library_contract(&BookRepository::new(db.pool.clone())).await;
}
```

Both pass. A test that has never failed hasn't proven anything, so take the copies check out of
the fake's `lend` and run the tests:

```text
thread 'in_memory::tests::in_memory_library_honours_the_library_contract' (29151987) panicked at src/contract.rs:38:5:
lending a book without copies fails with NoCopiesLeft, got Ok(Loan { id: 4, book_id: 2, member: "dave" })
```

The contract catches the lie. Put the check back.

Notice what the contract *doesn't* promise. Lend a book that doesn't exist, and the fake says
`NotFound`, while PostgreSQL rejects the loan with a foreign key violation (`loans_book_id_fkey`)
that ends up as `RepositoryError::Database`. The fake doesn't refuse duplicate titles either.
Nothing depends on those cases yet. When something does, the promise goes into the contract first,
and the contract shows you which implementation has to change.

Now compare the two ways of running the tests. Without Docker:

```text
test librarian::tests::a_member_cannot_borrow_more_than_three_books ... ok
test librarian::tests::the_limit_is_per_member ... ok
test librarian::tests::lends_a_book_to_a_member ... ok
test in_memory::tests::in_memory_library_honours_the_library_contract ... ok

test result: ok. 4 passed; 0 failed; 15 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

and with `--include-ignored`:

```text
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.52s
```

The business rule is tested in no time at all. Only the repository, the one piece whose whole job is
talking to PostgreSQL, pays for a real database.

One honest caveat about the rule itself. The librarian *reads* the number of loans and then *acts*
on it. If Alice sends two requests at the same moment while she has two books, both could see two
loans and both could succeed. Remember the last copy of Dune, where the database's `CHECK` made a
race like this harmless? If the limit really mattered, you would enforce it the same way, for
example by counting her loans inside the lending transaction while holding a lock on her row in a
`members` table. Every rule has to live somewhere, and the database is the only place that sees
every request.

The code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sql/v6).

## Going further

We kept things deliberately low level. Here's what to look at next, and why we left it out.

**One container per test.** Every test in this chapter starts its own PostgreSQL. That's simple and
keeps the tests completely isolated, and on my machine it costs about a second per test. The tests
run in parallel, so the 14 database tests of v5 take about 5 seconds in total. When that gets too
slow, the usual next step is one container for the whole test run, with each test getting its own
space: its own database (`CREATE DATABASE test_17`), or its own transaction that's rolled back at the
end of the test. Both take more code than our `TestDb`.

**`#[sqlx::test]`** does the "own database" approach for you. Put
[`#[sqlx::test]`](https://docs.rs/sqlx/latest/sqlx/attr.test.html) on a test that takes a `PgPool`,
and sqlx creates a fresh database on the server named by the `DATABASE_URL` environment variable,
applies your migrations and hands your test a pool. When the test passes, the database is dropped
again. A failed test's database is kept, so you can look inside. You start that server yourself,
for example with `docker compose`, instead of from the test.

**Migrations.** Our `schema.sql` with `CREATE TABLE IF NOT EXISTS` can create tables, but it can't
change them once they exist. Real projects keep a folder of numbered migration files, each one a
small change, and record in the database which ones have run.
[`sqlx::migrate!`](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html) embeds such a folder in your
program, and `sqlx::migrate!().run(&pool)` brings any database up to date.

**Compile-time checked queries.** sqlx's macros
[`query!`](https://docs.rs/sqlx/latest/sqlx/macro.query.html) and `query_as!` check your SQL while
your program compiles. They send each query to a real database
and ask it which parameters and columns it has. A typo in a column name, or an `i64` where the
column is an `INTEGER`, becomes a compile error instead of a failing test. The price is that
compiling now needs a running database with the right schema, or metadata saved beforehand with
`cargo sqlx prepare` and committed to the repository. We skipped them so that this book's code
compiles anywhere, and because writing the mapping by hand first shows you what the macros do. Once
that's clear, they're well worth a look.

## Wrapping up

We built a repository for a small library, one test at a time, against a real PostgreSQL. It
stores structs, reads them back, changes and deletes them, lends books in transactions and reports
failures in its own terms. A service with a business rule sits on top of it, tested with a fake
that a contract keeps honest.

### Rust

- `PgPool` is a pool of connections. Create it once, clone it freely, and pass `&pool` to queries.
- `sqlx::query` and `query_as` send one statement with `$1`, `$2`, … placeholders. `.bind` supplies
  the values, and `fetch_one`, `fetch_optional`, `fetch_all` and `execute` say how many rows you
  expect. `raw_sql` runs a whole script without parameters.
- Rows become structs by hand with `Row::try_get`, or with `#[derive(sqlx::FromRow)]`. Either way,
  names and types are checked at runtime, when the rows arrive. Postgres has no unsigned integers.
- sqlx 0.9 accepts only `&'static str` as SQL, unless you wrap a string in `AssertSqlSafe`. Values
  always go in as bind parameters, never with `format!`.
- A domain error enum with `From<sqlx::Error>` lets `?` translate errors, and
  `as_database_error().and_then(|e| e.constraint())` tells you which rule the database enforced.
- `pool.begin()` starts a transaction, `&mut *tx` runs a query in it, `commit()` ends it, and
  dropping it rolls back.
- An async trait written as `fn …(&self) -> impl Future<Output = …> + Send` puts the repository
  behind a seam. A fake with a `Mutex` implements it with `&self` too.
- `testcontainers`' `LogWaitStrategy::with_times(2)` waits for the second "ready" of the Postgres
  image, and a struct that owns the container keeps the database alive for exactly one test.

### TDD

- Tests for a repository should run against the real database. A mock can't tell you whether your
  SQL is valid, whether the constraints work or what the rows look like.
- Watch the infrastructure fail too. The first green test in this chapter needed a red one about
  *waiting*, and a test that passes "most of the time" is a broken test.
- Many of our reds came from PostgreSQL, not from Rust: a missing table, a missing row, a broken
  constraint, a syntax error. Real error messages tell you more than any assertion could.
- Let tests ask the awkward questions: a missing id, a duplicate title, an apostrophe in a name, no
  copies left, two members at once. Each one found a real bug or a missing rule.
- Keep the layers apart. The repository holds SQL and data rules, and the service holds business
  rules and is tested against a fake. A contract running against both keeps the fake honest, and
  only one layer pays for Docker.
