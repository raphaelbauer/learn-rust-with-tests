# Learn Rust with Tests

Learn Rust by writing tests first.

This book teaches you Rust one small test at a time. Each chapter introduces a language feature or a
library *because a test needs it*, then uses the red/green/refactor loop to build something real with
it. You'll leave with a working knowledge of Rust and a habit of test-driven development (TDD).

## Where this book comes from

This is a port of the curriculum of [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests)
by Chris James and contributors. That book has helped a lot of people learn a language and TDD at the
same time, and its order of topics works very well. So this book follows the same chapters, the same
example programs and the same rhythm, rewritten for Rust.

It differs where Rust needs something different:

| Go book | This book | Why |
|---|---|---|
| Pointers & errors | Ownership, borrowing & errors | Rust manages memory through ownership, not a garbage collector |
| Interfaces | Traits | Rust's way of describing shared behaviour |
| Goroutines, channels, `select` | Threads, channels, then `async`/`tokio::select!` | Async Rust needs a runtime, so we use tokio |
| `net/http` | axum + tokio | Rust's standard library has no HTTP server or client |
| `encoding/json` | serde + serde_json | No JSON in the standard library |
| `testing/quick` | proptest | Property-based testing lives in crates |
| Reflection | Traits + macros | Rust has no runtime reflection, so the problem is solved at compile time |
| `testing/synctest` | tokio's paused clock | The same idea: virtual time in tests |
| *(not in the Go book)* | PostgreSQL with sqlx | An extra chapter at the end of the poker app: the league moves into a real database |

## Who this is for

- People who are curious about Rust
- People who know some Rust but want to understand testing and TDD better
- Go programmers who want to see how the same ideas look in Rust (watch for the **Coming from Go**
  notes)

You should know how to use a terminal and have written *some* code before. No Rust experience needed.

## How to use this book

Each chapter has its code in the `code/` folder of the repository, one Cargo
crate per step (`code/hello-world/v1`, `v2`, …). Those crates hold the *passing* state at the end of
each step and are tested in CI, so you can always compare your work against something that compiles.

The best way to learn is to type the code yourself, run the tests, see them fail and make them pass.
Don't copy and paste. The compiler errors you hit along the way are part of the lesson.

Start with [Install Rust](install-rust.md).
