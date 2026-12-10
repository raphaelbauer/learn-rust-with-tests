# Context

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context)**

Servers often start slow, expensive work on behalf of a request: a big database query, a call to
another service, a report that takes seconds to build. If the client gives up halfway, say the user
closes the tab, that work is now pointless. A server that keeps doing pointless work for every
abandoned request will slowly drown in it, and that kind of slowness is hard to track down later.

Go solves this with `context.Context`, a value that gets passed down through every function call and
says "stop" when the request is cancelled. Rust has no single equivalent. Instead you get two tools,
and this chapter is about knowing both and when to use which:

1. **Dropping a future cancels it.** A future only makes progress while something polls it. When
   it's dropped, it stops at the `.await` where it was waiting, and everything it owned is cleaned
   up. When a client disconnects, axum drops the handler's future, and that *is* the cancellation.
2. **[`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html)**
   from `tokio-util`, for the cases where work must be *told* to stop because it isn't owned by the
   future that's being dropped.

We'll build a web server with a slow data store, and make sure the store hears about it when a
client cancels a request.

## The starting point

Here's the server we begin with. It has one route, and it answers with whatever its store fetches:

```rust
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::routing::get;

/// Where the server gets its data from, for example a database.
pub trait Store: Send + Sync + 'static {
    /// Fetches the data.
    fn fetch(&self) -> impl Future<Output = String> + Send;
}

/// Builds the web server: `GET /` answers with whatever the store fetched.
pub fn server<S: Store>(store: Arc<S>) -> Router {
    Router::new()
        .route("/", get(handler::<S>))
        .with_state(store)
}

async fn handler<S: Store>(State(store): State<Arc<S>>) -> String {
    store.fetch().await
}
```

There's a bit of axum in here, which the HTTP server chapter explains properly. For now:

- `with_state(store)` gives the router a value that every request can use, and the handler gets it
  back through the `State(store)` parameter. axum serves many requests at once, on several
  threads, so the store is shared through an `Arc`.
- `handler::<S>` picks the version of the generic handler for our store type.
- A handler can return anything axum knows how to turn into a response. A `String` becomes a
  `200 OK` with that text as the body.

The `Store` trait deserves a closer look. `fetch` is asynchronous, so you might expect
`async fn fetch(&self) -> String;`. That is allowed in traits, but the compiler warns you about it
in a public trait:

```text
warning: use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified
 --> src/lib.rs:2:5
  |
2 |     async fn fetch(&self) -> String;
  |     ^^^^^
  |
  = note: you can suppress this lint if you plan to use the trait only in your own code, or do not care about auto traits like `Send` on the `Future`
help: you can alternatively desugar to a normal `fn` that returns `impl Future` and add any desired bounds such as `Send`, but these cannot be relaxed without a breaking API change
  |
2 -     async fn fetch(&self) -> String;
2 +     fn fetch(&self) -> impl std::future::Future<Output = String> + Send;
  |
```

The issue is `Send`. axum may move a handler's future to another thread between two `.await`s, so
that future, and the `fetch` future inside it, must be `Send`. With a plain `async fn` in the trait,
nothing promises that, and our generic handler would be rejected. So we follow the compiler's
suggestion and write the method as a normal `fn` that returns `impl Future<Output = String> + Send`.
Implementations can still use `async fn`, as you'll see in the test, and the compiler checks that
their future really is `Send`. The `Send + Sync + 'static` on the trait itself says that a store can
be shared between threads and doesn't borrow anything short-lived.

> **Note:** traits with async methods, whichever way they're written, can't be used as trait objects
> like `Arc<dyn Store>`. Generics, as in `server<S: Store>`, work fine, so that's what we use.

And here's the test that comes with it:

```rust
#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    struct SpyStore {
        response: String,
    }

    impl Store for SpyStore {
        async fn fetch(&self) -> String {
            self.response.clone()
        }
    }

    #[tokio::test]
    async fn returns_data_from_store() {
        // given
        let data = "hello, world";
        let store = Arc::new(SpyStore {
            response: data.to_string(),
        });
        let app = server(store);

        // when
        let response = app.oneshot(request()).await.unwrap();

        // then
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, data);
    }

    fn request() -> Request<Body> {
        Request::get("/").body(Body::empty()).unwrap()
    }
}
```

Unlike in the Select chapter, there's no real server and no network here. A `Router` is a
[tower](https://docs.rs/tower) `Service`: something that takes a request and returns a future of a
response. `oneshot`, from tower's `ServiceExt` trait, sends it exactly one request and gives back
the response. `to_bytes` collects the response body, with `usize::MAX` meaning "no size limit".
This makes handler tests fast and simple.

> **Coming from Go:** `app.oneshot(request)` plays the role of `svr.ServeHTTP(recorder, request)`
> with an `httptest.ResponseRecorder`.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context/v1).

## Cancelling a request

What does it look like when a client gives up? We can simulate that in a test with
`tokio::time::timeout`, which you met in the Select chapter: give the request 5 milliseconds, and if
it isn't done by then, `timeout` drops it.

Dropping the request future drops the handler's future, which drops the `fetch` future it was
awaiting. All of it stops on the spot. There's nothing for us to do, and nothing that could leak.

> **Coming from Go:** a goroutine can't be stopped from the outside. It has to notice that it should
> stop, and that's why Go passes a `ctx` into nearly every function and has code `select` on
> `ctx.Done()`. A Rust future can be stopped from the outside, by whoever owns it, simply by not
> polling it any more.

But the store might have work going on *outside* that future. Maybe it started a query on a database
server that should be told to abort, or handed work to a background task. Dropping our future
doesn't reach any of that. The store needs to be *told*. Our first attempt gives `Store` a method
for exactly that.

### Write the test first

```rust
pub trait Store: Send + Sync + 'static {
    /// Fetches the data.
    fn fetch(&self) -> impl Future<Output = String> + Send;

    /// Tells the store to stop any work it is doing for a fetch.
    fn cancel(&self);
}
```

The spy gets slow, so there's time to cancel, and it remembers whether it was told to cancel:

```rust
struct SpyStore {
    response: String,
    cancelled: AtomicBool,
}

impl SpyStore {
    fn new(response: &str) -> Self {
        Self {
            response: response.to_string(),
            cancelled: AtomicBool::new(false),
        }
    }
}

impl Store for SpyStore {
    async fn fetch(&self) -> String {
        tokio::time::sleep(Duration::from_millis(100)).await;
        self.response.clone()
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}
```

`cancel` takes `&self`, because the store is shared, so the flag needs interior mutability. An
`AtomicBool` from the Sync chapter fits. `SeqCst` is the strictest memory ordering, and the safe
default when you don't want to think about orderings.

The test sends a request, gives up after 5 ms, and checks that the store was told:

```rust
#[tokio::test]
async fn tells_store_to_cancel_work_if_request_is_cancelled() {
    // given
    let store = Arc::new(SpyStore::new("hello, world"));
    let app = server(Arc::clone(&store));

    // when the client gives up after 5ms
    let response = tokio::time::timeout(Duration::from_millis(5), app.oneshot(request())).await;

    // then
    assert!(response.is_err(), "the request should have been cancelled");
    assert!(
        store.cancelled.load(Ordering::SeqCst),
        "store was not told to cancel"
    );
}
```

We keep one `Arc` to the store for ourselves, so we can look at it after the server is done with
it. `timeout` returns `Err(Elapsed)` when the time ran out, which is our proof that the request
really was cancelled, and not just quick.

### Try to run the test

```text
---- tests::tells_store_to_cancel_work_if_request_is_cancelled stdout ----

thread 'tests::tells_store_to_cancel_work_if_request_is_cancelled' panicked at src/lib.rs:106:15:
store was not told to cancel
```

### Write enough code to make it pass

Let's be disciplined and do the least we can:

```rust
async fn handler<S: Store>(State(store): State<Arc<S>>) -> String {
    store.cancel();
    store.fetch().await
}
```

The new test passes. But cancelling *every* request can't be right, and nothing caught it. That's
the value of writing the smallest thing: it shows us a gap in our tests. The happy-path test should
check that the store was *not* cancelled:

```rust
// then
let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
assert_eq!(body, data);
assert!(
    !store.cancelled.load(Ordering::SeqCst),
    "store was told to cancel"
);
```

```text
---- tests::returns_data_from_store stdout ----

thread 'tests::returns_data_from_store' panicked at src/lib.rs:93:15:
store was told to cancel
```

Good, now we're forced to do it properly. Here's the puzzle: the handler should call `cancel` *when
it gets dropped*. But a dropped future never runs another line of its code. There's no "after the
`.await`" for it.

What *does* run when a future is dropped are the destructors of everything it holds, the `Drop`
implementations you met in the ownership chapter. So we give the handler a guard that calls
`cancel` from its `drop`, and switch the guard off once the store has answered:

```rust
async fn handler<S: Store>(State(store): State<Arc<S>>) -> String {
    let guard = CancelOnDrop::new(store.as_ref());
    let data = store.fetch().await;
    guard.disarm();
    data
}

/// Tells the store to cancel when dropped, unless it was disarmed first.
///
/// If the client goes away, axum drops the handler's future in the middle of
/// `fetch().await`, and with it this guard.
struct CancelOnDrop<'a, S: Store> {
    store: &'a S,
    armed: bool,
}

impl<'a, S: Store> CancelOnDrop<'a, S> {
    fn new(store: &'a S) -> Self {
        Self { store, armed: true }
    }

    fn disarm(mut self) {
        self.armed = false;
    }
}

impl<S: Store> Drop for CancelOnDrop<'_, S> {
    fn drop(&mut self) {
        if self.armed {
            self.store.cancel();
        }
    }
}
```

- `CancelOnDrop` borrows the store, so it carries a lifetime `'a`: the guard can't outlive the
  store it points to.
- `disarm` takes `self` by value. The guard is consumed, so its `drop` runs right there, with
  `armed` set to `false`, and does nothing.
- If the future is dropped while waiting in `fetch().await`, `disarm` is never reached. The guard
  is dropped while still armed, and the store is told to cancel.

Both tests pass.

> **Coming from Go:** the Go version starts `Fetch` in a goroutine and uses `select` to wait for
> either the data or `ctx.Done()`. In Rust, being dropped *is* the "done" signal, and a guard with a
> `Drop` implementation is how you react to it.

### Refactor

The checks on the spy are a bit noisy. Let's move them into assertion methods on the spy itself:

```rust
impl SpyStore {
    #[track_caller]
    fn assert_was_cancelled(&self) {
        assert!(
            self.cancelled.load(Ordering::SeqCst),
            "store was not told to cancel"
        );
    }

    #[track_caller]
    fn assert_was_not_cancelled(&self) {
        assert!(
            !self.cancelled.load(Ordering::SeqCst),
            "store was told to cancel"
        );
    }
}
```

Now the tests end with `store.assert_was_not_cancelled();` and `store.assert_was_cancelled();`.
Thanks to `#[track_caller]`, a failure still points at the line in the test.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context/v2).

## Passing a token instead

This works, but think about where it leads:

- The store is shared by *all* requests. When one client gives up, `cancel()` doesn't say *which*
  fetch to stop. With a hundred requests in flight, that's a real problem.
- If the store depends on other slow things, it has to pass the cancellation on by hand, and each of
  those needs a `cancel` method too.
- The handler has to know about the store's cancellation protocol.

A better shape is to give each fetch **its own cancellation signal**, which the store can check and
pass on to whatever it calls. That's what `CancellationToken` from `tokio-util` is:

- `CancellationToken::new()` creates one. Clones are cheap, and all clones share the same state:
  cancel one, and all of them are cancelled.
- `token.cancel()` cancels it. `token.is_cancelled()` asks, and `token.cancelled()` is a future that
  completes once it's cancelled, perfect for a `select!` branch.
- `token.child_token()` creates a token that is cancelled when its parent is, but can also be
  cancelled on its own. That lets a store hand its dependencies their own token, forming a tree.
- `token.drop_guard()` turns a token into a guard that cancels it when dropped. That's our
  `CancelOnDrop`, ready-made.

> **Coming from Go:** a `CancellationToken` is the cancellation half of `context.Context`.
> `child_token()` works like `context.WithCancel(parent)`, and `cancelled()` like `ctx.Done()`.

### Write the test first

`fetch` now takes a token, and returns an error if it was cancelled before it finished. `cancel` is
gone:

```rust
/// Why a store could not deliver its data.
#[derive(Debug, PartialEq)]
pub enum StoreError {
    /// The token passed to [`Store::fetch`] was cancelled before the data was ready.
    Cancelled,
}

/// Where the server gets its data from, for example a database.
pub trait Store: Send + Sync + 'static {
    /// Fetches the data, giving up with [`StoreError::Cancelled`] once `token` is cancelled.
    fn fetch(
        &self,
        token: CancellationToken,
    ) -> impl Future<Output = Result<String, StoreError>> + Send;
}
```

`StoreError` also gets `Display` and `std::error::Error` implementations, like `RacerError` in the
Select chapter.

The spy now behaves like a real store that respects its token. It builds the response slowly, one
character every 10 ms, and stops as soon as the token is cancelled:

```rust
/// A store that builds its response slowly, one character every 10ms,
/// and remembers the token it was given.
struct SpyStore {
    response: String,
    token: Mutex<Option<CancellationToken>>,
}

impl Store for SpyStore {
    async fn fetch(&self, token: CancellationToken) -> Result<String, StoreError> {
        *self.token.lock().unwrap() = Some(token.clone());

        let mut result = String::new();
        for c in self.response.chars() {
            tokio::select! {
                _ = token.cancelled() => return Err(StoreError::Cancelled),
                _ = tokio::time::sleep(Duration::from_millis(10)) => result.push(c),
            }
        }
        Ok(result)
    }
}
```

The `select!` from the Select chapter is back: each step races "the next character is ready"
against "the token was cancelled". This is the pattern to use whenever you write a function that
accepts a token.

Notice what the spy records, though: not "I noticed the cancellation", but *the token it was given*.
Why? In our test, the client gives up, and the handler future is dropped, and the spy's `fetch`
future with it. It never gets to run its `select!` branch. That's drop-cancellation doing its job
again. What the *handler* promises is "the token I hand to the store is cancelled when the request
goes away", so that's what the test checks:

```rust
impl SpyStore {
    fn new(response: &str) -> Self {
        Self {
            response: response.to_string(),
            token: Mutex::new(None),
        }
    }

    fn was_cancelled(&self) -> bool {
        let token = self.token.lock().unwrap();
        token.as_ref().is_some_and(CancellationToken::is_cancelled)
    }

    #[track_caller]
    fn assert_was_cancelled(&self) {
        assert!(self.was_cancelled(), "store was not told to cancel");
    }

    #[track_caller]
    fn assert_was_not_cancelled(&self) {
        assert!(!self.was_cancelled(), "store was told to cancel");
    }
}
```

`is_some_and` checks that there is a token and that it was cancelled. A store that never received
a token wasn't told anything.

The tests barely change. The cancellation test now also says what the missing response means:

```rust
#[tokio::test]
async fn tells_store_to_cancel_work_if_request_is_cancelled() {
    // given
    let store = Arc::new(SpyStore::new("hello, world"));
    let app = server(Arc::clone(&store));

    // when the client gives up after 5ms
    let response = tokio::time::timeout(Duration::from_millis(5), app.oneshot(request())).await;

    // then
    assert!(response.is_err(), "a response should not have been written");
    store.assert_was_cancelled();
}
```

> **Coming from Go:** the Go version needs a hand-written `SpyResponseWriter` to prove that nothing
> was written after the cancellation. In Rust, a handler whose future was dropped can't produce a
> response at all, so `response.is_err()` covers it.

### Try to run the test

```text
error[E0061]: this method takes 1 argument but 0 arguments were supplied
  --> src/lib.rs:44:11
   |
44 |     store.fetch().await
   |           ^^^^^-- argument #1 of type `CancellationToken` is missing
   |
help: provide the argument
   |
44 |     store.fetch(/* CancellationToken */).await
   |                 +++++++++++++++++++++++

error[E0308]: mismatched types
  --> src/lib.rs:44:5
   |
44 |     store.fetch().await
   |     ^^^^^^^^^^^^^^^^^^^ expected `String`, found `Result<String, StoreError>`
```

### Make it compile, then watch it fail

Add `tokio-util` to the dependencies, delete `CancelOnDrop`, and give the store a fresh token:

```rust
async fn handler<S: Store>(State(store): State<Arc<S>>) -> Result<String, StatusCode> {
    let token = CancellationToken::new();
    store
        .fetch(token)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}
```

The handler returns a `Result` now. axum turns `Ok(text)` into a normal response, and `Err(status)`
into an empty response with that status code. More on that choice below.

```text
---- tests::tells_store_to_cancel_work_if_request_is_cancelled stdout ----

thread 'tests::tells_store_to_cancel_work_if_request_is_cancelled' panicked at src/lib.rs:135:15:
store was not told to cancel
```

Of course: nobody ever cancels that token.

### Write enough code to make it pass

The same trick as before, but now it comes with the token:

```rust
async fn handler<S: Store>(State(store): State<Arc<S>>) -> Result<String, StatusCode> {
    let token = CancellationToken::new();
    // If the client goes away, axum drops this future while it waits for the store,
    // and dropping the guard cancels the token.
    let guard = token.clone().drop_guard();
    let result = store.fetch(token).await;
    guard.disarm();

    result.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}
```

`drop_guard()` consumes a token, so we give it a clone and pass the original to the store.
`disarm()` switches the guard off and hands the token back, which we don't need.

Both tests pass. The handler no longer knows anything about *how* the store stops. It hands over a
token and makes sure the token gets cancelled when the request goes away. Everything else is the
store's business.

What about the error branch? With this handler, the store can only report `Cancelled` if its token
was cancelled, and that only happens when the handler is already gone, so no client will ever see
that 503. The compiler still makes us decide what an error turns into, and that's a good thing: the
day `StoreError` gets a variant like `DatabaseDown`, this is the line where you'll map it to a status
code, with a test to go with it.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/context/v3).

## When do you need a token?

In this chapter, dropping did all the stopping, and the token was mainly a message to the store.
Here's when a token does work that dropping can't:

- **Work that runs outside the future.** A task started with `tokio::spawn`, a blocking job in
  `tokio::task::spawn_blocking`, a thread: dropping the future that started them doesn't stop them.
  Give them a token and have them check `is_cancelled()` between steps, or `select!` on
  `cancelled()`.
- **Stopping at a safe point.** A dropped future stops at whichever `.await` it was waiting on. If
  it was between two steps that belong together, such as "write to the database" and "write to the
  audit log", the second step simply never happens. With a token, the code decides where it's safe
  to stop.
- **Shutting down.** One token for the whole server, cancelled when the process should stop, with
  child tokens for the work below it. axum's `serve(...).with_graceful_shutdown(...)` takes a future,
  and `token.cancelled_owned()` is exactly that.

## Don't overdo it

Go asks you to pass a `ctx` to almost every function. In Rust, don't add a token "just in case".
Most async code needs no token at all, because being dropped already stops it at the next `.await`.
Add a `CancellationToken` parameter where one of the cases above applies, and nowhere else. Then a
token in a function signature tells the reader something: *this function does work that has to be
told when to stop.*

Also notice what a `CancellationToken` *can't* do: carry data. Go's `context.Context` doubles as a
bag of request-scoped values (`ctx.Value(key)`), which are untyped, invisible in function signatures
and easy to break by changing a key somewhere else. If a function needs a user ID or a database
handle, give it a parameter with a proper type, so the compiler can check every call. For
information that's useful everywhere but needed nowhere, such as a trace ID for logs, Rust has
dedicated tools like the [tracing](https://docs.rs/tracing) crate's spans, which keep it out of your
business logic.

## Wrapping up

### What we covered

- In async Rust, **dropping a future cancels it**. When a client disconnects, axum drops the
  handler's future, and everything it was awaiting stops too.
- Code can't run "after" it has been dropped, but **destructors** do run. A guard with a `Drop`
  implementation is how you react to cancellation.
- `CancellationToken` from tokio-util is the explicit signal: create one per piece of work, pass it
  down, cancel it with `cancel()` or a `drop_guard()`, and listen to it with `is_cancelled()` or
  `select!` on `cancelled()`. `child_token()` builds trees of them.
- A trait method that returns a future for a multi-threaded server is best written as
  `fn …(…) -> impl Future<Output = …> + Send`. Implementations can still use `async fn`.
- `tower::ServiceExt::oneshot` tests an axum `Router` without a network, and wrapping it in
  `tokio::time::timeout` simulates a client who gives up.

### TDD

- The minimal implementation, cancelling every request, exposed a missing assertion in the
  happy-path test. Small steps find gaps like that.
- When the design moved from "call `cancel()`" to "pass a token", the tests moved with it, but what
  they checked stayed the same: data comes back when all is well, and the store is told when the
  client leaves.
- Test the promise each layer makes. The handler promises to cancel the token, so that's what its
  test checks. How a store reacts to its token belongs in the store's own tests.
