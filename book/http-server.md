# HTTP server

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server)**

A friend runs a small poker league and wants to know who's winning. She asks for a web server that
counts how many games each player has won, with two endpoints:

- `GET /players/{name}` answers with the number of wins for that player.
- `POST /players/{name}` records one more win for that player.

In this chapter we'll build that server one small test at a time. Along the way you'll get a proper
introduction to [axum](https://docs.rs/axum), the web framework we used for a few test servers in
earlier chapters without really explaining it.

> **About the crate names:** every step of this chapter is its own crate, so the library in
> `code/http-server/v3` is called `http_server_v3` and you'll see `use http_server_v3::…` in binaries
> and tests. The Go book's import paths end in `/v3` for the same reason. In a real project you'd have
> one crate with a sensible name, something like `poker`.

## Staying out of the red

You know the loop by now: write a failing test, make it pass, tidy up. This chapter leans hard on one
part of it: getting from red to green **quickly**, even if the code that gets you there is
embarrassing. Hard-coded answers and `if` statements that only handle the cases in front of you are
all fine while the bar is red. Once it's green, you clean up with the tests watching your back.

Why be so strict about it? Every change you make while a test is failing is a change you can't check.
Pile up a few of those and you no longer know which one broke things. Small steps keep you close to
working code, and if you get lost you can throw away a few minutes of work instead of an afternoon.

## GET or POST first?

There's a small puzzle here. To test `GET` we need a player with some wins stored somewhere. To test
`POST` we'd like to read the score back, which needs `GET`. Each endpoint seems to need the other one.

Test doubles get us out of this:

- The `GET` handler will ask a `PlayerStore` for scores. `PlayerStore` will be a **trait**, so the
  tests can hand the server a stub with made-up scores, long before any real storage exists.
- For `POST` we can use a **spy** store that records which players it was told about. Then we can
  check the handler without ever reading a score back.
- To get working software quickly we'll write a simple in-memory store at the end, and check that
  everything fits together with an integration test.

## A quick tour of axum

Rust's standard library has no HTTP server, so we use a crate. axum is a popular choice. It runs on
the tokio runtime you already know and is built from a handful of ideas:

- A **handler** is an `async fn`. It returns anything that can be turned into an HTTP response:
  a string, a status code, JSON, or a tuple or `Result` of those. The trait behind this is
  [`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html).
- A [`Router`](https://docs.rs/axum/latest/axum/struct.Router.html) maps paths and HTTP methods to
  handlers: `Router::new().route("/players/{name}", get(show_score))`.
- **Extractors** are handler parameters that pull pieces out of the request, such as part of the path
  or shared application state. axum looks at the parameter types and fills them in for you.

A `Router` is also a [tower](https://docs.rs/tower) `Service`: something that takes a request and
asynchronously returns a response. That last point matters for testing, as you're about to see.

Add the dependencies to `Cargo.toml`:

```toml
[dependencies]
axum = { workspace = true }
tokio = { workspace = true }

[dev-dependencies]
http-body-util = { workspace = true }
tower = { workspace = true }
```

(In your own project you'd write version numbers here, for example `axum = "0.8"`. The book's
workspace pins every version in one place.)

## Write the test first

The first test asks for Pepper's score and expects `20`. That number is pulled out of thin air, and
that's fine: a hard-coded answer is the quickest way to get the plumbing in place. Later tests will
force us to replace it with something real.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn returns_peppers_score() {
        // given
        let app = player_server();
        let request = Request::get("/players/Pepper").body(Body::empty()).unwrap();

        // when
        let response = app.oneshot(request).await.unwrap();

        // then
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body, "20");
    }
}
```

There's a lot in these few lines:

- `player_server()` doesn't exist yet. It will build our `Router`.
- `Request::get(...)` starts building an HTTP request. `.body(Body::empty())` finishes it with an
  empty body. Building can fail (for example with an invalid URI), so it returns a `Result`, and in
  a test `unwrap()` is fine.
- `oneshot` comes from `tower::ServiceExt`. It sends **one** request through a service and gives back
  the response. No port is opened and no network is involved: the request goes straight into the
  router, just like a function call. The router's error type can never actually occur, so
  `unwrap()` is safe.
- A response body arrives as a stream of chunks. `collect()` from `http_body_util::BodyExt` waits for
  all of them, and `to_bytes()` glues them together.
- The test is `async` because handlers are, so it runs on tokio with `#[tokio::test]`.

> **Coming from Go:** `oneshot` plays the role of calling `ServeHTTP` with an
> `httptest.NewRecorder()`. You test the real routing and handlers in memory, without starting a
> server.

## Try to run the test

```text
error[E0425]: cannot find function `player_server` in this scope
  --> src/lib.rs:12:19
   |
12 |         let app = player_server();
   |                   ^^^^^^^^^^^^^ not found in this scope
```

## Make it compile, then watch it fail

A router with no routes at all is enough to compile:

```rust
use axum::Router;

pub fn player_server() -> Router {
    Router::new()
}
```

```text
thread 'tests::returns_peppers_score' (28287408) panicked at src/lib.rs:26:9:
assertion `left == right` failed
  left: b""
 right: "20"
```

The `b""` is how an empty run of bytes is printed. A router that knows no routes answers every
request with `404 Not Found` and an empty body, which is exactly what we got.

## Write enough code to make it pass

```rust
use axum::Router;
use axum::routing::get;

/// Builds the routes of our player server.
pub fn player_server() -> Router {
    Router::new().route("/players/{name}", get(show_score))
}

async fn show_score() -> &'static str {
    "20"
}
```

- `"/players/{name}"` is a route with a **path parameter**: `{name}` matches any single path segment.
  We don't read it yet.
- `get(show_score)` says: send `GET` requests on this path to the `show_score` handler.
- `show_score` is an ordinary `async fn` that returns a string. axum turns that into a `200 OK`
  response with the text as its body.

The test passes.

## Complete the scaffolding

We have a passing test, but no program. Let's wire this up so we can run it. That's not just for
fun: as the design changes over the next chapters we want `main` to change along with it, so that
we always have something that really works.

Add `src/main.rs`:

```rust
use http_server_v1::player_server;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server()).await
}
```

- A crate can have a library (`src/lib.rs`) and a binary (`src/main.rs`) side by side. The binary
  uses the library like any other crate, by its name.
- `TcpListener::bind` opens the port. It fails if the port is already taken, and `?` hands that error
  back to whoever called `main`, which prints it and exits.
- `axum::serve` accepts connections and runs every request through the router, each one in its own
  tokio task. It only returns if something goes wrong.

Run it with `cargo run` and, in another terminal:

```sh
curl http://localhost:5000/players/Pepper
```

You'll see `20`. Not very useful yet, but it's a real web server.

> **Coming from Go:** `axum::serve(listener, router)` is the counterpart of
> `http.ListenAndServe(":5000", handler)`. There's no need for an adapter like `http.HandlerFunc`,
> because any `async fn` with suitable parameters and return type already is a handler.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v1).

## Write the test first

Now let's break the hard-coded value with a second player:

```rust
#[tokio::test]
async fn returns_floyds_score() {
    // given
    let app = player_server();
    let request = Request::get("/players/Floyd").body(Body::empty()).unwrap();

    // when
    let response = app.oneshot(request).await.unwrap();

    // then
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body, "10");
}
```

You might be itching to design a proper storage layer now. Resist it for one more step. The smallest
thing that breaks our constant is a different name, so that's all we test.

## Try to run the test

```text
test tests::returns_peppers_score ... ok
test tests::returns_floyds_score ... FAILED

thread 'tests::returns_floyds_score' (28298905) panicked at src/lib.rs:45:9:
assertion `left == right` failed
  left: b"20"
 right: "10"
```

## Write enough code to make it pass

The handler has to look at the name in the URL. That's what the `Path` extractor is for:

```rust
use axum::extract::Path;

async fn show_score(Path(name): Path<String>) -> &'static str {
    if name == "Pepper" {
        return "20";
    }

    if name == "Floyd" {
        return "10";
    }

    ""
}
```

`Path<String>` tells axum to take the `{name}` segment of the matched route and hand it to us as a
`String`. The parameter is written as a pattern, `Path(name)`, which unpacks the extractor right in
the function signature so the body can use `name` directly. If you had two parameters in the route,
you'd write `Path((a, b)): Path<(String, String)>`.

Notice where this test led us. We were thinking about storage, but the next thing the code actually
needed was to read the URL. Tests are good at pointing out the next small step.

## Refactor

The handler mixes two jobs: dealing with HTTP and knowing scores. Pull the scores into their own
function:

```rust
async fn show_score(Path(name): Path<String>) -> &'static str {
    get_player_score(&name)
}

fn get_player_score(name: &str) -> &'static str {
    match name {
        "Pepper" => "20",
        "Floyd" => "10",
        _ => "",
    }
}
```

The tests repeat themselves too. Tests deserve the same care as production code, so add helpers for
building requests and reading bodies:

```rust
#[tokio::test]
async fn returns_peppers_score() {
    let app = player_server();

    let response = send(app, new_get_score_request("Pepper")).await;

    assert_eq!(body_text(response).await, "20");
}

#[tokio::test]
async fn returns_floyds_score() {
    let app = player_server();

    let response = send(app, new_get_score_request("Floyd")).await;

    assert_eq!(body_text(response).await, "10");
}

fn new_get_score_request(name: &str) -> Request<Body> {
    Request::get(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}

async fn send(app: Router, request: Request<Body>) -> Response<Body> {
    app.oneshot(request).await.unwrap()
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}
```

(`Response` is imported from `axum::http` alongside `Request`.) Comparing `String`s also gives
friendlier failure messages than comparing bytes.

### Introducing `PlayerStore`

Still, a web server that knows scores by heart is wrong. The refactoring made the seam visible:
`get_player_score` is exactly the job we want to hand to someone else. Turn it into a trait:

```rust
pub trait PlayerStore {
    fn get_player_score(&self, name: &str) -> u32;
}
```

Wins can't be negative, so the score is a `u32`.

The handlers need to reach the store. In axum, things every handler can use live in the router's
**state**. You add the state with `with_state`, and a handler asks for it with the `State`
extractor:

```rust
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::routing::get;

pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/players/{name}", get(show_score))
        .with_state(store)
}

async fn show_score(State(store): State<Arc<dyn PlayerStore>>, Path(name): Path<String>) -> String {
    store.get_player_score(&name).to_string()
}
```

Why `Arc<dyn PlayerStore>`?

- `dyn PlayerStore` is a **trait object**: "some type that implements `PlayerStore`, decided at
  runtime". The tests will pass a stub and `main` a real store, and `player_server` doesn't need to
  know which. We could make `player_server` generic instead, but then every handler would need a
  type parameter too. A trait object keeps things simple.
- axum **clones** the state for every request it handles. Cloning a whole store for each request
  would be wrong (each copy would have its own data) and slow. Cloning an `Arc` only copies a pointer
  and bumps a reference count, so every request shares the one store.

Let's see what the compiler thinks.

```text
error[E0277]: `dyn PlayerStore` cannot be shared between threads safely
   --> src/lib.rs:12:5
    |
 12 |     Router::new()
    |     ^^^^^^^^^^^^^ `dyn PlayerStore` cannot be shared between threads safely
    |
    = help: the trait `Sync` is not implemented for `dyn PlayerStore`
    = note: required for `Arc<dyn PlayerStore>` to implement `Send`
note: required by a bound in `Router::<S>::new`
    |
138 | impl<S> Router<S>
139 | where
140 |     S: Clone + Send + Sync + 'static,
    |                ^^^^ required by this bound in `Router::<S>::new`

error[E0277]: `dyn PlayerStore` cannot be sent between threads safely
   --> src/lib.rs:12:5
    |
 12 |     Router::new()
    |     ^^^^^^^^^^^^^ `dyn PlayerStore` cannot be sent between threads safely
    |
    = help: the trait `Send` is not implemented for `dyn PlayerStore`
    = note: required for `Arc<dyn PlayerStore>` to implement `Send`
```

(There's a third, noisier error about `Handler` that comes from the same cause.)

### `Send` and `Sync`

axum runs on tokio's multi-threaded runtime. Two requests can be handled at the same moment on two
different threads, and both will use the store. Rust won't let that happen unless the type promises
it's safe, and it makes those promises with two marker traits:

- `Send`: a value of this type may be **moved** to another thread.
- `Sync`: a value of this type may be **shared** between threads, through `&` references, at the
  same time.

Most types get these automatically: a struct made only of `Send` and `Sync` parts is itself `Send`
and `Sync`. That's why you rarely write them. But a trait object hides the concrete type. The
compiler only knows "something that implements `PlayerStore`", and that something might be a type
that isn't safe to share. `Arc<T>` is only `Send` when `T` is `Send + Sync`, and axum's
`S: Clone + Send + Sync + 'static` bound on the state passes the requirement on to us.

There are two ways to make the promise. You can put it on the trait object everywhere you use it:
`Arc<dyn PlayerStore + Send + Sync>`. Or you can make it part of the trait itself, with
**supertraits**:

```rust
/// Stores score information about players.
///
/// The server shares one store between many requests running on different
/// threads, so every store must be `Send + Sync`.
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> u32;
}
```

`PlayerStore: Send + Sync` reads "to be a `PlayerStore`, a type must also be `Send` and `Sync`". Every
store we'll ever write is meant to sit behind this server, so this is part of the contract, and it
means we can write the shorter `Arc<dyn PlayerStore>` everywhere. If someone writes a store that
isn't thread-safe, the compiler will tell them so where they implement the trait.

The library compiles now, but the tests don't:

```text
error[E0061]: this function takes 1 argument but 0 arguments were supplied
  --> src/lib.rs:31:19
   |
31 |         let app = player_server();
   |                   ^^^^^^^^^^^^^-- argument #1 of type `Arc<(dyn PlayerStore + 'static)>` is missing
```

> **Coming from Go:** in the Go version of this step the tests compile, then crash with a nil pointer
> dereference because nobody passed a store in. Rust has no nil: you can't build the server without a
> store, so the compiler makes us write the stub before anything runs.

So let's write a stub. A `HashMap` is all it needs:

```rust
use std::collections::HashMap;

struct StubPlayerStore {
    scores: HashMap<String, u32>,
}

impl PlayerStore for StubPlayerStore {
    fn get_player_score(&self, name: &str) -> u32 {
        self.scores.get(name).copied().unwrap_or(0)
    }
}

fn stub_store() -> Arc<StubPlayerStore> {
    Arc::new(StubPlayerStore {
        scores: HashMap::from([("Pepper".to_string(), 20), ("Floyd".to_string(), 10)]),
    })
}
```

`get` returns an `Option<&u32>`: maybe a reference to a score. `copied()` turns that into an
`Option<u32>`, and for now we treat a missing player as `0`.

The tests build the server with the stub:

```rust
#[tokio::test]
async fn returns_peppers_score() {
    let app = player_server(stub_store());

    let response = send(app, new_get_score_request("Pepper")).await;

    assert_eq!(body_text(response).await, "20");
}
```

`stub_store()` returns an `Arc<StubPlayerStore>`, but `player_server` wants an
`Arc<dyn PlayerStore>`. Rust converts one into the other for us, because `StubPlayerStore` implements
the trait. The tests pass again, and they read better than before: *given a store with these scores,
the server answers with them*.

### Run the application

The tests are happy, but `main` no longer compiles: it needs a store too. We have no real storage
yet, so for now `main.rs` gets a placeholder that gives everyone the same score:

```rust
use std::sync::Arc;

use http_server_v2::{PlayerStore, player_server};
use tokio::net::TcpListener;

/// A placeholder store until we have a real one.
struct InMemoryPlayerStore;

impl PlayerStore for InMemoryPlayerStore {
    fn get_player_score(&self, _name: &str) -> u32 {
        123
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let store = Arc::new(InMemoryPlayerStore);
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
```

Run it and every player has won 123 games. Not great, but it runs, and we know exactly which part is
fake.

We could carry on with `POST` now, but we're already in the `GET` handler, so let's first deal with
players the store has never heard of.

## Write the test first

```rust
#[tokio::test]
async fn returns_404_on_missing_players() {
    let app = player_server(stub_store());

    let response = send(app, new_get_score_request("Apollo")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
```

`StatusCode` lives in `axum::http`, next to `Request`.

## Try to run the test

```text
test tests::returns_404_on_missing_players ... FAILED

thread 'tests::returns_404_on_missing_players' (28300685) panicked at src/lib.rs:70:9:
assertion `left == right` failed
  left: 200
 right: 404
```

## Write enough code to make it pass

Here's the laziest thing that could possibly work. A handler can return a tuple of a status code and
a body:

```rust
async fn show_score(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> (StatusCode, String) {
    let score = store.get_player_score(&name);

    (StatusCode::NOT_FOUND, score.to_string())
}
```

Every response is now a 404, which is clearly wrong. And yet **all three tests pass**.

This is why "write the minimum" is worth taking literally, even when it feels silly. The minimal
change showed us a gap: the first two tests never checked the status code, so they'd be happy with a
404 that carries the right number. Let's close that gap with a helper and use it in every test:

```rust
#[tokio::test]
async fn returns_peppers_score() {
    let app = player_server(stub_store());

    let response = send(app, new_get_score_request("Pepper")).await;

    assert_status(&response, StatusCode::OK);
    assert_eq!(body_text(response).await, "20");
}

#[track_caller]
fn assert_status(response: &Response<Body>, want: StatusCode) {
    assert_eq!(response.status(), want, "did not get correct status");
}
```

```text
---- tests::returns_peppers_score stdout ----

thread 'tests::returns_peppers_score' (28301909) panicked at src/lib.rs:58:9:
assertion `left == right` failed: did not get correct status
  left: 404
 right: 200

---- tests::returns_floyds_score stdout ----

thread 'tests::returns_floyds_score' (28301908) panicked at src/lib.rs:68:9:
assertion `left == right` failed: did not get correct status
  left: 404
 right: 200
```

Good, now they fail for the right reason. To fix them, the handler must tell a missing player apart
from one with a score. Right now it can't: the store returns `0` for both. We could treat `0` as
"missing", but a new player who hasn't won yet also has zero wins, and squeezing two meanings into
one number is how bugs are born.

Rust has a type for "there might be a value": `Option`. Let the store say what it knows:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
}
```

The compiler now points at every implementation that doesn't match:

```text
error[E0053]: method `get_player_score` has an incompatible type for trait
  --> src/lib.rs:42:51
   |
42 |         fn get_player_score(&self, name: &str) -> u32 {
   |                                                   ^^^ expected `Option<u32>`, found `u32`
   |
note: type in trait
  --> src/lib.rs:9:47
   |
 9 |     fn get_player_score(&self, name: &str) -> Option<u32>;
   |                                               ^^^^^^^^^^^
```

The stub gets simpler (`self.scores.get(name).copied()` is already an `Option<u32>`), the placeholder
in `main.rs` returns `Some(123)`, and the handler can finally decide:

```rust
async fn show_score(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> (StatusCode, String) {
    match store.get_player_score(&name) {
        Some(score) => (StatusCode::OK, score.to_string()),
        None => (StatusCode::NOT_FOUND, String::new()),
    }
}
```

All green.

## Refactor

axum knows how to turn a `Result` into a response too: `Ok` uses the success value, `Err` uses the
error value. That lets us write the handler as a little pipeline:

```rust
async fn show_score(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> Result<String, StatusCode> {
    store
        .get_player_score(&name)
        .map(|score| score.to_string())
        .ok_or(StatusCode::NOT_FOUND)
}
```

`map` turns `Some(20)` into `Some("20")` and leaves `None` alone. `ok_or` turns `Some` into `Ok` and
`None` into `Err(StatusCode::NOT_FOUND)`. Run the tests to check nothing changed.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v2).

## Storing scores

The store can hand out scores, so it's time to tell it about new wins.

## Write the test first

```rust
#[tokio::test]
async fn returns_accepted_on_post() {
    let app = player_server(stub_store());

    let response = send(app, new_post_win_request("Pepper")).await;

    assert_status(&response, StatusCode::ACCEPTED);
}

fn new_post_win_request(name: &str) -> Request<Body> {
    Request::post(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}
```

We start by checking only the status code. `202 Accepted` says "got it, we're dealing with it". It
gets a second kind of request flowing through the server before we worry about what it does.

## Try to run the test

```text
thread 'tests::returns_accepted_on_post' (28321981) panicked at src/lib.rs:96:9:
assertion `left == right` failed: did not get correct status
  left: 405
 right: 202
```

`405 Method Not Allowed`: axum knows the path, but we only told it how to handle `GET` there, so it
turns the `POST` away for us.

## Write enough code to make it pass

Method routers chain. Add a `POST` handler to the same route:

```rust
pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/players/{name}", get(show_score).post(process_win))
        .with_state(store)
}

async fn process_win() -> StatusCode {
    StatusCode::ACCEPTED
}
```

A bare `StatusCode` is a valid response too: that status and an empty body.

## Refactor

Nothing to do. Each method already has its own small handler, so there's no `match` on the request
method to untangle.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v3).

## Write the test first

Next we check that a `POST` tells the store about the win. The stub becomes a **spy** that remembers
every name passed to `record_win`. Rename the test too, since it now checks more than the status:

```rust
use std::sync::Mutex;

#[derive(Default)]
struct StubPlayerStore {
    scores: HashMap<String, u32>,
    win_calls: Mutex<Vec<String>>,
}

impl StubPlayerStore {
    fn win_calls(&self) -> Vec<String> {
        self.win_calls.lock().unwrap().clone()
    }
}

impl PlayerStore for StubPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        self.win_calls.lock().unwrap().push(name.to_string());
    }
}

#[tokio::test]
async fn records_wins_on_post() {
    // given
    let store = Arc::new(StubPlayerStore::default());
    let app = player_server(store.clone());

    // when
    let response = send(app, new_post_win_request("Pepper")).await;

    // then
    assert_status(&response, StatusCode::ACCEPTED);
    assert_eq!(store.win_calls().len(), 1, "wrong number of calls to record_win");
}
```

A few things are worth a closer look:

- `record_win` takes `&self`, not `&mut self`: the server only ever has a shared `Arc` to the store.
  To change the list behind a shared reference the spy wraps it in a `Mutex`. Locking gives us a
  guard we can mutate through, and it's `Sync`, so the spy is still a valid `PlayerStore`.
- The test keeps its own handle to the store. `store.clone()` clones the `Arc`, not the store, so the
  test and the server point at the same spy, and after the request the test can look at what was
  recorded.
- `#[derive(Default)]` gives us an empty spy with `StubPlayerStore::default()`. `stub_store()` now
  fills in the scores and takes everything else from the default with the struct update syntax:
  `StubPlayerStore { scores: …, ..Default::default() }`.

## Try to run the test

```text
error[E0407]: method `record_win` is not a member of trait `PlayerStore`
  --> src/lib.rs:67:9
   |
67 | /         fn record_win(&self, name: &str) {
68 | |             self.win_calls.lock().unwrap().push(name.to_string());
69 | |         }
   | |_________^ not a member of trait `PlayerStore`
```

## Make it compile, then watch it fail

The test has told us that a store needs a way to record wins, so add the method to the trait:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
}
```

Now the placeholder in `main.rs` is incomplete:

```text
error[E0046]: not all trait items implemented, missing: `record_win`
 --> src/main.rs:9:1
  |
9 | impl PlayerStore for InMemoryPlayerStore {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `record_win` in implementation
```

Give it a `record_win` that does nothing: `fn record_win(&self, _name: &str) {}`. Now it compiles and
the test fails properly:

```text
thread 'tests::records_wins_on_post' (28338909) panicked at src/lib.rs:120:9:
assertion `left == right` failed: wrong number of calls to record_win
  left: 0
 right: 1
```

## Write enough code to make it pass

The handler can use the state just like `show_score` does:

```rust
async fn process_win(State(store): State<Arc<dyn PlayerStore>>) -> StatusCode {
    store.record_win("Bob");
    StatusCode::ACCEPTED
}
```

Yes, `"Bob"`. The test only counts calls, so this passes. The next test will put a stop to it.

## Write the test first

Check *who* won, not just how many wins were recorded:

```rust
assert_status(&response, StatusCode::ACCEPTED);
assert_eq!(store.win_calls(), vec!["Pepper"]);
```

Comparing the whole list checks the count and the names in one go, and `assert_eq!` prints both
lists when they differ.

## Try to run the test

```text
thread 'tests::records_wins_on_post' (28339159) panicked at src/lib.rs:121:9:
assertion `left == right` failed
  left: ["Bob"]
 right: ["Pepper"]
```

## Write enough code to make it pass

```rust
async fn process_win(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> StatusCode {
    store.record_win(&name);
    StatusCode::ACCEPTED
}
```

## Refactor

The two handlers are short and each does one thing. The `Path` extractor already takes care of
pulling the name out of the URL, so there's no duplicated parsing to remove.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v4).

## Making it work for real

All the tests pass, but the program still doesn't work: the store in `main.rs` makes up scores and
forgets every win. That's fine. By focusing on the handlers first, we found out what the store has
to do (the `PlayerStore` trait) without designing it up front.

We'll store data in a file in a later chapter. For now an in-memory store is enough to have working
software, and an **integration test** will check that the server and that store work together.

Integration tests are useful, but they have costs:

- They're harder to write, because they set up more real parts.
- When one fails it's harder to see why, because the bug could be in any of those parts.
- They're often slower, especially once databases or networks are involved.

So keep most of your tests small and fast, and add a few bigger ones on top. Look up *the test
pyramid* if you want to read more about this balance.

## Write the test first

Rust has a home for tests that use a crate from the outside: the `tests/` folder. Each file in it is
compiled as a separate crate that can only see your library's public items, just like any other user
of the library. Create `tests/server_integration.rs`:

```rust
//! Checks that the server and the in-memory store work together.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use http_server_v5::{InMemoryPlayerStore, player_server};
use tower::ServiceExt;

#[tokio::test]
async fn recording_wins_and_retrieving_them() {
    // given
    let store = Arc::new(InMemoryPlayerStore::new());
    let app = player_server(store);
    let player = "Pepper";

    // when
    for _ in 0..3 {
        app.clone().oneshot(post_win(player)).await.unwrap();
    }
    let response = app.oneshot(get_score(player)).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "3");
}

fn post_win(name: &str) -> Request<Body> {
    Request::post(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}

fn get_score(name: &str) -> Request<Body> {
    Request::get(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}
```

- We record three wins and ignore those responses: their status codes aren't what this test is about.
- `oneshot` consumes the router, so each request gets a clone. Cloning a `Router` is cheap, and every
  clone shares the same state, so all four requests talk to the same store.
- The unit-test helpers live in a `#[cfg(test)]` module inside the library, which this separate test
  crate can't see. So it has its own tiny helpers. We'll find a better home for shared test code in
  the command-line chapter.

## Try to run the test

```text
error[E0432]: unresolved import `http_server_v5::InMemoryPlayerStore`
 --> tests/server_integration.rs:8:22
  |
8 | use http_server_v5::{InMemoryPlayerStore, player_server};
  |                      ^^^^^^^^^^^^^^^^^^^ no `InMemoryPlayerStore` in the root
```

The placeholder lives in `main.rs`, and a test in `tests/` can only use the library. Move it to
`lib.rs`, make it `pub` and give it a `new` function:

```rust
/// A placeholder store until we have a real one.
pub struct InMemoryPlayerStore;

impl InMemoryPlayerStore {
    pub fn new() -> Self {
        InMemoryPlayerStore
    }
}
```

Now the test runs and fails:

```text
thread 'recording_wins_and_retrieving_them' (28345799) panicked at tests/server_integration.rs:26:5:
assertion `left == right` failed
  left: "123"
 right: "3"
```

## Write enough code to make it pass

This time we'll write a bit more code than the failing test strictly asks for, without unit tests of
its own. That's allowed! The integration test still checks the behaviour. If we got stuck we'd go
back to red and drive the store with smaller tests.

The obvious idea is a `HashMap` from names to wins:

```rust
#[derive(Default)]
pub struct InMemoryPlayerStore {
    scores: HashMap<String, u32>,
}

impl PlayerStore for InMemoryPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        self.scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        *self.scores.entry(name.to_string()).or_insert(0) += 1;
    }
}
```

```text
error[E0596]: cannot borrow `self.scores` as mutable, as it is behind a `&` reference
  --> src/lib.rs:63:10
   |
63 |         *self.scores.entry(name.to_string()).or_insert(0) += 1;
   |          ^^^^^^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
   |
help: consider changing this to be a mutable reference in the `impl` method and the `trait` definition
```

The compiler's suggestion would compile, but it isn't what we want: the server shares one store
between many requests, possibly running at the same time on several threads, and a `&mut` can only
exist once. What we need is **interior mutability**: a type that lets us change data behind a shared
reference, safely. We used a `Mutex` in the spy. Here, a
[`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html) fits even better: any number of
readers can hold it at once, but a writer gets it alone. Many requests can read scores in parallel,
and only recording a win has to wait its turn.

```rust
use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

/// Keeps the scores in memory, so they are lost when the program stops.
#[derive(Default)]
pub struct InMemoryPlayerStore {
    scores: RwLock<HashMap<String, u32>>,
}

impl InMemoryPlayerStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PlayerStore for InMemoryPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        let scores = self.scores.read().unwrap_or_else(PoisonError::into_inner);
        scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        let mut scores = self.scores.write().unwrap_or_else(PoisonError::into_inner);
        *scores.entry(name.to_string()).or_insert(0) += 1;
    }
}
```

- `read()` and `write()` return a `Result`, because a lock becomes **poisoned** if a thread panics
  while holding it, as a warning that the data might be half-updated. Our data is a map of counters
  that can't be left in a broken state, so we take the guard anyway with
  `unwrap_or_else(PoisonError::into_inner)`. That also keeps `unwrap()` out of library code.
- `entry(...).or_insert(0)` finds the player's counter, creating it at zero if it's missing, and
  gives us a `&mut u32` to add one to.
- The guards unlock when they go out of scope at the end of each method.

> **Coming from Go:** the Go version of this store starts with a plain map and adds a mutex later,
> after it notices that concurrent requests can crash the program. In Rust the compiler won't accept
> the unprotected version in the first place. A `RefCell` wouldn't get past it either, because it
> isn't `Sync`, and our trait requires `Sync`.

The integration test passes. Update `main.rs` to use the real thing:

```rust
use std::sync::Arc;

use http_server_v5::{InMemoryPlayerStore, player_server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let store = Arc::new(InMemoryPlayerStore::new());
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
```

Run it with `cargo run` and try it out:

```sh
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Pepper
curl -i http://localhost:5000/players/Pepper
curl -i http://localhost:5000/players/Apollo
```

```text
HTTP/1.1 200 OK
content-type: text/plain; charset=utf-8
content-length: 1
date: Thu, 10 Dec 2026 08:28:21 GMT

2
HTTP/1.1 404 Not Found
content-type: text/plain; charset=utf-8
content-length: 0
date: Thu, 10 Dec 2026 08:28:21 GMT
```

A working web service! Of course the scores vanish when you stop the program. To keep them we need
real storage, and the recipe is now clear:

- Pick a storage mechanism (a file, SQLite, Postgres, …).
- Write a new type that implements `PlayerStore` and drive it with tests.
- Plug it into the integration test and check everything still works.
- Finally use it in `main`.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v5).

## Wrapping up

### axum

- A `Router` maps paths and methods to handlers, and it's a tower `Service`, so it can be tested by
  sending it requests directly.
- Handlers are `async fn`s. Their parameters are extractors such as `Path` and `State`, and they
  return anything that implements `IntoResponse`: strings, `StatusCode`s, tuples, `Result`s.
- `tower::ServiceExt::oneshot` plus `http_body_util::BodyExt::collect` let you test routes in memory,
  with no ports and no network.
- `axum::serve` with a tokio `TcpListener` turns the router into a real server.

### Rust

- Shared state in axum must be `Clone + Send + Sync + 'static`. An `Arc<dyn Trait>` is cheap to clone
  and shares one value between all requests.
- `Send` and `Sync` are the compiler's way of tracking what may cross or be shared between threads.
  Supertraits (`trait PlayerStore: Send + Sync`) make thread safety part of a trait's contract.
- Methods that take `&self` can still change data through interior mutability: `Mutex` or `RwLock`.
- `Option` says "there might not be a value" in the type, instead of reserving a magic number for it.

### TDD

- Traits and test doubles let us build the server before any storage existed. The stub provided
  scores, the spy recorded calls, and the tests told us which methods `PlayerStore` needed.
- Getting to green with the smallest possible change can reveal gaps in your tests, as answering
  every request with 404 did.
- Integration tests in `tests/` check that the real parts fit together. Keep them few, and keep most
  tests small and fast.
