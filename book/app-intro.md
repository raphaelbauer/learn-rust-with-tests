# Build an application

So far, every chapter has been a small, self-contained exercise. You've picked up most of the Rust
you need day to day, and the habit of letting a failing test lead the way.

This section is different: we build **one program** across several chapters. A group of friends
plays poker every week and wants to keep track of who wins. Their product owner keeps coming up with
new wishes, and each chapter picks up the code where the previous one stopped and adds the next
wish. As in a real project, today's design will have to stretch to fit tomorrow's request, and the
tests are what let us change it safely.

Along the way you'll meet the crates the Rust ecosystem reaches for when writing services:
[axum](https://docs.rs/axum) for HTTP, [serde](https://serde.rs) for JSON and
[tokio](https://tokio.rs) for anything to do with time and concurrency, and
[sqlx](https://docs.rs/sqlx) to keep the data in PostgreSQL. You'll also see how a Rust
project is organised once it has more than one program in it.

Each chapter's code lives in versioned crates, like `http-server-v3` or `io-v7`, so that you can
compare any two steps. In a real project there would be just one crate, and we'd call it `poker`.

- [HTTP server](http-server.md): answer HTTP requests with axum, and test the handlers without
  opening a port.
- [JSON, routing and embedding](json.md): return the league as JSON, and see why Rust prefers
  composition to Go-style embedding.
- [IO and sorting](io.md): keep the league in a file so it survives a restart, and sort it.
- [Command line & package structure](command-line.md): split the code into a library and two
  programs, and record wins from the terminal.
- [Time](time.md): schedule the blind alerts for a game of poker with tokio.
- [Revisiting time with a paused clock](time-paused-clock.md): test code that waits for minutes, in
  a few milliseconds and without flaky sleeps.
- [WebSockets](websockets.md): run a game from the browser, with alerts pushed over a WebSocket.
- [PostgreSQL with sqlx](sql.md): move the league from its JSON file into a real database. The Go
  book has no chapter like this one.

By the end you'll have grown a small but real application one test at a time, and you'll have a
feel for how Rust's types and tests work together when the requirements keep changing.
