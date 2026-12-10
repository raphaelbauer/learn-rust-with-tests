# Context-aware Reader

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context-aware-reader)**

In this chapter we test-drive a reader that can be **cancelled**: a wrapper around any `Read` that
stops handing out data once a `CancellationToken` has been cancelled. The idea comes from a
[blog post by Mat Ryer and David Hernandez](https://pace.dev/blog/2020/02/03/context-aware-ioreader-for-golang-by-mat-ryer)
about Go's `io.Reader`, and it carries over to Rust nicely.

## A quick look at `Read`

You met [`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html) in earlier chapters
whenever you opened a file or read a child process's output. It has exactly one method you must
write:

```rust
pub trait Read {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;

    // …plus many provided methods such as read_to_end and read_to_string
}
```

A call to `read` copies *some* bytes into `buf` and tells you how many. That might be the whole
buffer, a few bytes, or `0` when there's nothing left. Files, sockets, pipes and byte slices all
implement `Read`, and lots of code accepts any `Read`: `io::copy`, `BufReader`,
`serde_json::from_reader` and more. Small trait, huge reach.

## Why cancel a reader?

A read can take any amount of time. A big file, a slow network, a program that dribbles out its
output: you can't know in advance. The [Context](context.md) chapter showed how a
`CancellationToken` lets one part of a program tell another part to stop. We'd like the same thing
for reading: once the token is cancelled, the reader refuses to read any more.

## How do you test that?

Usually you never see the individual `read` calls. You hand the reader to something like
`read_to_string`, and it calls `read` in a loop until the data runs out. To see a cancellation take
effect *in the middle*, we'll call `read` ourselves:

1. Use a buffer that is smaller than the data, so one read can't take everything.
2. Read once and check we got the start of the data.
3. Cancel.
4. Read again and expect an error instead of the rest.

Before writing any production code, let's check that a plain reader behaves the way this plan
assumes. A test like this, which explores how something works, is a cheap way to learn an API.

```rust
#[cfg(test)]
mod tests {
    use std::io::Read;

    #[test]
    fn a_normal_reader_fills_the_buffer_bit_by_bit() {
        let mut reader = "123456".as_bytes();
        let mut buf = [0; 3];

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "123");

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "456");
    }

    #[track_caller]
    fn assert_buffer_has(got: &[u8], want: &str) {
        assert_eq!(String::from_utf8_lossy(got), want);
    }
}
```

- `"123456".as_bytes()` is a `&[u8]`, which implements `Read`. Reading from it moves the start of the
  slice forward, so the variable has to be `mut`.
- `[0; 3]` is an array of three zero bytes: our deliberately small buffer.
- `use std::io::Read;` is needed because you can only call a trait's methods when the trait is in
  scope.
- `&buf[..n]` is the part of the buffer that was actually filled.
- The helper turns bytes into text before comparing, so a failure shows `"124"` rather than
  `[49, 50, 52]`.

Why bother with `n`? `read` is allowed to return fewer bytes than you asked for, so the count is the
only reliable way to know what's in the buffer. Clippy takes this seriously. If you write
`reader.read(&mut buf).unwrap();` and throw the count away, you get:

```text
error: read amount is not handled
  --> src/lib.rs:10:9
   |
10 |         reader.read(&mut buf).unwrap();
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: use `Read::read_exact` instead, or handle partial reads
   = note: `#[deny(clippy::unused_io_amount)]` on by default
```

It's an error, not a warning: ignoring the count is almost always a bug.

The test passes, and now we know how a normal reader behaves. The code is in
[v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context-aware-reader/v1).

## Write the test first

Now let's imagine the API we want. We'll wrap a reader in a `CancellableReader`, and the first thing
to pin down is that wrapping on its own changes nothing:

```rust
#[test]
fn behaves_like_a_normal_reader() {
    let mut reader = CancellableReader::new("123456".as_bytes());
    let mut buf = [0; 3];

    let n = reader.read(&mut buf).unwrap();
    assert_buffer_has(&buf[..n], "123");

    let n = reader.read(&mut buf).unwrap();
    assert_buffer_has(&buf[..n], "456");
}
```

The test module now starts with `use super::*;` instead of `use std::io::Read;`. That brings in the
code above the tests, and with it the `Read` import we're about to write there.

## Try to run the test

```text
error[E0433]: cannot find type `CancellableReader` in this scope
 --> src/lib.rs:8:26
  |
8 |         let mut reader = CancellableReader::new("123456".as_bytes());
  |                          ^^^^^^^^^^^^^^^^^ use of undeclared type `CancellableReader`
```

## Make it compile, then watch it fail

The test calls `read` on our type, so the type must implement `Read`. Here's the smallest version
that compiles:

```rust
use std::io::{self, Read};

/// Wraps another reader. For now it only passes every read through.
pub struct CancellableReader<R> {
    inner: R,
}

impl<R> CancellableReader<R> {
    pub fn new(inner: R) -> Self {
        CancellableReader { inner }
    }
}

impl<R: Read> Read for CancellableReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        todo!()
    }
}
```

- `CancellableReader<R>` is generic: `R` is whatever reader we wrap. The wrapper owns it.
- `impl<R: Read> Read for CancellableReader<R>` reads as "a `CancellableReader` is a `Read` whenever
  the thing inside it is a `Read`".
- `todo!()` compiles as any type and panics when it runs. It's a placeholder that says "not done
  yet" out loud.

```text
warning: unused variable: `buf`
warning: field `inner` is never read

running 1 test
test tests::behaves_like_a_normal_reader ... FAILED

---- tests::behaves_like_a_normal_reader stdout ----

thread 'tests::behaves_like_a_normal_reader' (28279129) panicked at src/lib.rs:16:9:
not yet implemented
```

It compiles and fails, which is progress. The warnings already hint at the fix: we never use the
inner reader.

## Write enough code to make it pass

Pass each call on to the inner reader:

```rust
impl<R: Read> Read for CancellableReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}
```

```text
running 1 test
test tests::behaves_like_a_normal_reader ... ok
```

A wrapper that does nothing may look pointless. It isn't: this test now guards the ordinary
behaviour. Whatever we add next, we'll know straight away if plain reading breaks. Building a
wrapper that only **delegates** first, and adding behaviour second, is a calm way to grow one.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context-aware-reader/v2).

## Write the test first

Now for cancelling. The test follows the plan from the start of the chapter:

```rust
use tokio_util::sync::CancellationToken;

#[test]
fn stops_reading_when_cancelled() {
    // given
    let token = CancellationToken::new();
    let mut reader = CancellableReader::new("123456".as_bytes(), token.clone());
    let mut buf = [0; 3];

    let n = reader.read(&mut buf).unwrap();
    assert_buffer_has(&buf[..n], "123");

    // when
    token.cancel();
    let result = reader.read(&mut buf);

    // then
    let err = result.expect_err("reading after a cancel should fail");
    assert!(
        err.get_ref().is_some_and(|inner| inner.is::<Cancelled>()),
        "expected a Cancelled error, got {err:?}"
    );
}
```

- `token.clone()` doesn't create a separate token. Both handles share one cancellation state, so
  cancelling ours is seen by the copy inside the reader.
- `expect_err` is the mirror image of `expect`: it panics with our message if the result is `Ok`.
- The last assertion checks *which* error we got. An `io::Error` can carry another error inside it,
  and `get_ref()` gives access to it. We want that inner error to be a `Cancelled`, a type we're
  about to create. This is the same idea as `downcast_ref` in the [Error types](error-types.md)
  chapter.

What about checking that nothing was read after the cancel? In Rust that's built into the type.
`read` returns either `Ok(n)` or an error, never both, and the documentation of `Read` promises that
when it returns an error, no bytes were read.

## Try to run the test

```text
error[E0425]: cannot find type `Cancelled` in this scope
  --> src/lib.rs:54:58
   |
54 |             err.get_ref().is_some_and(|inner| inner.is::<Cancelled>()),
   |                                                          ^^^^^^^^^ not found in this scope

error[E0061]: this function takes 1 argument but 2 arguments were supplied
  --> src/lib.rs:41:26
   |
41 |         let mut reader = CancellableReader::new("123456".as_bytes(), token.clone());
   |                          ^^^^^^^^^^^^^^^^^^^^^^                      ------------- unexpected argument #2 of type `CancellationToken`
   |
note: associated function defined here
  --> src/lib.rs:9:12
   |
 9 |     pub fn new(inner: R) -> Self {
   |            ^^^
```

Two things are missing: the `Cancelled` type and a second argument for `new`.

## Make it compile, then watch it fail

Add `tokio-util` to the crate's dependencies and give the reader a token:

```rust
use std::fmt;
use std::io::{self, Read};

use tokio_util::sync::CancellationToken;

/// The error a [`CancellableReader`] gives back once its token is cancelled.
#[derive(Debug)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "read cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// Wraps another reader and stops reading once `token` is cancelled.
pub struct CancellableReader<R> {
    inner: R,
    token: CancellationToken,
}

impl<R> CancellableReader<R> {
    pub fn new(inner: R, token: CancellationToken) -> Self {
        CancellableReader { inner, token }
    }
}
```

`Cancelled` is a unit struct, a type with no fields. It doesn't need any: its type alone says what
happened. The first test now has to pass a token as well. A fresh `CancellationToken::new()` that
nobody cancels will do.

```text
warning: field `token` is never read

running 2 tests
test tests::behaves_like_a_normal_reader ... ok
test tests::stops_reading_when_cancelled ... FAILED

---- tests::stops_reading_when_cancelled stdout ----

thread 'tests::stops_reading_when_cancelled' (28290587) panicked at src/lib.rs:68:26:
reading after a cancel should fail: 3
```

The `3` at the end is the `Ok` value `expect_err` found: the reader happily read three more bytes
after we cancelled. And once more, a warning points at the fix: we store the token but never look
at it.

## Write enough code to make it pass

Check the token before every read:

```rust
impl<R: Read> Read for CancellableReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.token.is_cancelled() {
            return Err(io::Error::other(Cancelled));
        }

        self.inner.read(buf)
    }
}
```

```text
running 2 tests
test tests::behaves_like_a_normal_reader ... ok
test tests::stops_reading_when_cancelled ... ok
```

### Which error to return

`read` must return an `io::Error`, and every `io::Error` has an
[`ErrorKind`](https://doc.rust-lang.org/std/io/enum.ErrorKind.html). There's no `Cancelled` kind in
the list, so we have to choose.

`ErrorKind::Interrupted` sounds perfect, but it's a trap. In Rust's I/O, "interrupted" means
*"nothing went wrong, just call me again"*. `read_to_end`, `read_to_string`, `read_exact` and
`io::copy` all retry silently when they see it. Hand our reader to any of them after a cancel and
they'd loop forever: read, get `Interrupted`, retry, get `Interrupted`, and so on, burning a CPU core.

So we use [`io::Error::other`](https://doc.rust-lang.org/std/io/struct.Error.html#method.other),
which creates an error of kind `Other` with our own error inside. Every loop in the standard library
stops at an `Other` error and passes it on, and a caller who wants to know *why* the read failed can
look inside, exactly as our test does. Putting a dedicated type inside the error, rather than a
string, keeps that check reliable.

> **Coming from Go:** the Go version returns `ctx.Err()`, so callers can use `errors.Is` to tell a
> cancellation apart from other failures. Wrapping a `Cancelled` value inside the `io::Error` gives
> Rust callers the same ability.

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context-aware-reader/v3).

## Limits, and where async fits

Our reader checks the token *between* reads. If the inner reader is stuck inside one `read` call,
for example waiting on a network socket that never sends anything, cancelling won't wake it up. The
next check only happens when that read returns. That's the nature of blocking I/O, and the Go version
has the same limit.

In async code you can do better, and that's where you'd take this idea next. Tokio's
[`AsyncRead`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncRead.html) is the async cousin of
`Read`. Its required method, `poll_read`, is called whenever the reader might be able to make
progress. A `CancellableAsyncReader` would check `token.is_cancelled()` at the top of `poll_read`,
just like our `read`. It could also wait on `token.cancelled()` at the same time as the inner read,
so a cancel wakes up a read that's stuck. Writing `poll_` functions by hand means dealing with
`Pin` and `Context`, which is more than this chapter needs.

Often you don't need a wrapper at all. In async code you can race a read against the token with
`tokio::select!`, as in the [Select](select.md) and [Context](context.md) chapters:

```rust
tokio::select! {
    result = reader.read(&mut buf) => { /* got data, or an I/O error */ }
    _ = token.cancelled() => { /* stop */ }
}
```

The wrapper is still useful when you have to hand the reader to code you don't control, such as a
parser that only accepts something that implements `Read` or `AsyncRead`.

## Wrapping up

### Rust

- `Read` has one required method, and everything else builds on it. Implementing it for your own
  type plugs you into the whole I/O ecosystem.
- `read` may fill less than the whole buffer. Always use the count it returns; Clippy insists.
- A generic wrapper `Wrapper<R>` with `impl<R: Read> Read for Wrapper<R>` adds behaviour to any
  reader. That's the **delegation** pattern: do your bit, then pass the call on.
- Pick error kinds carefully. `Interrupted` means "try again", so loops retry it forever.
  `io::Error::other(YourError)` says "this failed, and here's why".

### TDD

- When you're unsure how something behaves, write a test that explores it before writing any
  production code.
- Start a wrapper with a test that it behaves exactly like the thing it wraps, then add behaviour
  one test at a time. The first test keeps guarding the normal case.
- `todo!()` and unused-field warnings are useful stepping stones. Let them tell you what to do next.
