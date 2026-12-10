# Integers

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/integers)**

Time to do some arithmetic. In this chapter we write a function that adds two numbers. The function
itself is trivial, which leaves room for three new things: **library crates**, Rust's **integer
types**, and **documentation that is tested** along with the rest of your code.

## A library crate

In the last chapter we built a program: a crate with a `main` function that you run. Most code you
write won't be a program, though. It will be a **library**, a crate that other code calls into.
Cargo makes one when you pass `--lib`:

```sh
cargo new --lib integers
cd integers
```

```text
integers
├── Cargo.toml
└── src
    └── lib.rs
```

The difference is in the file under `src/`:

- `src/main.rs` makes a **binary crate**. It compiles to an executable that starts at `fn main()`.
- `src/lib.rs` makes a **library crate**. There's no `main`. Its `pub` items are what other crates can
  use.

A package can have both: a library with all the logic plus a thin `main.rs` that calls it. You'll see
that arrangement when we build an application later in the book.

Open `src/lib.rs` and you'll find Cargo already wrote an `add` function and a test for it. Cute, but
we want to build it ourselves, test first. Delete everything in the file.

## Write the test first

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        let sum = add(2, 2);
        let expected = 4;

        assert_eq!(sum, expected);
    }
}
```

## Try to run the test

```sh
cargo test
```

```text
error[E0425]: cannot find function `add` in this scope
 --> src/lib.rs:7:19
  |
7 |         let sum = add(2, 2);
  |                   ^^^ not found in this scope
  |
help: use the `.` operator to call the method `Add::add` on `{integer}`
  |
7 -         let sum = add(2, 2);
7 +         let sum = 2.add(2);
  |
```

The compiler can't find `add`, which is what we expected. The `help:` is an interesting guess: every
`+` in Rust is really a call to a method named `add` (from the `std::ops::Add` trait), so the
compiler offers that one. It's not what we're after. We want our own function.

## Make it compile, then watch it fail

Add just enough to compile, and nothing more:

```rust
pub fn add(x: i32, y: i32) -> i32 {
    0
}
```

`pub` makes the function public, so code outside the crate can call it. In a library that matters:
anything that isn't `pub` is invisible to its users.

`i32` is a 32-bit signed integer. Every parameter gets its own type annotation, even when two
neighbours share a type.

> **Coming from Go:** there's no `(x, y int)` shorthand. You write `x: i32, y: i32`.

```text
warning: unused variable: `x`
 --> src/lib.rs:1:12
  |
1 | pub fn add(x: i32, y: i32) -> i32 {
  |            ^ help: if this is intentional, prefix it with an underscore: `_x`

warning: unused variable: `y`
 --> src/lib.rs:1:20
  |
1 | pub fn add(x: i32, y: i32) -> i32 {
  |                    ^ help: if this is intentional, prefix it with an underscore: `_y`

running 1 test
test tests::adds_two_numbers ... FAILED

---- tests::adds_two_numbers stdout ----

thread 'tests::adds_two_numbers' panicked at src/lib.rs:14:9:
assertion `left == right` failed
  left: 0
 right: 4
```

It compiles, it fails, and the message says exactly why. That's the red we want.

### Integer types

Rust doesn't have one general "int". It has a family, and the name tells you the size and whether
negative numbers are allowed:

| Signed | Unsigned | Size |
|--------|----------|------|
| `i8`   | `u8`     | 8 bits |
| `i16`  | `u16`    | 16 bits |
| `i32`  | `u32`    | 32 bits |
| `i64`  | `u64`    | 64 bits |
| `i128` | `u128`   | 128 bits |
| `isize`| `usize`  | the size of a pointer on your machine (64 bits on most) |

A few rules of thumb:

- When nothing else decides, Rust picks `i32` for an integer literal. It's a sensible default, so
  that's what `add` uses.
- `usize` is the type for lengths and positions in a collection. You'll meet it in the next chapters
  whenever we count or index things.
- Rust never converts between integer types behind your back. Adding an `i32` to an `i64` is a
  compile error until you convert one of them yourself, for example with `i64::from(x)`.

> **Coming from Go:** Go's `int` changes size with the platform. The closest Rust types are `isize`
> and `usize`, but plain number crunching usually uses a fixed size like `i32` or `i64`.

## Write enough code to make it pass

What's the least code that turns this test green? Honestly, this:

```rust
pub fn add(x: i32, y: i32) -> i32 {
    4
}
```

Green, and plainly wrong. A second test with other numbers would catch it, until the
implementation grew an `if` for that case too. Tests built from a handful of examples can always
be dodged like this. Later in the book, in the chapter on property-based tests, you'll learn to state
rules like "`add(a, 0)` gives back `a`, for *every* `a`", which no hard-coded answer can satisfy.

For now, write the real thing:

```rust
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}
```

```text
running 1 test
test tests::adds_two_numbers ... ok
```

> **What about overflow?** An `i32` stops at about 2.1 billion. In a debug build (which is what
> `cargo test` uses) going past that panics with "attempt to add with overflow". In a release build
> it silently wraps around. If you need to handle overflow on purpose, look at
> [`checked_add`](https://doc.rust-lang.org/std/primitive.i32.html#method.checked_add) and its
> siblings.

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/integers/v1).

## Refactor

The code can't get much simpler. But code is read far more often than it's written, and a library
is mostly read by people who just want to call it. Let's make their job easier.

In the Hello World chapter you saw `///` doc comments. They attach documentation to the item that
follows, and they're written in Markdown:

```rust
/// Adds two integers and returns their sum.
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}
```

Run `cargo doc --open` and Cargo builds HTML documentation for your crate and opens it in your
browser. It looks just like the standard library's docs, because it's the same tool, `rustdoc`. If
you ever publish a crate to [crates.io](https://crates.io), [docs.rs](https://docs.rs) builds and
hosts those pages for you.

### Doc tests

Documentation goes stale. Someone renames a function or changes what it returns, and the example on
the wiki page quietly stops being true. Nobody notices, because nothing checks it.

Rust checks it. A code block inside a doc comment is a **doc test**: `cargo test` compiles it and
runs it. Let's add an example to `add`. By convention, examples go under an `# Examples` heading:

```rust
/// Adds two integers and returns their sum.
///
/// # Examples
///
/// ```
/// use integers::add;
///
/// let sum = add(1, 5);
/// assert_eq!(sum, 6);
/// ```
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}
```

Run the tests again:

```sh
cargo test
```

```text
     Running unittests src/lib.rs

running 1 test
test tests::adds_two_numbers ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests integers

running 1 test
test src/lib.rs - add (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

There are two runs now: our unit tests, then `Doc-tests integers`. The doc test is named after the
file, the item it documents and the line where the code block starts.

A few things are worth knowing about doc tests:

- **They see your crate from the outside**, the way a user would. Each one is compiled as a little
  program of its own that depends on your library, which is why the example starts with
  `use integers::add;`. Leave that line out and the doc test doesn't compile:

  ```text
  ---- src/lib.rs - add (line 5) stdout ----
  error[E0425]: cannot find function `add` in this scope
   --> src/lib.rs:6:11
    |
  6 | let sum = add(1, 5);
    |           ^^^ not found in this scope
  ```

  That's a feature: if your example compiles, you know users can write the same code. It also means
  doc tests can only use `pub` items.
- **They only exist for library crates.** Code blocks in the docs of a binary crate aren't run. One
  more reason to put your logic in a library.
- **A block with no language tag is treated as Rust.** You can also write ```` ```rust ````. If an
  example should be compiled but not run (say, it would talk to the network), mark it
  ```` ```no_run ````.

> **A note on crate names in this book.** The code for this book lives in one Cargo workspace, and
> each step of a chapter is a separate crate: `integers-v1`, `integers-v2`, and so on. Cargo turns
> the dashes into underscores for the crate name, so the doc test in the repository says
> `use integers_v2::add;`. In your own project the crate is simply called `integers`.

### Watch it fail

As with any test, make sure a doc test can fail before you trust it. Change the expected value to
`7` and run `cargo test` again:

```text
   Doc-tests integers

running 1 test
test src/lib.rs - add (line 5) ... FAILED

failures:

---- src/lib.rs - add (line 5) stdout ----
Test executable failed (exit status: 101).

stderr:

thread 'main' panicked at /var/folders/…/rustdoctestVdqmMH/doctest_bundle_2024.rs:9:1:
assertion `left == right` failed
  left: 6
 right: 7

failures:
    src/lib.rs - add (line 5)

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: doctest failed, to rerun pass `--doc`
```

The panic location points into a file that `rustdoc` generated, so it doesn't help much. The test
name does: `src/lib.rs - add (line 5)` takes you straight to the broken example. Put the `6` back.

To run only the doc tests, use `cargo test --doc`. Now run `cargo doc --open` again: the example
shows up on the page for `add`, and you know it works, because it ran with your tests.

> **Coming from Go:** doc tests do the job of Go's testable `Example` functions. Instead of
> comparing printed output with an `// Output:` comment, a doc test checks its result with
> `assert_eq!`, just like a unit test. A Go example without an output comment (compiled, never run)
> corresponds to a ```` ```no_run ```` block.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/integers/v2).

## Wrapping up

We added two numbers. Along the way we covered:

### Rust

- **Library crates** (`src/lib.rs`) hold code for others to call, while **binary crates**
  (`src/main.rs`) are programs that start at `main`. `cargo new --lib` makes a library.
- `pub` decides what users of the library can see.
- Rust has a whole family of **integer types**, from `i8` to `u128` plus `isize`/`usize`. `i32` is the
  default, `usize` is for lengths and indexes, and conversions between them are always explicit.
- `///` **doc comments** are Markdown, rendered by `cargo doc`.
- **Doc tests** turn the examples in your docs into tests that run with `cargo test`, so your
  documentation can't drift away from your code.

### TDD

- More laps of the red, green, refactor loop. Even for a one-line function, seeing the test fail with
  `left: 0, right: 4` proves the test is wired up.
- The "minimal code" step can be gamed by returning a constant. That's a limit of example-based tests,
  and we'll get a stronger tool for it later.
- Refactoring isn't only about code. Making a function easy to understand and use, through names,
  types and checked examples, is part of the job too.
