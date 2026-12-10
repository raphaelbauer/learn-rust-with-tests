# JSON, routing and embedding

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json)**

[In the previous chapter](http-server.md) we built a web server that records wins and tells you a
player's score. The product owner has been playing with it and wants more: a new endpoint, `/league`,
that lists every player the server knows about, as JSON.

## The code so far

We continue from where the last chapter stopped ([http-server v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-server/v5)). The heart
of it is the `PlayerStore` trait and the function that builds our router:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
}

pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/players/{name}", get(show_score).post(process_win))
        .with_state(store)
}
```

There's also an `InMemoryPlayerStore` that keeps scores in a `RwLock<HashMap<String, u32>>`, a
`main.rs` that serves everything on port 5000, unit tests with a `StubPlayerStore`, and an
integration test in `tests/`.

## Write the test first

We'll start with the smallest step: `/league` exists and answers `200 OK`. No players, no JSON yet.
The existing test module already has a stub store and helpers we can reuse:

```rust
#[tokio::test]
async fn returns_200_on_league() {
    let app = player_server(Arc::new(StubPlayerStore::default()));

    let response = send(app, new_league_request()).await;

    assert_status(&response, StatusCode::OK);
}

fn new_league_request() -> Request<Body> {
    Request::get("/league").body(Body::empty()).unwrap()
}
```

## Try to run the test

```text
thread 'tests::returns_200_on_league' (28423632) panicked at src/lib.rs:157:9:
assertion `left == right` failed: did not get correct status
  left: 404
 right: 200
```

Our router only knows `/players/{name}`, so any other path gets `404 Not Found`.

## Write enough code to make it pass

Add a route and a handler:

```rust
pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/league", get(league))
        .route("/players/{name}", get(show_score).post(process_win))
        .with_state(store)
}

async fn league() -> StatusCode {
    StatusCode::OK
}
```

The test passes.

## Refactor

There's not much code to change, but this is a good moment to look more closely at what the `Router`
does for us, because we'll keep adding routes to it.

- **Matching.** `route` takes a path and a *method router* such as `get(league)` or
  `get(show_score).post(process_win)`. When a request comes in, axum first finds the route whose path
  matches, then the handler for the request's method. The order in which you add routes doesn't
  matter: a fixed segment like `/league` and a parameter like `/players/{name}` can't be confused.
- **Sensible defaults.** A path nobody registered gets `404 Not Found`. A known path with the wrong
  method gets `405 Method Not Allowed`. Both come for free.
- **Built once.** `player_server` builds the router once, when the program starts. Every request then
  goes through that same router. Nothing is set up per request.
- **Routers compose.** A `Router` is a tower `Service`, and you can combine routers with
  [`merge`](https://docs.rs/axum/latest/axum/struct.Router.html#method.merge) or mount one under a
  prefix with [`nest`](https://docs.rs/axum/latest/axum/struct.Router.html#method.nest). We don't need
  that yet, but it's how bigger axum applications are organised.

> **Coming from Go:** axum's `Router` does the job of `http.ServeMux`. The Go version of this chapter
> starts by creating the mux inside `ServeHTTP` on every request, then refactors it into a
> constructor so it's built only once. `player_server` has been "the constructor" from the start.
> Path parameters such as `{name}` are built in too, so there's no `strings.TrimPrefix` to clean up.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v1).

## Embedding

Go has a feature called *embedding*: put a type inside a struct without a field name, and the outer
struct gets all the methods of the inner one. The Go version of this server ends its routing refactor
by embedding an `http.Handler` in a `PlayerServer` struct. The router's `ServeHTTP` method is
"promoted", so the `PlayerServer` *is* a handler without writing that method by hand.

Rust has no embedding. It has **composition**: a struct has named fields, and it exposes exactly the
methods you write for it. If you want an outer type to offer something an inner value can do, you
write a small method that forwards the call. That's a little more typing, but nothing reaches the
outside world by accident.

### The `Deref` trap

Sooner or later someone discovers that `Deref` can fake embedding:

```rust
use std::ops::Deref;

use axum::Router;

pub struct PlayerServer {
    router: Router,
}

impl Deref for PlayerServer {
    type Target = Router;

    fn deref(&self) -> &Router {
        &self.router
    }
}
```

Now `server.some_router_method()` compiles, because method calls automatically look through `Deref`.
It looks like embedding, but it's a well-known anti-pattern:

- `Deref` exists so that **smart pointers** (`Box`, `Arc`, `String`, `Vec`) can behave like the value
  they point to. A `PlayerServer` isn't a pointer to a router, and readers of your code will expect
  `*server` to mean something it doesn't.
- It doesn't make the outer type implement the inner type's **traits**. Our `PlayerServer` still isn't
  a tower `Service`, so it can't be served:

  ```text
  error[E0277]: the trait bound `for<'a> PlayerServer: tower_service::Service<IncomingStream<'a, tokio::net::TcpListener>>` is not satisfied
     --> src/main.rs:8:27
      |
    8 |     axum::serve(listener, server).await
      |     -----------           ^^^^^^ the trait `for<'a> tower_service::Service<IncomingStream<'a, tokio::net::TcpListener>>` is not implemented for `PlayerServer`
      |     |
      |     required by a bound introduced by this call
  ```

- It leaks the **whole** API of the inner type. Every public method of `Router` becomes callable on
  `PlayerServer`, including the ones that add routes. That's the same trap the Go book warns about
  when embedding a concrete type: your type's public API is now whatever the inner type's API happens
  to be, and it changes whenever that type changes.

### What a Rust design looks like

Ask what callers actually need. Ours need something they can hand to `axum::serve` or to `oneshot` in
a test, and that's a `Router`. So `player_server` simply returns one. There's no wrapper type, so
there's nothing to forward.

If you ever do need a named type, for example because the server owns some data of its own, keep the
router private and say explicitly how to get one out:

```rust
pub struct PlayerServer {
    router: Router,
}

impl From<PlayerServer> for Router {
    fn from(server: PlayerServer) -> Router {
        server.router
    }
}
```

Callers write `Router::from(server)` or `server.into()`, and the rest of `Router` stays hidden.

Go also lets interfaces embed other interfaces (`type ReadWriter interface { Reader; Writer }`).
Rust's version of that is **supertraits**, which we already use:
`trait PlayerStore: Send + Sync` means "a `PlayerStore` is also `Send` and `Sync`". You could write
`trait Animal: Eater + Sleeper {}` in the same way.

## Returning JSON

Back to the league. It should come back as JSON that looks something like this:

```json
[
  { "name": "Bill", "wins": 10 },
  { "name": "Alice", "wins": 15 }
]
```

Rust's standard library has no JSON support. The go-to crates are [serde](https://serde.rs), a
general framework for **ser**ializing and **de**serializing Rust values, and
[serde_json](https://docs.rs/serde_json), which teaches serde the JSON format. Add them to
`Cargo.toml`:

```toml
[dependencies]
axum = { workspace = true }
serde = { workspace = true }      # with the "derive" feature
serde_json = { workspace = true }
tokio = { workspace = true }
```

## Write the test first

Our test will parse the response body into Rust values. Extend it:

```rust
#[tokio::test]
async fn returns_200_on_league() {
    let app = player_server(Arc::new(StubPlayerStore::default()));

    let response = send(app, new_league_request()).await;

    assert_status(&response, StatusCode::OK);
    let body = body_text(response).await;
    let _league: Vec<Player> = serde_json::from_str(&body).unwrap_or_else(|err| {
        panic!("unable to parse response from server {body:?} into a list of players: {err}")
    });
}
```

`serde_json::from_str` turns a string into whatever type you ask for, here `Vec<Player>`. Parsing can
fail, so it returns a `Result`. If it fails, there's no point carrying on, so we panic. We use
`unwrap_or_else` with our own message instead of a plain `unwrap`, so that whoever reads the failure
sees the body that couldn't be parsed. A bare "EOF while parsing" wouldn't tell them much.

### Why not compare JSON text?

It's tempting to write `assert_eq!(body, r#"[{"name":"Chris","wins":20}]"#)`. Tests like that cause
trouble:

- **They break for the wrong reasons.** Add a field, reorder fields or change whitespace and the test
  fails, even though nothing a client cares about has changed.
- **They're hard to read when they fail.** Spotting the difference between two long JSON strings is
  tedious. Two lists of `Player`s are much easier to compare.
- **They miss the point.** What matters is *which players with how many wins* come back. JSON is
  just the envelope.
- **They test someone else's code.** serde_json is well tested. We don't need to check how it puts
  commas between values.

So we decode into our own types and compare those.

## Try to run the test

```text
error[E0425]: cannot find type `Player` in this scope
   --> src/lib.rs:164:26
    |
164 |         let _league: Vec<Player> = serde_json::from_str(&body).unwrap_or_else(|err| {
    |                          ^^^^^^ not found in this scope
```

## Make it compile, then watch it fail

The JSON is a list of objects with a name and a number of wins, so a `Player` is a struct with those
two fields:

```rust
/// A player and the number of games they have won.
pub struct Player {
    pub name: String,
    pub wins: u32,
}
```

```text
error[E0277]: the trait bound `Player: serde::Deserialize<'de>` is not satisfied
    --> src/lib.rs:170:36
     |
 170 |         let _league: Vec<Player> = serde_json::from_str(&body).unwrap_or_else(|err| {
     |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
help: the trait `serde_core::de::Deserialize<'_>` is not implemented for `Player`
    --> src/lib.rs:12:1
     |
  12 | pub struct Player {
     | ^^^^^^^^^^^^^^^^^
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `Player` type
```

serde_json can only build types that implement serde's `Deserialize` trait, and the compiler even
tells us how to get it. Derive the traits we need:

```rust
use serde::{Deserialize, Serialize};

/// A player and the number of games they have won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub wins: u32,
}
```

- `Serialize` and `Deserialize` generate the code that turns a `Player` into JSON and back. The JSON
  keys are the field names, `name` and `wins`. (serde has attributes such as
  `#[serde(rename = "Name")]` if you ever need different ones.)
- `Debug` lets `assert_eq!` print players when a comparison fails, and `PartialEq` lets it compare
  them at all.
- `Clone` lets us copy a player list, which the tests will want soon.

> **Coming from Go:** `encoding/json` inspects your structs at runtime using reflection. serde does
> the work at compile time: the derive macro writes the conversion code for your type while it's
> being compiled. There's no reflection, and a type that can't be converted is a compile error, not
> a runtime surprise.

Now it compiles and fails like this:

```text
thread 'tests::returns_200_on_league' (28424853) panicked at src/lib.rs:173:13:
unable to parse response from server "" into a list of players: EOF while parsing a value at line 1 column 0
```

The handler doesn't send a body yet, and an empty string isn't valid JSON. Our custom message shows
exactly that.

## Write enough code to make it pass

Send a hard-coded league:

```rust
async fn league() -> Result<String, StatusCode> {
    let league = vec![Player {
        name: "Chris".to_string(),
        wins: 20,
    }];

    serde_json::to_string(&league).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
```

`serde_json::to_string` is the mirror image of `from_str`: anything that implements `Serialize` goes
in, a JSON `String` comes out. It returns a `Result` too, because some values can't be written as
JSON (a map with non-string keys, for example). That can't happen with our list of players, but
rather than call `unwrap()` in library code we turn the error into a `500 Internal Server Error`.

The test passes.

Notice the pairs: `Serialize` and `Deserialize`, `to_string` and `from_str`. serde_json also has
`to_writer` and `from_reader` for any `std::io::Write` and `std::io::Read`, which will come in handy
in the next chapter.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v2).

## Write the test first

The league shouldn't be hard-coded. It should come from the store, and the test should control
exactly which players are in it. Give the stub a `league` to return, and add a small constructor so
players are quick to write:

```rust
impl Player {
    pub fn new(name: &str, wins: u32) -> Self {
        Player {
            name: name.to_string(),
            wins,
        }
    }
}
```

```rust
#[derive(Default)]
struct StubPlayerStore {
    scores: HashMap<String, u32>,
    win_calls: Mutex<Vec<String>>,
    league: Vec<Player>,
}

#[tokio::test]
async fn returns_the_league_table_as_json() {
    // given
    let wanted_league = vec![
        Player::new("Cleo", 32),
        Player::new("Chris", 20),
        Player::new("Tiest", 14),
    ];
    let store = Arc::new(StubPlayerStore {
        league: wanted_league.clone(),
        ..Default::default()
    });
    let app = player_server(store);

    // when
    let response = send(app, new_league_request()).await;

    // then
    assert_status(&response, StatusCode::OK);
    let body = body_text(response).await;
    let got: Vec<Player> = serde_json::from_str(&body).unwrap_or_else(|err| {
        panic!("unable to parse response from server {body:?} into a list of players: {err}")
    });
    assert_eq!(got, wanted_league);
}
```

This replaces `returns_200_on_league`. Thanks to `#[derive(Default)]` and the struct update syntax
(`..Default::default()`), the tests that don't care about the league don't change at all.

## Try to run the test

```text
thread 'tests::returns_the_league_table_as_json' (28428103) panicked at src/lib.rs:199:9:
assertion `left == right` failed
  left: [Player { name: "Chris", wins: 20 }]
 right: [Player { name: "Cleo", wins: 32 }, Player { name: "Chris", wins: 20 }, Player { name: "Tiest", wins: 14 }]
```

(The compiler also warns that the stub's `league` field is never read. True, for now.)

## Write enough code to make it pass

The data lives behind `PlayerStore`, so a store has to be able to hand out the league:

```rust
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> Vec<Player>;
}
```

The handler asks the store instead of making a list up:

```rust
async fn league(State(store): State<Arc<dyn PlayerStore>>) -> Result<String, StatusCode> {
    serde_json::to_string(&store.get_league()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
```

The compiler lists the stores that are now incomplete:

```text
error[E0046]: not all trait items implemented, missing: `get_league`
  --> src/lib.rs:80:1
   |
35 |     fn get_league(&self) -> Vec<Player>;
   |     ------------------------------------ `get_league` from trait
...
80 | impl PlayerStore for InMemoryPlayerStore {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `get_league` in implementation

error[E0046]: not all trait items implemented, missing: `get_league`
   --> src/lib.rs:115:5
    |
 35 |     fn get_league(&self) -> Vec<Player>;
    |     ------------------------------------ `get_league` from trait
...
115 |     impl PlayerStore for StubPlayerStore {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `get_league` in implementation
```

The stub hands back a copy of its list. It can't give away the list itself, because the method only
borrows the stub:

```rust
fn get_league(&self) -> Vec<Player> {
    self.league.clone()
}
```

For `InMemoryPlayerStore`, writing the real thing would be easy, but no test asks for it yet. So we
do the minimum and make a mental note:

```rust
fn get_league(&self) -> Vec<Player> {
    Vec::new()
}
```

It feels unfinished because it is. We'll come back to it with a test shortly. All the tests pass.

## Refactor

The league test has a lot of decoding noise in the middle. Move it into a helper:

```rust
// then
assert_status(&response, StatusCode::OK);
assert_eq!(league_from(&body_text(response).await), wanted_league);
```

```rust
#[track_caller]
fn league_from(body: &str) -> Vec<Player> {
    serde_json::from_str(body).unwrap_or_else(|err| {
        panic!("unable to parse response from server {body:?} into a list of players: {err}")
    })
}
```

`#[track_caller]` makes a parse failure point at the line in the test that called the helper.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v3).

## Write the test first

There's one more thing a JSON endpoint should do: say that it's sending JSON, with a
`content-type: application/json` header, so that clients know how to read the body.

```rust
use axum::http::header::CONTENT_TYPE;

// then
assert_status(&response, StatusCode::OK);
assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
assert_eq!(league_from(&body_text(response).await), wanted_league);
```

`CONTENT_TYPE` is a constant for the header name, so a typo can't sneak in. Indexing the header map
gives a `HeaderValue`, which can be compared with a `&str`.

## Try to run the test

```text
thread 'tests::returns_the_league_table_as_json' (28431288) panicked at src/lib.rs:203:9:
assertion `left == right` failed
  left: "text/plain; charset=utf-8"
 right: "application/json"
```

We return a `String`, so axum labels it as plain text.

## Write enough code to make it pass

We could set the header by hand, but axum has a better tool:
[`Json`](https://docs.rs/axum/latest/axum/struct.Json.html). Wrap any serializable value in `Json`
and return it. axum serializes it and sets the content type:

```rust
use axum::{Json, Router};

async fn league(State(store): State<Arc<dyn PlayerStore>>) -> Json<Vec<Player>> {
    Json(store.get_league())
}
```

The handler is a one-liner again, and the `500` branch is gone too.

## Refactor

The library no longer calls serde_json itself (axum's `Json` does that), so `serde_json` can move to
`[dev-dependencies]`. Only the tests still use it directly.

In the tests, give the content type a name and a helper with a clear message:

```rust
const JSON_CONTENT_TYPE: &str = "application/json";

#[track_caller]
fn assert_content_type(response: &Response<Body>, want: &str) {
    assert_eq!(
        response.headers()[CONTENT_TYPE],
        want,
        "response did not have the right content-type"
    );
}
```

```rust
// then
assert_status(&response, StatusCode::OK);
assert_content_type(&response, JSON_CONTENT_TYPE);
assert_eq!(league_from(&body_text(response).await), wanted_league);
```

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v4).

## Back to the in-memory store

The server side looks good, but if we showed this to the product owner now, `/league` would always
be empty: `InMemoryPlayerStore` still returns an empty list. The integration test is the quickest way
to cover it.

## Write the test first

We already record three wins in the integration test. Let's put that setup in a helper and check both
endpoints, each in its own test:

```rust
use json_v5::{InMemoryPlayerStore, Player, player_server};

#[tokio::test]
async fn recording_wins_and_retrieving_the_score() {
    // given
    let app = server_with_three_wins_for("Pepper").await;

    // when
    let response = app.oneshot(get_score("Pepper")).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "3");
}

#[tokio::test]
async fn recording_wins_and_retrieving_the_league() {
    // given
    let app = server_with_three_wins_for("Pepper").await;

    // when
    let response = app.oneshot(get_league()).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    let league: Vec<Player> = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(league, vec![Player::new("Pepper", 3)]);
}

async fn server_with_three_wins_for(player: &str) -> Router {
    let app = player_server(Arc::new(InMemoryPlayerStore::new()));
    for _ in 0..3 {
        app.clone().oneshot(post_win(player)).await.unwrap();
    }
    app
}

fn get_league() -> Request<Body> {
    Request::get("/league").body(Body::empty()).unwrap()
}
```

Because `Player` is public, the integration test can use it like any other user of our crate.

## Try to run the test

```text
thread 'recording_wins_and_retrieving_the_league' (28435840) panicked at tests/server_integration.rs:36:5:
assertion `left == right` failed
  left: []
 right: [Player { name: "Pepper", wins: 3 }]
```

## Write enough code to make it pass

Turn every entry of the map into a `Player`:

```rust
fn get_league(&self) -> Vec<Player> {
    let scores = self.scores.read().unwrap_or_else(PoisonError::into_inner);
    scores
        .iter()
        .map(|(name, wins)| Player::new(name, *wins))
        .collect()
}
```

`iter()` walks over the map as `(&String, &u32)` pairs, `map` builds a `Player` from each one, and
`collect()` gathers them into the `Vec<Player>` the return type asks for. A `HashMap` has no
particular order, so with several players the league comes back in a random order. The product owner
will have something to say about that in the next chapter.

Run the server and try it:

```sh
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Pepper
curl -X POST http://localhost:5000/players/Chris
curl -i http://localhost:5000/league
```

```text
HTTP/1.1 200 OK
content-type: application/json
content-length: 54
date: Thu, 10 Dec 2026 08:33:56 GMT

[{"name":"Pepper","wins":2},{"name":"Chris","wins":1}]
```

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/json/v5).

## Wrapping up

We kept growing the server in small, safe steps. It now has a second endpoint, a router that's ready
for more, and it speaks JSON. Next we'll make the scores survive a restart and sort the league.

### Routing

- axum's `Router` matches a path first, then a method, and answers unknown paths with `404` and
  wrong methods with `405` on its own.
- Build the router once and share it. It's a tower `Service`, so it can be served, tested with
  `oneshot`, merged with other routers or nested under a prefix.

### Embedding and composition

- Rust has no embedding. Structs have named fields and expose only the methods you write.
- Don't fake embedding with `Deref`. It's meant for smart pointers, it doesn't bring the inner type's
  traits along, and it leaks the inner type's whole API.
- Return the type callers need (here, a `Router`), or keep the inner value private and convert
  explicitly with `From`. Supertraits do what interface embedding does in Go.

### JSON

- serde's `#[derive(Serialize, Deserialize)]` writes the conversion code at compile time.
  `serde_json::to_string` and `from_str` go to and from JSON text.
- In tests, decode JSON into your own types and compare those, rather than comparing JSON strings.
- In handlers, return `axum::Json(value)`. It serializes the value and sets
  `content-type: application/json` for you.
