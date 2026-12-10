# Error types

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/error-types)**

An error that is only a sentence is hard to work with. People can read it, but code can't do much
with it. This chapter turns errors into **types** that carry data, and shows how that makes your
tests clearer and your functions nicer to call.

The question comes from the Go community. Someone built their errors with formatted strings and
asked how to check in a test that the right error came back, without comparing the text of the
message. Rust has the same temptation: `format!` an error message, return it, and later compare
`err.to_string()` in a test. Let's write such a function, feel the pain, then fix it.

## A function that can fail in more than one way

`dumb_getter` fetches a URL with [reqwest](https://docs.rs/reqwest) and returns the body, but only
when the server answers `200 OK`:

```rust
use std::error::Error;

use reqwest::StatusCode;

/// Fetches `url` and returns the body, but only if the server answers 200 OK.
pub async fn dumb_getter(url: &str) -> Result<String, Box<dyn Error>> {
    let response = reqwest::get(url)
        .await
        .map_err(|err| format!("problem fetching from {url}: {err}"))?;

    if response.status() != StatusCode::OK {
        return Err(format!("did not get 200 from {url}, got {}", response.status()).into());
    }

    let body = response.text().await?;

    Ok(body)
}
```

- `reqwest::get` sends a GET request and gives back the response once the headers have arrived.
  Reading the body with `.text()` is a second `await`.
- `Box<dyn Error>` is a box holding *some* value that implements the
  [`Error`](https://doc.rust-lang.org/std/error/trait.Error.html) trait. We don't say which type.
  The standard library can put a `String` into such a box, which is what `.into()` does on the
  second error and what `?` does after `map_err` on the first.

So the function can fail in two different ways: the request doesn't work at all, or the server
answers with the wrong status. A caller might well want to treat those differently.

Here's the kind of test you'd write for the second case. It starts a tiny axum server on a free port
that answers every request with `418 I'm a teapot`, points `dumb_getter` at it and compares the
error message:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::routing::get;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn returns_an_error_when_the_status_is_not_200() {
        // given
        let url = spawn_server(StatusCode::IM_A_TEAPOT).await;

        // when
        let err = dumb_getter(&url).await.unwrap_err();

        // then
        let want = format!(
            "did not get 200 from {url}, got {}",
            StatusCode::IM_A_TEAPOT
        );
        assert_eq!(err.to_string(), want);
    }

    /// Starts a server on a random free port that answers every request with
    /// `status`, and returns its URL.
    async fn spawn_server(status: StatusCode) -> String {
        let app = Router::new().route("/", get(move || async move { status }));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        format!("http://{address}")
    }
}
```

Binding to port `0` lets the operating system pick any free port, so tests running in parallel never
fight over one. `local_addr()` tells us which port we got. The server runs as a background task on
the test's runtime and goes away when the test ends. A `StatusCode` can be returned straight from an
axum handler, because it implements `IntoResponse`.

> **Coming from Go:** this helper does the job of `httptest.NewServer`. Rust has no HTTP server in
> its standard library, so we build a real one with axum, which you know from the HTTP server
> chapter.

```text
running 1 test
test tests::returns_an_error_when_the_status_is_not_200 ... ok
```

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/error-types/v1).

## What the test is telling us

The test passes, but it doesn't feel good. Listen to that.

- **It repeats the production code.** The `format!` in the test copies the `format!` in the
  function. If someone rewords the message, the test breaks, even though nothing a caller cares
  about has changed.
- **It's tedious.** To check *what* went wrong, we have to rebuild a sentence word for word.
- **It checks the wrong thing.** We don't care about the exact wording. We care that the failure was
  a bad status, and which status it was.

The test is the first user of `dumb_getter`, and every other user is in the same position. Suppose
some code wants to retry when the server answers `503`. All it has is a sentence. It would have to
pick the number out of the text, and that breaks as soon as the text changes. If the error were data,
the caller could simply look at it.

## Errors as data

What we'd like back for a bad status is something like this:

```rust
pub struct BadStatusError {
    pub url: String,
    pub status: StatusCode,
}
```

A URL and a status code, with real types. Let's change the test to ask for exactly that.

### Write the test first

`dumb_getter` still returns a `Box<dyn Error>`, and from the outside a box doesn't tell you what's
inside. You can ask, though:
[`downcast_ref::<T>()`](https://doc.rust-lang.org/std/error/trait.Error.html#method.downcast_ref)
returns `Some(&T)` if the boxed error really is a `T`, and `None` if it's anything else.

```rust
#[tokio::test]
async fn returns_an_error_when_the_status_is_not_200() {
    // given
    let url = spawn_server(StatusCode::IM_A_TEAPOT).await;

    // when
    let err = dumb_getter(&url).await.unwrap_err();

    // then
    let got = err
        .downcast_ref::<BadStatusError>()
        .unwrap_or_else(|| panic!("expected a BadStatusError, got {err:?}"));
    let want = BadStatusError {
        url,
        status: StatusCode::IM_A_TEAPOT,
    };
    assert_eq!(got, &want);
}
```

If the error has the wrong type, the test fails with a message that shows what we got instead. If it
has the right type, we compare the whole value with `assert_eq!`. No sentences involved.

> **Coming from Go:** `downcast_ref` is the Rust version of a type assertion such as
> `err.(BadStatusError)`.

### Try to run the test

```text
error[E0425]: cannot find type `BadStatusError` in this scope
  --> src/lib.rs:37:29
   |
37 |             .downcast_ref::<BadStatusError>()
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0422]: cannot find struct, variant or union type `BadStatusError` in this scope
  --> src/lib.rs:39:20
   |
39 |         let want = BadStatusError {
   |                    ^^^^^^^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

Define the type and make it a proper error:

```rust
use std::error::Error;
use std::fmt;

/// The server answered, but not with 200 OK.
#[derive(Debug, PartialEq)]
pub struct BadStatusError {
    pub url: String,
    pub status: StatusCode,
}

impl fmt::Display for BadStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "did not get 200 from {}, got {}", self.url, self.status)
    }
}

impl Error for BadStatusError {}
```

To implement `Error`, a type needs `Debug` (for programmers) and `Display` (the message for humans).
`Error` itself has no required methods, so the empty `impl` block is enough. `PartialEq` is there so
the test can compare two of them with `assert_eq!`.

We haven't changed `dumb_getter`, so it still returns a string in a box:

```text
running 1 test
test tests::returns_an_error_when_the_status_is_not_200 ... FAILED

---- tests::returns_an_error_when_the_status_is_not_200 stdout ----

thread 'tests::returns_an_error_when_the_status_is_not_200' (28201016) panicked at src/lib.rs:54:32:
expected a BadStatusError, got "did not get 200 from http://127.0.0.1:63396, got 418 I'm a teapot"
```

The error is right in spirit and wrong in type: it's just text.

### Write enough code to make it pass

Return the new type instead of formatting a message:

```rust
if response.status() != StatusCode::OK {
    return Err(Box::new(BadStatusError {
        url: url.to_string(),
        status: response.status(),
    }));
}
```

```text
running 1 test
test tests::returns_an_error_when_the_status_is_not_200 ... ok
```

Look at what changed:

- `dumb_getter` got simpler. It no longer writes prose. It states what happened and leaves the
  wording to `Display`.
- The test now shows a caller how to react to this error: downcast it and read the fields.
- It's still an ordinary error. You can return it with `?`, print it or log it like any other.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/error-types/v2).

## Letting the compiler help

Downcasting works, but it's a guessing game. The signature `Result<String, Box<dyn Error>>` says
nothing about which errors can come out. A caller has to read the source code to know that a
`BadStatusError` is one of them. And if a later change returns a different type, every `downcast_ref`
that looked for the old one quietly returns `None` from then on. No compiler error warns you.

Rust has a better tool for "one of a few known things": an **enum**. Give each way of failing its own
variant, return that enum, and callers can `match` on it. The compiler knows every variant, so it can
check that callers handle them all.

### Write the test first

```rust
// then
match err {
    DumbGetterError::BadStatus { url: got_url, status } => {
        assert_eq!(got_url, url);
        assert_eq!(status, StatusCode::IM_A_TEAPOT);
    }
    other => panic!("expected a BadStatus error, got {other:?}"),
}
```

No downcasting and no `Option`: the pattern says which variant we expect and pulls the fields out in
one go. (`url: got_url` binds the variant's `url` field to a new name, because the test already has a
`url` of its own.)

### Try to run the test

As usual, the compiler first says that `DumbGetterError` doesn't exist.

### Make it compile, then watch it fail

Add the enum with just the one variant the test talks about, and implement `Display` and `Error` for
it like before:

```rust
/// Everything that can go wrong in `dumb_getter`.
#[derive(Debug)]
pub enum DumbGetterError {
    /// The server answered, but not with 200 OK.
    BadStatus { url: String, status: StatusCode },
}

impl fmt::Display for DumbGetterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DumbGetterError::BadStatus { url, status } => {
                write!(f, "did not get 200 from {url}, got {status}")
            }
        }
    }
}

impl Error for DumbGetterError {}
```

Change `dumb_getter` to box a `DumbGetterError::BadStatus` instead of a `BadStatusError`, and try
again:

```text
error[E0308]: mismatched types
  --> src/lib.rs:60:13
   |
59 |         match err {
   |               --- this expression has type `Box<dyn std::error::Error>`
60 |             DumbGetterError::BadStatus { url: got_url, status } => {
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Box<dyn Error>`, found `DumbGetterError`
```

This is the heart of the matter. You can't `match` an opaque box against our enum's patterns. The
function has to *say* it returns a `DumbGetterError`. Change the signature and return the enum
without a box:

```rust
pub async fn dumb_getter(url: &str) -> Result<String, DumbGetterError> {
```

```text
error[E0277]: `?` couldn't convert the error to `DumbGetterError`
  --> src/lib.rs:29:70
   |
27 |       let response = reqwest::get(url)
   |  ____________________-
28 | |         .await
   | |______________- this has type `Result<_, reqwest::Error>`
29 |           .map_err(|err| format!("problem fetching from {url}: {err}"))?;
   |            ------------------------------------------------------------^ the trait `From<String>` is not implemented for `DumbGetterError`
   |            |
   |            this can't be annotated with `?` because it has type `Result<_, String>`
   |
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait

error[E0277]: `?` couldn't convert the error to `DumbGetterError`
  --> src/lib.rs:38:37
   |
38 |     let body = response.text().await?;
   |                ---------------------^ the trait `From<reqwest::Error>` is not implemented for `DumbGetterError`
```

Now the compiler is pointing at the *other* way the function can fail. Earlier, `?` could stuff a
`String` or a `reqwest::Error` into a `Box<dyn Error>`. Our enum has no variant for those errors yet,
so `?` doesn't know how to turn them into a `DumbGetterError`. The compiler also left a hint in the
test:

```text
warning: unreachable pattern
  --> src/lib.rs:64:13
   |
60 |             DumbGetterError::BadStatus { url: got_url, status } => {
   |             --------------------------------------------------- matches all the relevant values
...
64 |             other => panic!("expected a BadStatus error, got {other:?}"),
   |             ^^^^^ no value can reach this
```

With only one variant, the `other` arm can never run. The compiler knows every possible value of the
enum, and that's exactly the knowledge we were missing with the box.

### Write enough code to make it pass

Add a variant for failed requests. Rather than turning reqwest's error into text, we keep it inside
our error, so nothing is lost:

```rust
/// Everything that can go wrong in [`dumb_getter`].
#[derive(Debug)]
pub enum DumbGetterError {
    /// The request failed before we got a response: a bad URL, a refused
    /// connection, a broken body, …
    Fetch { url: String, source: reqwest::Error },
    /// The server answered, but not with 200 OK.
    BadStatus { url: String, status: StatusCode },
}

impl fmt::Display for DumbGetterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DumbGetterError::Fetch { url, .. } => write!(f, "problem fetching from {url}"),
            DumbGetterError::BadStatus { url, status } => {
                write!(f, "did not get 200 from {url}, got {status}")
            }
        }
    }
}

impl Error for DumbGetterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DumbGetterError::Fetch { source, .. } => Some(source),
            DumbGetterError::BadStatus { .. } => None,
        }
    }
}
```

[`source()`](https://doc.rust-lang.org/std/error/trait.Error.html#method.source) is the one method of
`Error` we override. It returns the lower-level error that caused this one, if there is one. That's
how Rust wraps errors: each error points at its cause, and the causes form a chain.

Notice that `Display` for `Fetch` does **not** repeat reqwest's message. Each error in a chain
describes its own level only. Code that reports errors walks the chain with `source()` and prints
each level once. For a request to `"not a url"`, the chain reads:

1. `problem fetching from not a url` (our `Fetch`)
2. `builder error` (reqwest's error)
3. `relative URL without a base` (the URL parser's error underneath)

If `Fetch` also printed its source, a report would show reqwest's text twice.

Now `dumb_getter` can build the right variant in each place:

```rust
/// Fetches `url` and returns the body, but only if the server answers 200 OK.
pub async fn dumb_getter(url: &str) -> Result<String, DumbGetterError> {
    let fetch_error = |source| DumbGetterError::Fetch {
        url: url.to_string(),
        source,
    };

    let response = reqwest::get(url).await.map_err(fetch_error)?;

    if response.status() != StatusCode::OK {
        return Err(DumbGetterError::BadStatus {
            url: url.to_string(),
            status: response.status(),
        });
    }

    response.text().await.map_err(fetch_error)
}
```

`fetch_error` is a closure that turns a `reqwest::Error` into our `Fetch` variant. It only borrows
`url`, so we can use it twice.

```text
running 1 test
test tests::returns_an_error_when_the_status_is_not_200 ... ok
```

### Testing the other variant

The `Fetch` variant deserves tests too. A string that isn't a URL makes reqwest fail before sending
anything, so the test doesn't even need a server:

```rust
#[tokio::test]
async fn returns_a_fetch_error_when_the_request_cannot_be_sent() {
    let err = dumb_getter("not a url").await.unwrap_err();

    assert!(
        matches!(err, DumbGetterError::Fetch { .. }),
        "expected a Fetch error, got {err:?}"
    );
}

#[tokio::test]
async fn keeps_the_original_error_as_the_source() {
    let err = dumb_getter("not a url").await.unwrap_err();

    let source = err.source().expect("a Fetch error should have a source");
    assert!(source.is::<reqwest::Error>(), "got {source:?}");
}
```

[`matches!`](https://doc.rust-lang.org/std/macro.matches.html) checks a value against a pattern and
gives you a `bool`. `{ .. }` means "whatever the fields are". It's handy when the kind of error is all
you care about. Patterns can also contain constants, so
`matches!(err, DumbGetterError::BadStatus { status: StatusCode::IM_A_TEAPOT, .. })` works too.

The second test checks that the original reqwest error survives inside ours. `is::<T>()` is like
`downcast_ref`, but answers only yes or no.

```text
running 3 tests
test tests::keeps_the_original_error_as_the_source ... ok
test tests::returns_a_fetch_error_when_the_request_cannot_be_sent ... ok
test tests::returns_an_error_when_the_status_is_not_200 ... ok
```

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/error-types/v3).

## When all you have is `dyn Error`

An enum is the best answer when you write the function. Sometimes, though, you're on the other side:
a library hands you a `Box<dyn Error>`, or your error is buried a few levels deep in someone else's
chain. Then `downcast_ref` and `source()` work together. This function walks down the chain and
returns the first error of the type you ask for:

```rust
fn find_cause<'a, T: Error + 'static>(err: &'a (dyn Error + 'static)) -> Option<&'a T> {
    let mut current = Some(err);
    while let Some(error) = current {
        if let Some(found) = error.downcast_ref::<T>() {
            return Some(found);
        }
        current = error.source();
    }
    None
}
```

`find_cause::<DumbGetterError>(&*boxed)` finds our error even if it has been wrapped in another one.

> **Coming from Go:** `find_cause` does what `errors.As` does: it unwraps until it finds the type
> you asked for. Go's sentinel errors checked with `errors.Is` usually become enum variants in Rust,
> checked with `matches!` or a `match`. And `source()` is Rust's `Unwrap()`.

## Less typing: `thiserror` and `anyhow`

Writing `Display` and `source()` by hand for every error enum gets repetitive. Two popular crates
take care of it. We don't use them in this book, so you can see how the parts work, but you'll meet
them in most real projects:

- [`thiserror`](https://docs.rs/thiserror) is for libraries. You still write your own enum, and a
  derive macro generates `Display` from an `#[error("did not get 200 from {url}, got {status}")]`
  attribute and `source()` from a field marked `#[source]`. The result is the same code we wrote,
  without the boilerplate.
- [`anyhow`](https://docs.rs/anyhow) is for applications. Its `anyhow::Error` is like a
  `Box<dyn Error>` with extras, such as attaching context to an error as it travels up. Use it where
  errors are mostly reported to a person, not inspected by code.

A common split: libraries return precise enums (perhaps with `thiserror`) that callers can `match`
on, and the application at the top collects them with `anyhow` and prints the chain.

## Wrapping up

### Rust

- Any type can be an error: implement `Debug`, `Display` and `std::error::Error`.
- `Box<dyn Error>` holds any error. It's flexible, but callers can only get the concrete type back
  by downcasting with `downcast_ref` or `is`.
- An error **enum** lists every way a function can fail. Callers `match` on it, tests use `match` or
  `matches!`, and the compiler checks that the patterns make sense.
- `source()` links an error to its cause. Keep each `Display` message to its own level and let
  reporters walk the chain.
- `?` converts errors using `From`. When it can't, the compiler tells you which conversion is
  missing, and that usually means a variant is missing.

### TDD

- Comparing error messages in tests duplicates production code and checks the wording instead of
  the meaning. When a test feels like that, it's a hint about the design.
- Write the test the way you'd like to *use* the code. Here, that meant asking for data instead of
  a sentence, and the error types followed.
- The pain in the test was a preview of the pain every caller would have felt. Fixing it for the
  test fixed it for them too.
