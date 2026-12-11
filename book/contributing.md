# Contributing

Contributions are very welcome, big or small. Open an
[issue](https://github.com/raphaelbauer/learn-rust-with-tests/issues) or a pull request on the
[repository](https://github.com/raphaelbauer/learn-rust-with-tests), or send feedback by email to
[r@raphaelbauer.com](mailto:r@raphaelbauer.com).

For a small fix, such as a typo or an unclear sentence, you don't need to clone anything: use the
*Edit this page on GitHub* link at the bottom of the page (or the pencil icon at the top right). GitHub
opens the chapter's Markdown file in its editor and turns your change into a pull request.

## What we're looking for

- **Fixes.** A typo, a compiler message that has changed in a newer Rust, a step that didn't work
  for you, an explanation that left you confused. If you got stuck, others will too, so an issue
  describing where you got lost is a real contribution even without a fix.
- **Better explanations.** Clearer wording, a better example, a link to the right page of the
  standard library docs.
- **Chapters.** This book follows the curriculum of
  [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests): the same chapters, in the same
  order, with the same example programs. A new chapter should fit into that structure. If you'd like
  to write about something the Go book doesn't cover, open an issue first so we can talk about where
  it fits.
- **Showing off the tooling.** Chapters are a good place to show how Rust's tools help you write
  good software: Clippy, doc tests, proptest, criterion, insta and friends.

### Get feedback early

TDD is about small steps and fast feedback, and the same goes for contributions. Before you write a
whole chapter, open a draft pull request with the first test, the first bit of code and a few
paragraphs. It's much easier to agree on an approach at that point than after the twentieth
iteration.

## How the repository is laid out

```text
book.toml               mdBook configuration (the book's source is book/, output goes to book-out/)
book/SUMMARY.md         table of contents; it fixes the file name of every chapter
book/<chapter>.md       the text of each chapter
code/<chapter>/vN/      one Cargo crate per step of a chapter
Cargo.toml              the workspace: every crate under code/*/*, every external dependency
scripts/check-code-links.sh   checks that links from the book to code/ point at real folders
```

The detailed conventions, written for both humans and coding assistants, are in `.claude/CLAUDE.md`
at the root of the repository. This page summarises them.

## Writing a chapter

### The golden rule: your own words

The curriculum comes from Learn Go with Tests, which is MIT-licensed, but the **text of this book is
written from scratch**. Reuse the Go book's *structure*: which concept comes next, which test is
written, which refactoring happens, which example domain is used (Wallet, Dictionary, Countdown,
Roman numerals, the poker league, …). Don't copy, translate or closely paraphrase its sentences,
headings, jokes or summaries. If you catch yourself rewording a sentence from the Go chapter, stop
and explain the idea your own way, for Rust.

### Shape of a chapter

Start from the [Chapter Template](template.md). In short:

1. A title, a short introduction, and a link to the chapter's code, for example
   `**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/<chapter>)**`.
2. Small iterations, each using the TDD headings: *Write the test first*, *Try to run the test*,
   *Make it compile, then watch it fail*,
   *Write enough code to make it pass*, *Refactor*.
3. At the end of each iteration, a pointer to the crate with that state:
   `The code so far is in [vN](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/<chapter>/vN).`
4. A `## Wrapping up` section: what the reader learned, about Rust and about TDD.

The [Hello, World](hello-world.md) chapter is the reference for tone and depth.

### Style

- Talk to the reader ("you"), keep paragraphs short and explain *why*, not only *what*.
- Assume the reader is new to Rust. Introduce a concept when the code first needs it.
- Use a `> **Coming from Go:**` callout where a difference to Go is worth knowing, and only there.
- Use ```` ```rust ```` for Rust, ```` ```sh ```` for commands and ```` ```text ```` for output.
- Link to the official documentation (doc.rust-lang.org, docs.rs) when it helps.

### Compiler and test output must be real

Readers learn a lot from the compiler's messages, so never write them from memory. Put the failing
version of the code in a scratch crate outside the workspace, run `cargo test`, and paste the
relevant part of the output. Trimming noise is fine; inventing or "tidying up" messages isn't.

A scratch crate outside the workspace needs its own `[dependencies]` with explicit versions (copy
them from the root `Cargo.toml`) and an empty `[workspace]` table, so Cargo doesn't try to attach it
to this repository's workspace.

## Writing the code

Every step of a chapter is its own crate in `code/<chapter>/vN/`, holding the **passing** state at
the end of that step. The package is called `<chapter>-vN`:

```toml
[package]
name = "hello-world-v3"
edition.workspace = true
version.workspace = true
publish.workspace = true

[dependencies]
# only crates from [workspace.dependencies], e.g.
# tokio = { workspace = true }

[lints]
workspace = true
```

- Every folder directly under `code/<chapter>/` must be a complete crate, because the workspace
  picks them all up with a glob. A half-created folder breaks the build for everyone, so create the
  `Cargo.toml` and the `src/` file together.
- Library code goes in `src/lib.rs`, with unit tests in a `#[cfg(test)] mod tests` at the bottom.
  Add `src/main.rs` only when the chapter really runs a program. Black-box tests go in `tests/`.
- Package names are unique across the workspace. Don't set `[lib] name`; the library is called after
  the package (`hello_world_v3`). Give extra binaries unique names with `[[bin]]`.
- Only use crates declared in the root `Cargo.toml`. If a chapter genuinely needs another one, raise
  it in your pull request rather than adding it on the side.
- Code is formatted with `cargo fmt` and passes `cargo clippy --all-targets -- -D warnings`.
- No `unwrap()` or `expect()` in library code. In tests and in `main` they're fine.
- Keep the code simple and layered, with traits for dependency injection.
- Tests that need setup use `// given`, `// when`, `// then` comments. Assertion helpers get
  `#[track_caller]`. Test names describe behaviour: `fn says_hello_to_people()`.
- Tests that need Docker are marked `#[ignore = "needs Docker"]`, so `cargo test` works without it.

## Before you open a pull request

Run the same checks as CI from the root of the repository:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
mdbook build
./scripts/check-code-links.sh
```

While you work on a chapter, it's quicker to check only your own crates by passing them with `-p`,
for example `cargo test -p hello-world-v1 -p hello-world-v2`.

Code links point at GitHub, because the online book contains only the chapters: a relative link such as
`(../code/hello-world)` works on GitHub but is broken on the website. `check-code-links.sh` fails on such
relative links, and on links to code folders that don't exist. That catches the classic mistake of
linking to `v4` when the chapter only has three steps.

Thank you for helping to make the book better!
