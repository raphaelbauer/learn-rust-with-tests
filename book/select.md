# Select

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/select)**

Your next job is a function called `racer`. It gets two URLs, sends an HTTP `GET` to both, and
returns the URL that answered first. If neither answers within ten seconds, it returns an error.

That small task pulls in a lot of new ground. Making HTTP calls in Rust means **async** code, so in
this chapter you'll learn:

- what `async fn` and `.await` do, and why a future does nothing until someone awaits it
- why async code needs a **runtime**, and how `tokio` provides one, in tests too
- how to make HTTP requests with [reqwest](https://docs.rs/reqwest), since the standard library has
  no HTTP client
- how to start a throwaway HTTP server in a test with [axum](https://docs.rs/axum)
- how `tokio::select!` waits for whichever of several futures finishes first

## Write the test first

Let's begin with something naive and improve it as we go:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_url_of_the_faster_server() {
        let slow_url = "http://www.facebook.com";
        let fast_url = "http://www.quii.dev";

        let got = racer(slow_url, fast_url);

        assert_eq!(got, fast_url);
    }
}
```

We already know this test has problems: it relies on two real websites behaving the way we
expect. That's fine for now. A test that gets us moving beats a perfect test we haven't written.

## Try to run the test

```text
error[E0425]: cannot find function `racer` in this scope
  --> src/lib.rs:10:19
   |
10 |         let got = racer(slow_url, fast_url);
   |                   ^^^^^ not found in this scope
```

## Make it compile, then watch it fail

```rust
pub fn racer(a: &str, b: &str) -> String {
    String::new()
}
```

```text
thread 'tests::returns_the_url_of_the_faster_server' panicked at src/lib.rs:16:9:
assertion `left == right` failed
  left: ""
 right: "http://www.quii.dev"
```

## Write enough code to make it pass

To find the faster URL, we can time a request to each one and compare. For the timing, Rust has
[`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html): `Instant::now()`
remembers a moment, and `.elapsed()` tells you how much time has passed since, as a `Duration`.

For the requests, we need a crate. Add reqwest to `Cargo.toml`:

```toml
[dependencies]
reqwest = { workspace = true }
```

reqwest's main API is **asynchronous**. `reqwest::get(url)` doesn't make the request and hand you
the response. It gives you a *future*: a value that represents a response that will exist at some
point. Functions that wait on futures are written as `async fn`, and inside them `.await` waits for
a future to finish:

```rust
use std::time::Instant;

pub async fn racer(a: &str, b: &str) -> String {
    let start_a = Instant::now();
    let _ = reqwest::get(a).await;
    let a_duration = start_a.elapsed();

    let start_b = Instant::now();
    let _ = reqwest::get(b).await;
    let b_duration = start_b.elapsed();

    if a_duration < b_duration {
        a.to_string()
    } else {
        b.to_string()
    }
}
```

`reqwest::get(a).await` gives us a `Result<Response, reqwest::Error>`. We only care about *when*
the answer came, not what it was, so `let _ =` throws it away. Even a failed request counts as an
answer here. Throwing it away also cleans up: dropping the `Response` closes the body and hands the
connection back. There's nothing to close by hand.

> **Coming from Go:** in Go you call `resp.Body.Close()`, usually with `defer`, or you leak a
> connection. In Rust the response cleans up after itself when it's dropped, like any value with a
> `Drop` implementation, which you met in the ownership chapter.

### `async` changes the function's type

Run the test:

```text
error[E0369]: binary operation `==` cannot be applied to type `impl Future<Output = String>`
  --> src/lib.rs:30:9
   |
30 |         assert_eq!(got, fast_url);
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^
   |         |
   |         impl Future<Output = String>
   |         &str
```

This is the most important thing to understand about async Rust. Calling an `async fn` **doesn't
run it**. It returns a future, `impl Future<Output = String>`, which is a paused computation that
will produce a `String` once it has been driven to the end. Our test compares that unfinished
computation with a `&str`, which makes no sense.

Futures are *lazy*. Until something awaits them, they do nothing at all. The compiler even warns
you if you forget. Leave out an `.await` inside `racer`, and you get:

```text
warning: unused implementer of `Future` that must be used
 --> src/lib.rs:5:5
  |
5 |     reqwest::get(a);
  |     ^^^^^^^^^^^^^^^
  |
  = note: futures do nothing unless you `.await` or poll them
```

No request would ever be sent. Take that warning seriously whenever you see it.

So let's await the result in the test: `let got = racer(slow_url, fast_url).await;`

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
  --> src/lib.rs:28:45
   |
24 |     fn returns_the_url_of_the_faster_server() {
   |     ----------------------------------------- this is not `async`
...
28 |         let got = racer(slow_url, fast_url).await;
   |                                             ^^^^^ only allowed inside `async` functions and blocks
```

Fine, make the test `async fn` as well:

```text
error: async functions cannot be used for tests
  --> src/lib.rs:24:5
   |
24 |       async fn returns_the_url_of_the_faster_server() {
   |       ^----
   |       |
   |  _____`async` because of this
```

We've reached the bottom of the stack. *Something* has to drive the outermost future: poll it,
put it to sleep while it waits for the network, and wake it up when data arrives. That something
is an **async runtime**, and Rust doesn't ship one in the standard library. The language defines
`async`/`.await` and the `Future` trait, and libraries provide the machinery. The most widely used
runtime is [tokio](https://tokio.rs), which reqwest uses as well.

Add tokio as a dev-dependency for now, since only the tests need it, and replace `#[test]` with
`#[tokio::test]`:

```toml
[dev-dependencies]
tokio = { workspace = true }
```

```rust
#[tokio::test]
async fn returns_the_url_of_the_faster_server() {
    let slow_url = "http://www.facebook.com";
    let fast_url = "http://www.quii.dev";

    let got = racer(slow_url, fast_url).await;

    assert_eq!(got, fast_url);
}
```

`#[tokio::test]` is a macro that starts a fresh tokio runtime for this one test and runs the async
function on it until it completes. In a program, `#[tokio::main]` on `async fn main` does the
same job.

> **Coming from Go:** Go has a runtime built into every program, and every goroutine starts
> running the moment you write `go`. Rust keeps the runtime out of the language, so you choose one,
> and an `async fn` only runs when it's awaited. The upside is that a future costs nothing until
> it's used, and as you'll see below, it can be stopped by simply dropping it.

The test compiles now and may or may not pass, depending on how those two websites feel today.

## Real websites make bad test partners

We're testing our own logic by talking to servers on the internet that we don't control. Those
tests are slow, they break when the network or the websites misbehave, and they give us no way
to try the edge cases, like a server that takes forever.

In the Mocking and Dependency Injection chapters you swapped slow or unpredictable things for
fakes. Here the "dependency" is an HTTP server, so the fake is a **real HTTP server that we start
inside the test**, on our own machine, and that answers exactly when we tell it to.

The Rust standard library doesn't include an HTTP server either. We'll use axum, which you'll
meet properly in the HTTP server chapter. For now you only need three pieces of it:

```rust
#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::Router;
    use axum::routing::get;
    use tokio::net::TcpListener;

    use super::*;

    #[tokio::test]
    async fn returns_the_url_of_the_faster_server() {
        let slow_app = Router::new().route(
            "/",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }),
        );
        let slow_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let slow_url = format!("http://{}", slow_listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(slow_listener, slow_app).await.unwrap() });

        let fast_app = Router::new().route("/", get(|| async {}));
        let fast_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fast_url = format!("http://{}", fast_listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(fast_listener, fast_app).await.unwrap() });

        let got = racer(&slow_url, &fast_url).await;

        assert_eq!(got, fast_url);
    }
}
```

That's a lot at once, so let's take the slow server apart:

- **The handler.** `|| async { … }` is a closure that returns an `async` block. An async block is
  an inline future, just like the body of an `async fn`. axum calls the closure for every request
  and awaits the future it returns. Ours sleeps for 20 ms and then returns `()`, which axum turns
  into an empty `200 OK` response.
- **The router.** `Router::new().route("/", get(handler))` sends `GET /` to that handler.
- **The listener.** `TcpListener::bind("127.0.0.1:0")` opens a socket. Port `0` asks the operating
  system for any free port, so tests never fight over port numbers. `local_addr()` tells us which
  port we got, and we build the URL from it.
- **Serving.** `axum::serve(listener, app)` is a future that accepts connections forever.
  `tokio::spawn` hands it to the runtime as a separate **task**, so it runs in the background while
  our test carries on.

Notice the sleep: `tokio::time::sleep(…).await`, not `std::thread::sleep`. A runtime runs many
tasks on few threads. `std::thread::sleep` would freeze the whole thread, including every other
task on it, while tokio's version only pauses this one task and lets the others run.

`unwrap()` is fine here: this is test code, and if we can't even open a socket there's nothing
sensible the test could do except fail.

Add axum as a dev-dependency, run the test, and it passes reliably and quickly. Change the delays
to make it fail on purpose, then put them back.

## Refactor

There's duplication in both the code and the test. In `racer`, timing a request happens twice, so
we extract it:

```rust
use std::time::{Duration, Instant};

/// Returns whichever of the two URLs answers first.
pub async fn racer(a: &str, b: &str) -> String {
    let a_duration = measure_response_time(a).await;
    let b_duration = measure_response_time(b).await;

    if a_duration < b_duration {
        a.to_string()
    } else {
        b.to_string()
    }
}

async fn measure_response_time(url: &str) -> Duration {
    let start = Instant::now();
    let _ = reqwest::get(url).await;
    start.elapsed()
}
```

In the test, starting a server is noise that hides what we're checking. A helper takes it out of
the way:

```rust
#[tokio::test]
async fn returns_the_url_of_the_faster_server() {
    // given
    let slow_url = make_delayed_server(Duration::from_millis(20)).await;
    let fast_url = make_delayed_server(Duration::ZERO).await;

    // when
    let got = racer(&slow_url, &fast_url).await;

    // then
    assert_eq!(got, fast_url);
}

/// Starts an HTTP server on a free port that answers every request after `delay`.
/// Returns the server's URL. The server stops when the test's runtime shuts down.
async fn make_delayed_server(delay: Duration) -> String {
    let app = Router::new().route(
        "/",
        get(move || async move {
            tokio::time::sleep(delay).await;
        }),
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    format!("http://{address}")
}
```

The handler now uses `delay`, a parameter of the helper, so the closure and its async block both
need `move` to take their own copy. (`Duration` is `Copy`, so that's cheap.)

What about shutting the servers down? We don't have to. Each `#[tokio::test]` gets its own runtime,
and when the test function returns, that runtime is dropped together with every task it was
running, our servers included. Cleanup happens because something went out of scope, which is how
Rust does it everywhere.

> **Coming from Go:** `make_delayed_server` plays the role of `httptest.NewServer`, and the
> runtime going away replaces `defer server.Close()`.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/select/v1).

### Racing instead of measuring

The code works, but think about what we actually want:

- We check the URLs one after the other, even though each check is mostly waiting. Why not wait
  for both at the same time?
- We don't care *how long* each one took. We only care which one finished first.

tokio has a macro for exactly that:
[`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html). Move tokio from
`[dev-dependencies]` to `[dependencies]`, since the library itself uses it now, and write:

```rust
/// Returns whichever of the two URLs answers first.
pub async fn racer(a: &str, b: &str) -> String {
    tokio::select! {
        _ = ping(a) => a.to_string(),
        _ = ping(b) => b.to_string(),
    }
}

/// Completes once `url` has answered, whatever the answer was.
async fn ping(url: &str) {
    let _ = reqwest::get(url).await;
}
```

#### `ping`

`ping` sends a request and finishes when an answer comes back. It returns nothing. Its only job is
to *complete*, and the moment it completes is the information we need.

#### `select!`

Each branch of `select!` has the shape `pattern = future => expression`. The macro drives all the
futures **at the same time**, and as soon as one of them completes, it runs that branch's
expression, and that becomes the value of the whole `select!`. Here the pattern is `_`, because a
ping has nothing to tell us except that it finished.

Two things are worth noticing:

- **No threads were started.** Both requests are in flight at once on the same task. While one is
  waiting for the network, the other gets a turn. Waiting is what async code is good at.
- **The loser is cancelled.** When one branch wins, `select!` drops the other futures. Dropping a
  future stops it on the spot, and the slower request gets abandoned instead of running on in the
  background. We'll lean on this a lot in the Context chapter.

> **Coming from Go:** Go's `select` waits on *channels*, so the Go version needs `ping` to start a
> goroutine and hand back a channel that is closed when it's done. Rust's `select!` waits on
> *futures* directly, so no channel and no extra task are needed. Also, a goroutine that loses the
> race keeps running until its request ends, while a Rust future that loses is simply dropped.

The tests still pass, and the code says what we mean.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/select/v2).

## Giving up after ten seconds

The last requirement: if neither URL answers within ten seconds, `racer` should return an error.

### Write the test first

```rust
#[tokio::test]
async fn returns_an_error_if_no_server_answers_within_10_seconds() {
    // given
    let url_a = make_delayed_server(Duration::from_secs(11)).await;
    let url_b = make_delayed_server(Duration::from_secs(12)).await;

    // when
    let got = racer(&url_a, &url_b).await;

    // then
    assert_eq!(got, Err(RacerError::Timeout));
}
```

`racer` will return a `Result<String, RacerError>` now, so we update the first test to expect
`Ok(fast_url)`. Comparing the whole `Result` checks two things at once: that there was no error,
and that the right URL won.

```rust
assert_eq!(got, Ok(fast_url));
```

### Try to run the test

```text
error[E0277]: can't compare `String` with `Result<String, _>`
  --> src/lib.rs:34:9
   |
34 |         assert_eq!(got, Ok(fast_url));
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no implementation for `String == Result<String, _>`

error[E0433]: cannot find type `RacerError` in this scope
  --> src/lib.rs:47:29
   |
47 |         assert_eq!(got, Err(RacerError::Timeout));
   |                             ^^^^^^^^^^ use of undeclared type `RacerError`
```

### Make it compile, then watch it fail

We need the error type, and `racer` has to return a `Result`. An enum with a single variant is
enough for now, and it gives us room to add more ways to fail later:

```rust
use std::fmt;

/// Why a race could not produce a winner.
#[derive(Debug, PartialEq)]
pub enum RacerError {
    /// Neither URL answered in time.
    Timeout,
}

impl fmt::Display for RacerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RacerError::Timeout => write!(f, "timed out waiting for either URL to answer"),
        }
    }
}

impl std::error::Error for RacerError {}

/// Returns whichever of the two URLs answers first.
pub async fn racer(a: &str, b: &str) -> Result<String, RacerError> {
    tokio::select! {
        _ = ping(a) => Ok(a.to_string()),
        _ = ping(b) => Ok(b.to_string()),
    }
}
```

`Debug` and `PartialEq` let `assert_eq!` compare and print the error. `Display` and the empty
`std::error::Error` impl make it a proper error type that callers can print or pass on with `?`.

Run the tests, and wait:

```text
running 2 tests
test tests::returns_the_url_of_the_faster_server ... ok
test tests::returns_an_error_if_no_server_answers_within_10_seconds ... FAILED

---- tests::returns_an_error_if_no_server_answers_within_10_seconds stdout ----

thread 'tests::returns_an_error_if_no_server_answers_within_10_seconds' panicked at src/lib.rs:66:9:
assertion `left == right` failed
  left: Ok("http://127.0.0.1:50764")
 right: Err(Timeout)

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.01s
```

Eleven seconds later, the first server answers and wins.

### Write enough code to make it pass

A timeout is just one more thing to race against. `tokio::time::sleep` returns a future that
completes after the given time, so it can be a third branch:

```rust
pub async fn racer(a: &str, b: &str) -> Result<String, RacerError> {
    tokio::select! {
        _ = ping(a) => Ok(a.to_string()),
        _ = ping(b) => Ok(b.to_string()),
        _ = tokio::time::sleep(Duration::from_secs(10)) => Err(RacerError::Timeout),
    }
}
```

If a ping finishes within ten seconds it wins, otherwise the sleep does, and both pings are
dropped. Without a branch like this, a `select!` over futures that never finish would wait
forever.

```text
test tests::returns_the_url_of_the_faster_server ... ok
test tests::returns_an_error_if_no_server_answers_within_10_seconds ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.00s
```

> **Tip:** tokio also has [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html),
> which wraps any future and returns `Err(Elapsed)` if it takes too long. It's handy when there's
> only one thing to wait for. In a `select!` that's already racing, a `sleep` branch reads more
> naturally.

### A ten-second test is too slow

Green, but the test takes ten seconds. A suite full of tests like that would be painful, and
you'd soon stop running it.

The way out is to make the timeout a parameter. The tests can use a tiny timeout, and real callers
get ten seconds. But before adding a parameter to every call, let's think about who needs what:

- The happy-path test doesn't care about timeouts at all.
- The requirement says *ten seconds*, so most callers shouldn't have to spell that out.

So we keep `racer` exactly as it is from the outside and move the logic into a second function
that takes the timeout:

```rust
const TEN_SECOND_TIMEOUT: Duration = Duration::from_secs(10);

/// Returns whichever of the two URLs answers first, giving up after ten seconds.
pub async fn racer(a: &str, b: &str) -> Result<String, RacerError> {
    configurable_racer(a, b, TEN_SECOND_TIMEOUT).await
}

/// Returns whichever of the two URLs answers first, giving up after `timeout`.
pub async fn configurable_racer(a: &str, b: &str, timeout: Duration) -> Result<String, RacerError> {
    tokio::select! {
        _ = ping(a) => Ok(a.to_string()),
        _ = ping(b) => Ok(b.to_string()),
        _ = tokio::time::sleep(timeout) => Err(RacerError::Timeout),
    }
}
```

The happy-path test keeps calling `racer`. The timeout test switches to `configurable_racer` with
one server that's just a little too slow, passed in as both URLs:

```rust
#[tokio::test]
async fn returns_an_error_if_no_server_answers_within_the_timeout() {
    // given
    let url = make_delayed_server(Duration::from_millis(25)).await;

    // when
    let got = configurable_racer(&url, &url, Duration::from_millis(20)).await;

    // then
    assert_eq!(got, Err(RacerError::Timeout));
}
```

```text
test tests::returns_the_url_of_the_faster_server ... ok
test tests::returns_an_error_if_no_server_answers_within_the_timeout ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

From ten seconds down to twenty milliseconds.

> **Going further:** tokio can also *pause* time in tests, so a ten-second sleep finishes
> instantly. That works great for code that only uses timers, but here real network traffic is
> involved, and a fake clock and a real socket don't mix well. We'll look at paused clocks in the
> chapter about revisiting time.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/select/v3).

## Wrapping up

### Async Rust

- An `async fn` returns a **future**: a paused computation. Nothing happens until it's awaited, and
  the compiler warns you about futures you forget to use.
- `.await` is only allowed inside `async` code. At the very top, a **runtime** such as tokio drives
  the futures. Use `#[tokio::test]` for async tests and `#[tokio::main]` for programs.
- Inside async code, use the async versions of blocking operations, like `tokio::time::sleep`
  instead of `std::thread::sleep`, so you don't stall the other tasks.

### `select!`

- `tokio::select!` drives several futures at once and continues with whichever finishes first.
- The other futures are dropped, and dropping a future cancels it.
- Add a `sleep` branch, or wrap the work in `tokio::time::timeout`, so you never wait forever.

### Testing HTTP code

- Don't let tests depend on servers you don't control. Start a real server in the test instead:
  an axum `Router` on `127.0.0.1:0`, spawned onto the test's runtime.
- When a test is slow because of a fixed timeout, make the timeout configurable, and keep a simple
  function with the sensible default for everyone else.
