# Learn Rust with Tests: project guide

A book that teaches Rust through test-driven development. It follows the **curriculum** of
[Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests) (Chris James, MIT): the same
chapters, the same order, the same example programs and the same TDD rhythm. It changes things only
where Rust needs it (ownership instead of pointers, traits instead of interfaces, crates for
HTTP/JSON/property tests, no runtime reflection, …).

## Golden rule for prose
All text is **written fresh, in our own words**. Never copy, translate or closely paraphrase
sentences from the Go book. Reuse its *structure*, *chapter topics* and *example domains*
(Wallet, Dictionary, Countdown, Racer, Roman numerals, SVG clock, poker league, …) and nothing more.

## Toolchain
Rust comes from Homebrew's keg-only rustup, so put it on PATH in every shell command:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
```

Installed: stable Rust (1.100), clippy, rustfmt, llvm-tools, mdbook, cargo-llvm-cov.

## Layout
```
book.toml               mdBook config (src = "book", output in book-out/)
book/SUMMARY.md         table of contents: one .md per chapter, file names are fixed there
book/<chapter>.md       chapter text
book/images/            images for the book (Ferris; credits and license in LICENSE-ferris.txt)
theme/                  mdBook theme overrides: favicon.svg/favicon.png (Ferris) and edit-link.js
                        (adds "Edit this page on GitHub" + feedback email to every page; uses
                        edit-url-template from book.toml). head.hbs goes into every page's <head> (Privatracker
                        page-view script). Don't override index.hbs: it ties us to one mdBook version.
code/<chapter>/vN/      one crate per step of a chapter, package name "<chapter>-vN"
Cargo.toml              workspace: members = ["code/*/*"], every external crate in [workspace.dependencies]
scripts/check-code-links.sh   verifies the book's links to code/ (GitHub URLs, never relative)
```

Every folder directly under `code/<chapter>/` **must** be a crate (because of the glob).

### A chapter crate
```toml
[package]
name = "hello-world-v3"
edition.workspace = true
version.workspace = true
publish.workspace = true

[dependencies]
# tokio = { workspace = true }   # only crates from [workspace.dependencies]

[lints]
workspace = true
```
- Library code goes in `src/lib.rs`, unit tests in `#[cfg(test)] mod tests { use super::*; … }` in the same file.
- Add `src/main.rs` (or `src/bin/<name>.rs`) only when the chapter actually runs a program.
- **Names must be unique across the workspace.** Cargo warns about "output filename collision"
  otherwise. Don't set `[lib] name`: the library is named after the package (`hello_world_v3`),
  so a binary or test in that crate imports it with `use hello_world_v3::…`. The Go book's import
  paths end in `/v3` the same way. Say once in the chapter that in a real project the crate would
  just be `poker`, `clockface`, etc. `src/main.rs` is fine because its binary is named after the
  package. For more binaries, declare them with unique names:
  ```toml
  [[bin]]
  name = "command-line-v3-cli"
  path = "src/bin/cli.rs"
  ```
- Black-box/acceptance tests go in `tests/`.
- Benchmarks: `benches/<name>.rs` + `[[bench]] name = "<name>" harness = false` + `criterion` dev-dependency.
- Tests that need Docker are marked `#[ignore = "needs Docker"]` and run via `scripts/docker-tests.sh`.
  Don't run `cargo test --workspace -- --ignored`: some chapters (Maths) keep deliberately
  unfinished "work in progress" tests ignored.
- Never add a dependency to the root `Cargo.toml` from a chapter. If something is truly missing, note it in your report.

## Chapter structure (mirror the Go book's rhythm)
Each chapter starts with a short intro and a line linking to its code:

```markdown
**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world)**
```

Then it moves in small iterations. Each iteration uses these headings (`##` or `###`, whichever fits):

1. `Write the test first`
2. `Try to run the test`: show the **real** compiler or test output.
3. `Make it compile, then watch it fail`
4. `Write enough code to make it pass`
5. `Refactor`

At the end of an iteration, point to the crate that holds that state, e.g.
`The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v3).`

Finish with `## Wrapping up`: what we learned, in Rust terms and TDD terms.

### Writing style
- Friendly, direct, second person ("you"), short paragraphs. Explain *why*, not just *what*.
- The reader is new to Rust. They may know some Go, but don't assume it. Use
  `> **Coming from Go:** …` callouts only where the difference matters.
- Introduce a concept when the code needs it. Ownership and borrowing appear wherever they come up
  naturally, and the main explanation is in the "Ownership, borrowing & errors" chapter.
- Fences: ```` ```rust ```` for Rust, ```` ```sh ```` for commands you type, ```` ```text ```` for output.
- **Compiler and test output must be real.** Write the failing code in a scratch copy, run
  `cargo test`, and paste the relevant part, trimmed (drop noisy lines, keep the `error[E…]` and
  the arrows). Never invent output.
- Link to the official docs (doc.rust-lang.org/std, docs.rs) when it helps.
- Cover the same ground as the matching Go chapter (same steps and the same tests) unless
  Rust makes a step meaningless. In that case, say briefly why and show the Rust way.

### Code style
- Edition 2024, `cargo fmt` clean, `cargo clippy --all-targets -- -D warnings` clean.
- No `unwrap()`/`expect()` in library code. They're fine in tests and `main` with a reason.
- Prefer std. Use only the crates listed in the root `Cargo.toml`.
- Keep the code simple enough for a beginner, and layered, using traits for dependency injection.
- Tests with setup use `// given`, `// when`, `// then` comments. One-line asserts don't need them.
- Assertion helpers are annotated `#[track_caller]`, the Rust counterpart of Go's `t.Helper()`.
- Test names describe behaviour: `fn says_hello_to_people()`.

## Verifying your work
```sh
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
cargo test   -p hello-world-v1 -p hello-world-v2          # your crates
cargo clippy -p hello-world-v1 --all-targets -- -D warnings
cargo fmt --all --check
mdbook build && ./scripts/check-code-links.sh
```
When several people or agents build at the same time, give each one its own `CARGO_TARGET_DIR`
to avoid waiting on the build-directory lock.

## Learnings
- Originality check: `scripts/` has no copy of the Go book. Compare chapters against the original
  with an 8-word-shingle overlap script (prose only, code blocks stripped). Anything beyond the generic
  TDD headings ("Write the test first", "Write enough code to make it pass") gets rewritten.
- criterion 0.8 deprecates `criterion::black_box`: use `std::hint::black_box`. `cargo bench` also
  runs unit tests and reports them as ignored. Bench targets with the same name in different crates
  share `target/criterion/<name>`, so later runs compare against earlier versions.
- Clippy's `float_cmp` is not in `clippy::all`, so `assert_eq!` on `f64` passes `-D warnings`.
- `.map(sum)` fails when items are `&Vec<i32>` and `sum` takes `&[i32]`. Use `|n| sum(n)`.
- `cargo llvm-cov` prints absolute paths and counts test functions in its numbers.
- Doc-test panic locations point to a generated temp file. The test name (`src/lib.rs - add (line 5)`)
  is what identifies it.
- A half-written crate elsewhere in the workspace can break `cargo fmt -p …`. Retry when it's fixed.
- `writeln!(w, "{i}")` issues two `write` calls ("3" and "\n"). A spy that records every `write`
  sees doubled entries. Record a run of writes as one operation.
- With the default `'static` bound, a `Box<dyn FnMut>` stored in a struct can't hold a closure that
  borrows a test spy. Make the struct generic (`ConfigurableSleeper<F: FnMut(Duration)>`).
- In zsh, a variable holding several `-p` flags isn't split into words. Use a bash array or write
  the flags out.
- Ignoring the byte count returned by `read` is a hard clippy error (`unused_io_amount`). Use `&buf[..n]`.
- `read_to_string` retries `ErrorKind::Interrupted` forever. Don't use that kind to signal cancellation.
- A scratch crate outside the workspace needs an empty `[workspace]` table in its `Cargo.toml`.
- Read axum response bodies with `axum::body::to_bytes(body, usize::MAX)`.
- `reqwest::get("not a url")` fails without touching the network, so it's a reliable fetch error for tests.
- Async fns in traits still aren't dyn-compatible. Keep traits that go behind `Arc<dyn …>` sync.
- A half-created `code/<chapter>/vN` (a `Cargo.toml` without `src/`) breaks every workspace command.
  Create `src/` first.
- `async fn` in a public trait triggers the `async_fn_in_trait` lint, and generic axum handlers then
  fail with an opaque `Handler<_, _>` error. Declare `fn …(&self) -> impl Future<Output = T> + Send;`
  in the trait and implement it with `async fn`. `Future` is in the 2024 prelude.
- tokio-util 0.7.20's `CancellationToken` has `drop_guard()`, `run_until_cancelled` and `cancelled_owned()`.
- Edition 2024 closures capture disjoint fields and places precisely, so `scope.spawn(|| f(url))`
  with `url: &String` compiles without `move`.
- **Disk space:** each agent's own target dir grows to 1–3 GB. To save space, build with
  `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` and delete scratch targets.
- askama 0.16:
  - It escapes `<` as `&#60;` and `'` as `&#39;`, and trims one trailing newline from template files.
  - It doesn't URL-encode inside `href`.
  - Custom filters use `#[askama::filter_fn]` in `mod filters`, with an extra `_: &dyn askama::Values` parameter.
  - `write_into` needs `use askama::Template`.
- insta 1.49 without cargo-insta writes `.snap.new` files that carry an `assertion_line` field.
  `INSTA_UPDATE=always` writes clean `.snap` files.
- `#[derive(Default)]` on a generic struct adds a `T: Default` bound. Write `impl<T> Default` by hand.
- Clippy flags hand-written find loops (`manual_find`) and a no-argument `new` without `Default`
  (`new_without_default`).
- **Stale test binaries:** a scratch copy of a crate at the same relative path, built into the same
  `CARGO_TARGET_DIR`, gets the same artifact hash, so the real crate may then run an old binary.
  Use a separate target dir for scratch work, or `cargo clean -p <crate>`.
- `#[track_caller]` does nothing on an `async fn`.
- reqwest's `.query()` needs the `query` feature, which isn't enabled. Use `Url::parse_with_params`.
- tonic codegen: in `build.rs`, call `protoc_executable(protoc_bin_vendored::protoc_bin_path()?)`
  rather than setting the `PROTOC` env var (`set_var` is unsafe and the workspace forbids unsafe code).
- Docker images for chapter crates are built from the **workspace root** as context, because the
  crates use workspace dependencies. Docker tests are `#[ignore = "needs Docker"]`.
- Struct fields holding `Option<fn(..) -> Result<.., Box<dyn Error..>>>` trip clippy's
  `type_complexity`. Add type aliases.
- tokio's paused clock:
  - It needs `test-util` and the current-thread runtime.
  - `advance` moves time and then yields once.
  - Auto-advance happens only when every task is idle.
  - `timeout` under a paused clock fires immediately when nothing else is runnable.
- `sleep(after)` inside a spawned task starts counting when the task first runs. For precise
  deadlines, compute `Instant::now() + after` before spawning and use `sleep_until`.
- Integration tests in `tests/` can't see `#[cfg(test)]` modules. Shared test doubles that `tests/`
  needs live in a `pub mod testing`.
- Cargo builds the crate's bins when running its integration tests, so `main` must compile at every step.
- tungstenite's `Error` isn't `PartialEq`. A server dropping the socket shows up on the client as
  `Protocol(ResetWithoutClosingHandshake)`.
- `cargo bench -p X -- --quick` fails, because the flag also reaches the libtest harness of the unit
  tests. Target the criterion bench: `cargo bench -p iteration-v3 --bench repeat -- --quick`.
- Last full verification (2026-12-10): 165 crates; fmt and clippy clean; 741 tests pass; the 7 Docker
  tests pass via `scripts/docker-tests.sh`; line coverage is 92.7% (`cargo llvm-cov`).
- **Postgres in testcontainers:** the image logs "database system is ready to accept connections" twice. The first comes from a
  temporary init server (Unix socket only, on stdout), the second from the real one (on stderr). Wait with
  `LogWaitStrategy::stdout_or_stderr("database system is ready to accept connections").with_times(2)`.
  Waiting once on stdout gives `ConnectionReset`.
- sqlx 0.9: `query*` and `raw_sql` take `impl SqlSafeStr`, which only `&'static str` (so `include_str!` works) and
  `AssertSqlSafe(..)` implement. A `format!` string is refused at compile time.
- sqlx transactions: write `&mut *tx` (not `&mut tx`). `commit` takes `self`, and dropping a transaction rolls it back.
- Postgres has no unsigned integers, so sqlx refuses `u32`. `SELECT 1 + 1` is `INT4` and decodes as `i32`, not `i64`.
- Map constraint violations by **constraint name** (`db_err.constraint()`), not just `is_unique_violation()`, when a
  table has several unique constraints.
- A `[dependencies]` entry used only in `#[cfg(test)]` code triggers `cargo::unused_dependencies`. Make it a dev-dependency.
- `std::assert_matches` isn't stable on 1.100. Use `assert!(matches!(x, …), "got {x:?}")`.
- **Book deployment:** the `deploy` job in `ci.yml` publishes `book-out/` to GitHub Pages on pushes to `main`. CI
  downloads the prebuilt mdBook binary pinned by `MDBOOK_VERSION`; bump it together with the local mdbook.
  mdBook reads config overrides from env vars (`MDBOOK_OUTPUT__HTML__SITE_URL` sets `output.html.site-url`, which
  the 404 page needs). Keep `site-url` out of `book.toml` so `mdbook serve` keeps working at `/`.
- GitHub Actions warns about actions that still run on Node.js 20. checkout@v7, upload-pages-artifact@v5,
  deploy-pages@v5 and rust-cache@v2 (≥ 2.8) run on Node 24. Check `runs.using` in an action's `action.yml`.
- The website holds only `book/`, so links from chapters to `code/` must be absolute GitHub URLs
  (`https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/...`). Relative `../code/` links work on
  GitHub but 404 online. `check-code-links.sh` rejects them.
- **Concurrency tests against a sqlx pool** can pass by accident: the pool opens connections lazily, so the first query
  finishes before the others connect. Open them all first (`pool.acquire()` up to `get_max_connections()`).
- Under Postgres' default READ COMMITTED, a read-then-insert inside a transaction still races (duplicate key). Use an
  upsert (`INSERT … ON CONFLICT … DO UPDATE`).
- `#[derive(Clone)]` on generic axum state adds `S: Clone`. Without `'static` on the store trait, axum reports this as
  an opaque `Handler<_, _>` error. Implement `Clone` by hand, and put `'static` on the trait.
- Every file in `tests/` compiles its own copy of `tests/common`, so a helper field one file never reads is `dead_code`.
- tokio implements `AsyncBufRead` for `std::io::Cursor`, so `Cursor`-based CLI test helpers survive a switch to async input.
- sqlx's default `acquire_timeout` is 30 s: with the database down, a request fails (`PoolTimedOut`) only after 30 s.
  `sqlx::Error::PoolTimedOut` is easy to construct for a failing test double.
- Don't pipe `cargo test` into `head`: SIGPIPE kills the run and leaves testcontainers running until ryuk removes them.
