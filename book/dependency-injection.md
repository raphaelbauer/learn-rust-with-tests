# Dependency Injection

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/dependency-injection)**

This chapter needs traits, so make sure you've read [Structs, methods & traits](structs-methods-and-traits.md).

"Dependency injection" sounds like something that needs a framework, a container and a lot of
configuration. It doesn't. It means that a function gets the things it depends on **passed in**,
instead of reaching out and grabbing them itself. That small change has big effects:

- you don't need any framework or library for it
- your design stays simple
- your code becomes easy to test
- your functions become useful in more places than you first planned

We'll see all four in a tiny example: greeting someone, just like in the
[Hello, World](hello-world.md) chapter, except that this time we want to test the actual printing.

## Printing is a side effect

Here's the obvious way to write it:

```rust
pub fn greet(name: &str) {
    print!("Hello, {name}");
}
```

How do we test that? `print!` writes to the terminal, the program's **standard output**, and the
test has no way to see what was written there. What we need is a way to tell `greet` *where* to
write. Then the program can say "the terminal" and the test can say "this buffer I'm holding".

`greet` doesn't care *where* the greeting goes. It only needs something it can write bytes to. Rust
already has a name for "something you can write bytes to": the
[`std::io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html) trait. Its core looks like
this:

```rust
pub trait Write {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    fn flush(&mut self) -> io::Result<()>;

    // ...plus provided methods such as write_all and write_fmt
}
```

A type implements two methods, `write` and `flush`, and gets the rest for free. Lots of types in
the standard library implement `Write`: `Stdout` (the terminal), `Stderr`, `File`, `TcpStream`, and
`Vec<u8>`, which simply appends the bytes to itself.

`print!` writes formatted text to `Stdout` through this trait. Its sibling **`write!`** takes the
destination as its first argument and works with any `Write`. That's the hook we need.

## Write the test first

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn greets_a_person() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();

        // when
        greet(&mut buffer, "Chris");

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "Hello, Chris");
        Ok(())
    }
}
```

A `Vec<u8>` is our stand-in for the terminal. `greet` gets to borrow it mutably, writes into it,
and afterwards we look at what arrived.

Writers deal in bytes, not text. `String::from_utf8` turns the bytes back into a `String`. That can
fail if the bytes aren't valid UTF-8 text, so it returns a `Result`.

That's why this test returns a `Result` too. A test that returns `Err` fails, just like a test that
panics. `Box<dyn Error>` can hold any type of error, so the `?` operator from the
[Ownership chapter](ownership-borrowing-and-errors.md) works on every fallible call in the test,
whatever its error type. That's shorter than an `.expect(…)` after each call.

## Try to run the test

```text
error[E0425]: cannot find function `greet` in this scope
  --> src/lib.rs:12:9
   |
12 |         greet(&mut buffer, "Chris");
   |         ^^^^^ not found in this scope
```

## Make it compile, then watch it fail

Listen to the compiler: `greet` takes a `&mut Vec<u8>` and a name. We'll keep printing for now.

```rust
pub fn greet(writer: &mut Vec<u8>, name: &str) {
    print!("Hello, {name}");
}
```

```text
---- tests::greets_a_person stdout ----
Hello, Chris
thread 'tests::greets_a_person' panicked at src/lib.rs:20:9:
assertion `left == right` failed
  left: ""
 right: "Hello, Chris"
```

The greeting *was* printed: `cargo test` captures what tests print and shows it when a test fails.
But it went to standard output, and our buffer stayed empty.

## Write enough code to make it pass

Send the greeting to the writer instead:

```rust
pub fn greet(writer: &mut Vec<u8>, name: &str) {
    write!(writer, "Hello, {name}");
}
```

```text
error[E0599]: cannot write into `&mut Vec<u8>`
 --> src/lib.rs:2:12
  |
2 |     write!(writer, "Hello, {name}");
  |            ^^^^^^
  |
note: must implement `io::Write`, `fmt::Write`, or have a `write_fmt` method
 --> src/lib.rs:2:12
  |
2 |     write!(writer, "Hello, {name}");
  |            ^^^^^^
  = help: items from traits can only be used if the trait is in scope
help: trait `Write` which provides `write_fmt` is implemented but not in scope; perhaps you want to import it
  |
1 + use std::io::Write;
  |
```

`write!` calls the `write_fmt` method, which belongs to the `Write` trait. `Vec<u8>` does implement
`Write`, but in Rust you can only call a trait's methods if the trait is **in scope**. This keeps
method names from different traits from clashing. The compiler knows which import is missing, so
add it:

```rust
use std::io::Write;

pub fn greet(writer: &mut Vec<u8>, name: &str) {
    write!(writer, "Hello, {name}");
}
```

```text
warning: unused `Result` that must be used
 --> src/lib.rs:4:5
  |
4 |     write!(writer, "Hello, {name}");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
```

The test passes, but there's a warning we already know. Writing can fail: a disk fills up, a
network connection drops, a pipe gets closed. `write!` returns an `io::Result<()>` to report that,
and `greet` is throwing it away. `greet` can't do anything sensible about a broken terminal, so it
should hand the result to its caller:

```rust
use std::io::{self, Write};

pub fn greet(writer: &mut Vec<u8>, name: &str) -> io::Result<()> {
    write!(writer, "Hello, {name}")
}
```

`io::Result<T>` is short for `Result<T, io::Error>`. The `self` in `use std::io::{self, Write}`
imports the module itself, so we can write `io::Result`.

Now the *test* ignores the `Result`, and the compiler says so:

```text
warning: unused `Result` that must be used
  --> src/lib.rs:18:9
   |
18 |         greet(&mut buffer, "Chris");
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A `?` fixes that. If writing ever failed, the test would fail with the error:

```rust
// when
greet(&mut buffer, "Chris")?;
```

```text
running 1 test
test tests::greets_a_person ... ok
```

## Refactor

The test passes, but `greet` only accepts a `Vec<u8>`. To see why that's a problem, use it for
real. Put the library code in `src/lib.rs` and add a `src/main.rs` that greets someone on the
terminal:

```rust
use dependency_injection_v1::greet;
use std::io;

fn main() -> io::Result<()> {
    greet(&mut io::stdout(), "Elodie")
}
```

A binary uses its own crate's library by the package name, here `dependency_injection_v1` (with
underscores instead of dashes). In a real project the crate would have a plain name like `greeter`.
`main` may return an `io::Result`, and if it's an `Err`, the program prints it and exits with an
error code.

```text
error[E0308]: mismatched types
 --> src/main.rs:5:11
  |
5 |     greet(&mut io::stdout(), "Elodie")
  |     ----- ^^^^^^^^^^^^^^^^^ expected `&mut Vec<u8>`, found `&mut Stdout`
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected mutable reference `&mut Vec<u8>`
             found mutable reference `&mut Stdout`
```

Of course: we asked for a `Vec<u8>` and nothing else. But `greet` uses nothing specific to
vectors. All it does is call `write!`, which works on anything that implements `Write`. So let's
ask for exactly that:

```rust
use std::io::{self, Write};

pub fn greet(writer: &mut impl Write, name: &str) -> io::Result<()> {
    write!(writer, "Hello, {name}")
}
```

`&mut impl Write` reads as "a mutable reference to some type that implements `Write`". The test
passes a `Vec<u8>`, `main` passes `Stdout`, and both compile.

```sh
cargo run
```

```text
Hello, Elodie
```

### `impl Write` or `dyn Write`?

There are two ways to accept "anything that implements a trait", and you'll meet both.

`impl Write` in an argument is a short way of writing a **generic** function:

```rust
pub fn greet<W: Write>(writer: &mut W, name: &str) -> io::Result<()>
```

The compiler makes a separate copy of `greet` for every writer type you use it with, one for
`Vec<u8>` and one for `Stdout`. Each copy knows the exact type, so calls are as fast as calling the
type's own method directly. This is called **static dispatch**.

The alternative is a **trait object**:

```rust
pub fn greet(writer: &mut dyn Write, name: &str) -> io::Result<()>
```

`dyn Write` means "some type that implements `Write`, to be found out at runtime". There's only
one compiled `greet`, and each call to the writer is looked up in a small table of function
pointers that travels along with the reference. This is **dynamic dispatch**. It costs a tiny bit
at runtime, and it lets you do things generics can't, like keeping a `Vec<Box<dyn Write>>` of
different writers.

Both versions accept the same arguments here. Prefer `impl Trait` for parameters by default, and
reach for `dyn Trait` when you need to store or mix different types behind one trait.

> **Coming from Go:** a Go interface value is always dynamically dispatched, like `dyn Write`. Rust
> lets you choose per function, and the generic version is the common default.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/dependency-injection/v1).

## More on `Write`

Our `greet` now works with any writer. How far does that go?

### Files and standard error

Without changing `greet`, we can write a greeting to a file, or to standard error:

```rust
let mut file = File::create("greeting.txt")?;
greet(&mut file, "Elodie")?;

greet(&mut io::stderr(), "Elodie")?;
```

### The internet

Writing an HTTP response is "writing bytes somewhere" too, so let's serve our greeting on the web.
We'll use [axum](https://docs.rs/axum), a popular web framework built on the
[tokio](https://docs.rs/tokio) async runtime. Don't worry about the details: the
[HTTP server](http-server.md) chapter introduces axum properly.

```rust
use axum::{Router, routing::get};
use dependency_injection_v2::greet;
use tokio::net::TcpListener;

/// Answers every request with a greeting.
async fn greeter_handler() -> String {
    let mut body = Vec::new();
    // A Vec<u8> grows as needed, so writing into it can't fail.
    greet(&mut body, "world").expect("writing to a Vec<u8> never fails");
    // `greet` only writes text, and Rust text is always valid UTF-8.
    String::from_utf8(body).expect("a greeting is valid UTF-8")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/", get(greeter_handler));
    let listener = TcpListener::bind("127.0.0.1:5001").await?;

    println!("listening on http://127.0.0.1:5001");
    axum::serve(listener, app).await
}
```

The crate's `Cargo.toml` needs the two dependencies:

```toml
[dependencies]
axum = { workspace = true }
tokio = { workspace = true }
```

Run it with `cargo run` and open <http://127.0.0.1:5001> in a browser, or ask with `curl`:

```sh
curl http://127.0.0.1:5001
```

```text
Hello, world
```

Some web frameworks hand your handler a "response writer" to write into. axum works differently:
a handler **returns** its response, and axum sends it. So the handler does what our test does. It
lends `greet` a `Vec<u8>`, then turns the bytes into a `String` and returns that. `greet` itself
didn't change at all. It doesn't know it's now part of a web server.

The two `expect`s explain in their messages why they can never fail, which makes them acceptable
here. If a call *could* fail, we'd turn the error into an HTTP error response instead.

Because the handler is an ordinary function that returns a value, testing it needs no server:

```rust
#[tokio::test]
async fn greets_the_world() {
    assert_eq!(greeter_handler().await, "Hello, world");
}
```

`#[tokio::test]` is `#[test]` for `async` functions: it starts a tokio runtime to run the test in.

You could even skip the framework: a `TcpStream`, a raw network connection, implements `Write`, so
`greet` could write straight into a socket. But then you'd have to speak HTTP by hand, and that's
a job for a framework.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/dependency-injection/v2).

## Wrapping up

Our first `greet` was hard to test because it decided by itself where its output went. Our test
pushed us to let the caller decide, and passing that decision in as a parameter is all that
**dependency injection** is. It gave us:

- **Testable code.** When something is hard to test, look for a dependency that's hard-wired into
  it: the terminal, the clock, a database connection, global state. Make it a parameter described
  by a trait, and a test can pass in something it controls.
- **Separate concerns.** `greet` decides *what* to write. The caller decides *where* it goes. If a
  function does both kinds of job, such as working out a result *and* storing it, injecting the
  second job usually makes the first one easier to understand.
- **Reusable code.** The test was the first "other place" `greet` worked in. A terminal, a file and
  a web server followed, without a single change to `greet`.

### Rust

- `std::io::Write` is the standard trait for "a place to put bytes". `Vec<u8>` makes a perfect test
  double for it.
- `write!` is `print!` with a destination. Its `Result` must be handled, usually by returning it.
- Trait methods can only be called while the trait is in scope (`use std::io::Write`).
- `&mut impl Write` accepts any writer through a generic, and `&mut dyn Write` does it through a
  trait object. Start with `impl`.
- Tests may return a `Result`, which lets you use `?` inside them.

### What about mocking?

Mocking means replacing a real dependency with a pretend one that your test controls and can
inspect. It's the subject of the [next chapter](mocking.md). This time we didn't need to build
anything ourselves, because the standard library already had a fitting writer: `Vec<u8>`.

### Get to know the standard library's traits

`Write` is one of a handful of traits that turn up everywhere in Rust: `Read`, `Display`,
`Iterator`, `From`, `Default` and a few more. The better you know them, the more often you'll find
that a function you write can accept one of them instead of a concrete type, and the more places
your code will fit into.
