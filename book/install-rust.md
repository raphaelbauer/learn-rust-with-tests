# Install Rust

Before we write a test, let's get a working toolchain and an editor that understands Rust.

## rustup

Rust is installed and updated with **rustup**, the official toolchain manager. It installs the
compiler (`rustc`), the build tool (`cargo`) and the standard library, and it lets you switch between
versions.

On macOS, Linux or WSL:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs).

With Homebrew on macOS you can also run `brew install rustup` followed by `rustup default stable`.
Homebrew doesn't link rustup into your `PATH`, so add `$(brew --prefix rustup)/bin` yourself.

Check that it worked:

```sh
rustc --version
cargo --version
```

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

Any recent stable version will do. The code in this book uses the **2024 edition** of Rust, which
needs Rust 1.85 or newer. Run `rustup update` from time to time to get the latest stable release.
A new one comes out every six weeks.

## Cargo

You'll spend most of your time with `cargo`. The commands you'll use constantly:

| Command | What it does |
|---|---|
| `cargo new <name>` | Create a new binary project (`--lib` for a library) |
| `cargo build` | Compile the project |
| `cargo run` | Compile and run the binary |
| `cargo test` | Compile and run all tests |
| `cargo test <filter>` | Run only tests whose name contains `<filter>` |
| `cargo check` | Type-check without producing a binary (fast!) |
| `cargo doc --open` | Build and open documentation for your code and its dependencies |
| `cargo add <crate>` | Add a dependency to `Cargo.toml` |

> **Coming from Go:** `cargo` covers what `go build`, `go run`, `go test`, `go mod` and `go doc` do,
> all in one tool. A Rust *crate* is roughly a Go *module*, and *packages* in Cargo can hold a library
> plus several binaries.

## Formatting and linting

Two tools ship with rustup and you should use them from day one:

```sh
rustup component add rustfmt clippy
```

- `cargo fmt` formats your code to the community standard. Like `gofmt`, it ends style debates.
  Set up your editor to run it on save.
- `cargo clippy` is a linter with hundreds of checks. It catches bugs and suggests more idiomatic
  code. It's a good teacher: when it complains, read the explanation it links to.

All code in this book passes `cargo fmt --check` and `cargo clippy -- -D warnings`.

## Editor

Install **rust-analyzer**, the official language server. It gives any editor completion,
inline type hints, go-to-definition, refactorings and errors as you type.

- **VS Code**: install the *rust-analyzer* extension.
- **RustRover** (JetBrains): Rust support is built in.
- **Neovim, Helix, Zed, Emacs**: all support rust-analyzer as a language server.

Inline type hints are especially useful while learning: Rust infers a lot of types, and seeing them
helps you understand what the compiler sees.

## Debugging

`dbg!(expression)` prints the file, line, expression and its value to stderr, then returns the value,
so you can wrap almost anything in it. For a real debugger, VS Code with the *CodeLLDB* extension
works well with Rust.

## A faster feedback loop (optional)

[bacon](https://dystroy.org/bacon/) re-runs `cargo check` or `cargo test` every time you save:

```sh
cargo install bacon
bacon test
```

## Wrapping up

You should now have:

- `rustc` and `cargo` installed and on your `PATH`
- `rustfmt` and `clippy` available
- an editor running rust-analyzer

On to [Hello, World](hello-world.md).
