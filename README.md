# Learn Rust with Tests

Learn Rust by writing tests first.

**Read the book online: https://raphaelbauer.github.io/learn-rust-with-tests/**

This repository contains a book, written in Markdown and built with [mdBook](https://rust-lang.github.io/mdBook/),
plus all of the code that goes with it. Every chapter introduces a Rust feature or library *because a test needs it*,
then uses the red → green → refactor loop to build something with it.

The curriculum is a port of the excellent
[Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests) by Chris James and contributors (MIT licensed):
the same chapters in the same order, the same example programs and the same TDD rhythm. The text is newly
written for Rust. It differs from the Go book only where Rust needs it:

| Go book | Learn Rust with Tests |
|---|---|
| Pointers & errors | **Ownership, borrowing & errors**: the main memory chapter |
| Interfaces | Traits |
| Goroutines, channels, `select` | `std::thread`, `mpsc`, then `async` + `tokio::select!` |
| `context.Context` | dropping futures + `tokio_util::sync::CancellationToken` |
| Reflection | Rust has none at runtime: traits, blanket impls and `macro_rules!` instead |
| `testing/quick` | [proptest](https://docs.rs/proptest) |
| Example functions | doc tests |
| `go test -bench` | [criterion](https://docs.rs/criterion) |
| `html/template` + approval tests | [askama](https://docs.rs/askama) + [insta](https://docs.rs/insta) snapshots |
| `net/http`, `httptest` | [axum](https://docs.rs/axum) + tokio, testing routers with `tower::ServiceExt::oneshot` |
| `encoding/json`, `encoding/xml` | [serde](https://serde.rs) + serde_json / quick-xml |
| `testing/synctest` | tokio's paused clock (`#[tokio::test(start_paused = true)]`) |
| gorilla/websocket | axum `ws` + [tokio-tungstenite](https://docs.rs/tokio-tungstenite) |
| *(no chapter)* | **PostgreSQL with [sqlx](https://docs.rs/sqlx)**: the poker app's league moves into a real database, with plain SQL tested against Postgres via testcontainers |

## Table of contents

See [`book/SUMMARY.md`](book/SUMMARY.md). In short:

- **Rust fundamentals**: Install Rust, Hello World, Integers, Iteration, Arrays and slices, Structs/methods/traits,
  Ownership/borrowing/errors, Maps, Dependency injection, Mocking, Concurrency, Select, Reflection, Sync,
  Context, Property-based tests, Maths, Reading files, Templating, Generics, Revisiting arrays with generics
- **Testing fundamentals**: Acceptance tests, Scaling acceptance tests, Working without mocks, Refactoring checklist
- **Build an application**: a poker league app with an HTTP server, JSON, file storage, a CLI, timers, WebSockets
  and finally PostgreSQL with sqlx *(not in the Go book)*
- **Questions and answers**: OS exec, Error types, Context-aware reader, Revisiting HTTP handlers
- **Meta**: Why unit tests, Anti-patterns, Contributing, Chapter template

## Reading the book

The easiest way is online at https://raphaelbauer.github.io/learn-rust-with-tests/.

The chapters are plain Markdown in [`book/`](book/) and read fine on GitHub too. To build the HTML version yourself:

```sh
cargo install mdbook
mdbook serve --open     # live-reloading book at http://localhost:3000
mdbook build            # static HTML in book-out/
```

### Publishing the book

CI publishes the book to https://raphaelbauer.github.io/learn-rust-with-tests/ on every push to `main`,
after the code tests and the book build pass (the `deploy` job in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml)).

In a fork, set it up once: open **Settings → Pages**, set **Source** to **GitHub Actions** and push to
`main`. The book then appears at `https://<user>.github.io/<repository>/`.

Pull requests build and check the book but never publish it. With a custom domain, change
`MDBOOK_OUTPUT__HTML__SITE_URL` in the workflow to `/`.

## Running the code

You need Rust 1.85 or newer (2024 edition). See the [Install Rust](book/install-rust.md) chapter.

All code lives in **one Cargo workspace**. Each step of each chapter is its own small crate, holding the
*passing* state at the end of that step:

```text
code/
├── hello-world/
│   ├── v1/        # package "hello-world-v1"
│   ├── v2/
│   └── …
├── arrays/
└── …
```

```sh
cargo test -p hello-world-v3            # tests of one step
cargo run  -p hello-world-v8            # run a step that has a binary
cargo test --workspace                  # everything (Docker-backed tests are skipped)
./scripts/docker-tests.sh              # the Docker-backed acceptance tests (needs a running Docker daemon)
cargo bench -p iteration-v3             # criterion benchmarks
cargo llvm-cov --workspace --summary-only   # coverage (cargo install cargo-llvm-cov)
```

All external crates are declared once in the root [`Cargo.toml`](Cargo.toml) under `[workspace.dependencies]`.
Chapter crates opt in with `crate = { workspace = true }`.

### Homebrew users

`brew install rustup` installs rustup as *keg-only*, so it is not on your `PATH` by default. Add this to your
shell profile, then run `rustup default stable`:

```sh
export PATH="$(brew --prefix rustup)/bin:$HOME/.cargo/bin:$PATH"
```

## Quality checks

The same checks run in CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)):

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
mdbook build
./scripts/check-code-links.sh           # every code link in the book points to a real crate on GitHub
```

## Contributing

Found a bug or have feedback? Open an [issue](https://github.com/raphaelbauer/learn-rust-with-tests/issues)
or write to [r@raphaelbauer.com](mailto:r@raphaelbauer.com). Every page of the online book has an
*Edit this page on GitHub* link that opens its Markdown source in GitHub's editor, so a small fix is a
quick pull request.

See [Contributing](book/contributing.md) and the [chapter template](book/template.md). The conventions
for chapters and code are in [`.claude/CLAUDE.md`](.claude/CLAUDE.md).

## Acknowledgements

The structure, chapter topics and example programs follow
[Learn Go with Tests](https://github.com/quii/learn-go-with-tests) by Chris James and its contributors,
published under the MIT license. If you write Go, or want to compare the two languages chapter by chapter,
read the original. It's wonderful. If this book helps you, please consider
[buying Chris a coffee](https://www.buymeacoffee.com/quii).

Ferris the crab (on the introduction page and as the favicon) was created by Karen Rustad Tölva and dedicated
to the public domain ([rustacean.net](https://rustacean.net/)). The image files come from
[rust-community/resources](https://github.com/rust-community/resources) (MIT). See
[book/images/LICENSE-ferris.txt](book/images/LICENSE-ferris.txt).

## License

[MIT](LICENSE), for both the book text and the code. *Learn Go with Tests* is MIT licensed as well.
