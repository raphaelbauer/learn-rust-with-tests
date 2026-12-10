# Revisiting HTTP Handlers

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-handlers-revisited)**

The [HTTP server](http-server.md) chapter showed *how* to test an axum application. This chapter is
about *design*: how to shape a handler so that testing it is easy, almost boring. The tools are
ones you already know: separating concerns, giving each piece one job, traits and dependency
injection.

A question that keeps coming up, in every language, goes like this: "How do I test my HTTP handler?
It talks to the database." Most of the time the trouble isn't the test. It's the handler, which has
quietly taken on far too many jobs. When a test is painful to write, treat the pain as information
about the design.

## An example

The question this chapter is based on was asked about Go, with a handler that registered users in
MongoDB. Here is the same kind of handler in Rust. To keep it runnable, its "database" is a file
with one JSON object per line. Picture a Postgres pool in its place, the problem is the same.

```rust
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct User {
    pub name: String,
    pub password: String,
}

#[derive(Default, Serialize)]
pub struct ResponseResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Registers a new user. It works, but it does everything by itself.
pub async fn register(body: String) -> (StatusCode, Json<ResponseResult>) {
    // decode the request body into a user
    let mut user: User = match serde_json::from_str(&body) {
        Ok(user) => user,
        Err(err) => return bad_request(err.to_string()),
    };

    // "connect to the database": a file with one JSON user per line
    let file = match OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open("users.jsonl")
    {
        Ok(file) => file,
        Err(err) => return bad_request(err.to_string()),
    };

    // query: is the name already taken?
    let mut existing_users = 0;
    for line in BufReader::new(&file).lines() {
        let Ok(line) = line else {
            return bad_request("could not read the users file".to_string());
        };
        let Ok(existing) = serde_json::from_str::<User>(&line) else {
            return bad_request("the users file is corrupt".to_string());
        };
        if existing.name == user.name {
            return bad_request("user already exists".to_string());
        }
        existing_users += 1;
    }

    // "hash" the password (a stand-in: never store real passwords like this)
    let mut hasher = DefaultHasher::new();
    user.password.hash(&mut hasher);
    user.password = hasher.finish().to_string();

    // insert the new record
    let record = match serde_json::to_string(&user) {
        Ok(record) => record,
        Err(err) => return bad_request(err.to_string()),
    };
    if let Err(err) = writeln!(&file, "{record}") {
        return bad_request(err.to_string());
    }

    let result = ResponseResult {
        result: Some(format!("user created: {}", existing_users + 1)),
        ..ResponseResult::default()
    };
    (StatusCode::OK, Json(result))
}

fn bad_request(error: String) -> (StatusCode, Json<ResponseResult>) {
    let result = ResponseResult {
        error: Some(error),
        ..ResponseResult::default()
    };
    (StatusCode::BAD_REQUEST, Json(result))
}
```

It does work. But count the jobs this one function does:

1. Decode the request body into a `User`.
2. Open the "database", and know where it lives.
3. Query existing users and apply a business rule: names must be unique.
4. Hash the password.
5. Store the new user.
6. Pick status codes and build JSON responses for every outcome.

That's at least five jobs too many for one function. Now try to imagine its tests. Each one writes
`users.jsonl` into the working directory, and since Rust runs tests in parallel, they'd all fight
over the same file. To test "name already taken" you'd first have to create a file with that name in
it. To check that the password gets hashed, you'd read the file back and parse it. And every one of
those rules can only be reached by building an HTTP request and picking apart an HTTP response.

There's also a bug hiding in plain sight: every failure becomes `400 Bad Request`, which tells the
client *they* did something wrong, even when it was our disk that failed.

## What should a handler do?

The question "what is one responsibility?" can be hard to answer in general. For HTTP handlers, a
good answer has held up well across many projects and languages. A handler does three things:

1. **Take the request apart**: decode the body, read the parameters, reject what's malformed.
2. **Hand the data to something that does the real work**: a service that knows the business rules.
3. **Turn the outcome into a response**: a status code and a body.

The handler doesn't know how users are stored, and the service doesn't know that HTTP exists. That
split pays off in several ways:

- Handler tests only check HTTP concerns: status codes, decoding, error mapping.
- The business rules can be tested with plain function calls. No requests, no responses.
- The same service can be used by a CLI, a queue consumer or a gRPC server without changes.
- When the rules change, the handler doesn't, as long as the service keeps its signature.

## axum handlers are just functions

Before redesigning anything, notice what an axum handler is: an `async fn`. No base class, no
magic annotations. You already know how to test functions.

```rust
/// The simplest handler there is.
pub async fn teapot() -> StatusCode {
    StatusCode::IM_A_TEAPOT
}
```

The most direct test simply calls it:

```rust
#[tokio::test]
async fn teapot_is_a_teapot() {
    assert_eq!(teapot().await, StatusCode::IM_A_TEAPOT);
}
```

Handlers usually take extractors as arguments, such as `Json<User>` or `State<…>`, and axum runs
those *before* your function is called, as part of handling the request. To include that step in
a test, send a request through the `Router` with `tower::ServiceExt::oneshot`, like in the HTTP
server chapter:

```rust
#[tokio::test]
async fn teapot_is_a_teapot_through_the_router() {
    let request = Request::get("/teapot").body(Body::empty()).unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::IM_A_TEAPOT);
}
```

```text
running 2 tests
test tests::teapot_is_a_teapot ... ok
test tests::teapot_is_a_teapot_through_the_router ... ok
```

The "before" code, including the tangled `register` handler that we didn't dare to test, is in
[v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-handlers-revisited/v1).

## A new design

Here's what we want registration to look like:

1. Decode the body into a `User`. If that fails, answer `400 Bad Request`.
2. Call `register` on a `UserService`.
3. If the service fails, answer `500 Internal Server Error`. If it succeeds, answer `201 Created`
   with the new user's ID as the body.

Sending `500` for *every* service error is a poor API, and we'll come back to that. It keeps this
first version short.

We won't walk through each red-green step this time; the earlier chapters have plenty of those.
Here's the result.

```rust
/// Someone who wants an account.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct User {
    pub name: String,
}

/// Why registering a user failed.
#[derive(Debug, Clone, PartialEq)]
pub enum ServiceError {
    /// The user could not be stored, e.g. because the database is down.
    Unavailable(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Unavailable(reason) => write!(f, "service unavailable: {reason}"),
        }
    }
}

impl std::error::Error for ServiceError {}

/// Registers users. How it does that is none of the HTTP layer's business.
pub trait UserService: Send + Sync {
    /// Stores `user` and returns the ID it was stored under.
    fn register(&self, user: User) -> Result<String, ServiceError>;
}
```

`User` is down to a name, to keep the examples short. `UserService` is the seam: a trait with one
method. The `Send + Sync` after the colon are *supertraits*. They mean every `UserService` must be
safe to share between threads, which axum needs because it handles requests on many threads at once.

Now the HTTP side:

```rust
/// Turns a failed registration into an HTTP response.
impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let body = format!("problem registering new user: {self}");
        (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
    }
}

pub fn app(service: Arc<dyn UserService>) -> Router {
    Router::new()
        .route("/register", post(register_user))
        .with_state(service)
}

/// Decodes a user, asks the service to register it and reports the result.
pub async fn register_user(
    State(service): State<Arc<dyn UserService>>,
    Json(user): Json<User>,
) -> Result<(StatusCode, String), ServiceError> {
    let id = service.register(user)?;

    Ok((StatusCode::CREATED, id))
}
```

The handler is three lines, and each of the three jobs is easy to find:

1. **Taking the request apart** is done by the `Json<User>` extractor. If the body can't be decoded,
   axum's `Json` rejects the request with a suitable status and our function never runs.
2. **Doing the work** is the call to `service.register(user)`. The handler doesn't know or care what
   kind of service it has. It's an `Arc<dyn UserService>`, injected with `.with_state(...)`.
3. **Building the response** is the return type. `Ok` becomes `201 Created` with the ID. For `Err`,
   axum uses our `IntoResponse` implementation for `ServiceError`, and `?` gets us there. Any type
   that implements [`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html)
   can be returned from a handler, and a `Result` can be returned when both sides can.

So there are two kinds of failure, handled in two different places. A bad request is rejected by the
extractor. A failed registration is turned into a response by our own `IntoResponse`. The `Json`
extractor's rejection picks its status code by what went wrong:

| Request | Status |
|---|---|
| Body isn't JSON at all | `400 Bad Request` |
| Valid JSON, wrong shape (e.g. no `name`) | `422 Unprocessable Entity` |
| No `Content-Type: application/json` header | `415 Unsupported Media Type` |

That's more precise than "anything wrong is a 400", and it costs us no code. (If you want different
codes or your own error body, take `Result<Json<User>, JsonRejection>` as the argument and map the
rejection yourself.)

> **Coming from Go:** a Go handler receives the raw `*http.Request` and decodes the body itself.
> axum's extractors move that step into the function's signature, so the body of the handler only
> deals with already-valid data.

## The tests

Because the handler only depends on the `UserService` trait, its tests can use a hand-written test
double:

```rust
/// A hand-written test double: it remembers every user it was asked to
/// register and answers with a canned result.
struct MockUserService {
    result: Result<String, ServiceError>,
    registered: Mutex<Vec<User>>,
}

impl MockUserService {
    fn returning(result: Result<String, ServiceError>) -> Arc<Self> {
        Arc::new(MockUserService {
            result,
            registered: Mutex::new(Vec::new()),
        })
    }

    fn registered(&self) -> Vec<User> {
        self.registered.lock().unwrap().clone()
    }
}

impl UserService for MockUserService {
    fn register(&self, user: User) -> Result<String, ServiceError> {
        self.registered.lock().unwrap().push(user);
        self.result.clone()
    }
}
```

- `register` takes `&self`, because the service is shared by every request. To still record the
  users it receives, the mock keeps them in a `Mutex`, the interior mutability you saw in the
  [Sync](sync.md) chapter.
- `returning` hands back an `Arc`. The test keeps one clone to look at afterwards and gives another
  to the app. Passing an `Arc<MockUserService>` where an `Arc<dyn UserService>` is expected just
  works: Rust converts it automatically.

The three tests mirror the three outcomes:

```rust
#[tokio::test]
async fn registers_valid_users() {
    // given
    let user = User {
        name: "CJ".to_string(),
    };
    let service = MockUserService::returning(Ok("whatever".to_string()));

    // when
    let response = app(service.clone())
        .oneshot(register_request(user_to_json(&user)))
        .await
        .unwrap();

    // then
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(body_text(response).await, "whatever");
    assert_eq!(service.registered(), vec![user]);
}

#[tokio::test]
async fn returns_400_if_the_body_is_not_a_valid_user() {
    // given
    let service = MockUserService::returning(Ok("whatever".to_string()));

    // when
    let response = app(service.clone())
        .oneshot(register_request("trouble will find me".to_string()))
        .await
        .unwrap();

    // then
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(service.registered().is_empty());
}

#[tokio::test]
async fn returns_500_if_the_service_fails() {
    // given
    let user = User {
        name: "CJ".to_string(),
    };
    let service = MockUserService::returning(Err(ServiceError::Unavailable(
        "couldn't add new user".to_string(),
    )));

    // when
    let response = app(service)
        .oneshot(register_request(user_to_json(&user)))
        .await
        .unwrap();

    // then
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

fn register_request(body: String) -> Request<Body> {
    Request::post("/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

fn user_to_json(user: &User) -> String {
    serde_json::to_string(user).unwrap()
}

async fn body_text(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}
```

```text
running 3 tests
test tests::returns_400_if_the_body_is_not_a_valid_user ... ok
test tests::returns_500_if_the_service_fails ... ok
test tests::registers_valid_users ... ok
```

A few things to notice:

- The first test checks the whole round trip from the handler's point of view: the right status, the
  ID from the service in the body, and the decoded user handed to the service exactly once.
- The `400` test also checks that the service was **never called**. A garbage request must not reach
  the business logic.
- None of the tests touch a file, a database or the network. They run in microseconds and can't
  interfere with each other.
- The `400` test has to go through the router, because rejecting the body happens in the extractor,
  before `register_user` runs. The other two could call the function directly with
  `register_user(State(service), Json(user)).await`, since it's just a function. Going through the
  router for all three keeps them alike.

The `Content-Type` header in `register_request` matters. Forget it, and every test fails, because
axum's `Json` refuses bodies that don't claim to be JSON:

```text
---- tests::registers_valid_users stdout ----

thread 'tests::registers_valid_users' (28353792) panicked at src/lib.rs:114:9:
assertion `left == right` failed
  left: 415
 right: 201
```

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-handlers-revisited/v2).

## What about the database? Isn't this cheating?

We haven't lost the storage code; we've moved it to where it belongs. The work that used to be in the
handler now goes behind the `UserService` trait, and it can be tested *without any HTTP*.

To keep the book free of database servers, here's an implementation that keeps users in memory. It
lives in its own module, `src/in_memory.rs`, and it's where the "names must be unique" rule from the
old handler ends up:

```rust
use std::sync::Mutex;

use crate::{ServiceError, User, UserService};

/// Keeps users in memory. Fine for a demo, and it shows that the rules of
/// registering can be tested without any HTTP at all.
#[derive(Default)]
pub struct InMemoryUserService {
    users: Mutex<Vec<User>>,
}

impl UserService for InMemoryUserService {
    fn register(&self, user: User) -> Result<String, ServiceError> {
        let mut users = self
            .users
            .lock()
            .map_err(|_| ServiceError::Unavailable("the user list is broken".to_string()))?;

        if users.iter().any(|existing| existing.name == user.name) {
            return Err(ServiceError::NameTaken(user.name));
        }

        users.push(user);
        Ok(users.len().to_string())
    }
}
```

`ServiceError` gets a second variant, `NameTaken(String)`, with a matching arm in `Display`.
`lock()` fails only if another thread panicked while holding the lock. Library code shouldn't
`unwrap`, so that case becomes an `Unavailable` error.

Its tests are ordinary `#[test]` functions. No runtime, no requests, no status codes:

```rust
#[test]
fn gives_each_user_a_new_id() {
    // given
    let service = InMemoryUserService::default();

    // when
    let first = service.register(user("CJ"));
    let second = service.register(user("Ruth"));

    // then
    assert_eq!(first, Ok("1".to_string()));
    assert_eq!(second, Ok("2".to_string()));
}

#[test]
fn refuses_a_name_that_is_taken() {
    // given
    let service = InMemoryUserService::default();
    service.register(user("CJ")).unwrap();

    // when
    let got = service.register(user("CJ"));

    // then
    assert_eq!(got, Err(ServiceError::NameTaken("CJ".to_string())));
}
```

(`user` is a small helper in the test module that builds a `User` from a name.)

A real `PostgresUserService` would be tested the same way, only against a real database
(testcontainers can start one in Docker for the duration of a test). It still wouldn't need any HTTP.
The [Working without mocks](working-without-mocks.md) chapter shows how to check that an in-memory
stand-in and the real implementation behave the same.

Finally, `src/main.rs` connects the pieces. This is the only place that knows which service the
app really uses:

```rust
use std::sync::Arc;

use http_handlers_revisited_v3::{InMemoryUserService, app};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let service = Arc::new(InMemoryUserService::default());
    let listener = TcpListener::bind("127.0.0.1:8000").await?;

    axum::serve(listener, app(service)).await
}
```

(As in every chapter, the crate is named after its step, here `http_handlers_revisited_v3`. In a
real project it would just be called something like `users`.)

Run it with `cargo run` and try it from another terminal:

```sh
curl -i -X POST localhost:8000/register -H 'content-type: application/json' -d '{"name":"CJ"}'
```

```text
HTTP/1.1 201 Created
content-type: text/plain; charset=utf-8

1
```

Send the same request again:

```text
HTTP/1.1 500 Internal Server Error
content-type: text/plain; charset=utf-8

problem registering new user: the name CJ is already taken
```

There's the poor API we promised to come back to. A taken name is the client's problem, not a
server failure, so `409 Conflict` would be honest. Because `ServiceError` is an enum, the fix is a
`match` in `into_response` that maps `NameTaken` to `StatusCode::CONFLICT`, plus one handler test
with a mock that returns `NameTaken`. Try it yourself. It's a nice short TDD lap, and notice that
neither the handler function nor the service has to change.

> **What about async services?** A real database call is `async`, so in a real project `register`
> would be an `async fn`. Traits with `async fn` work fine with generics, but they can't be used as
> `dyn UserService` directly. You'd either make the router generic over `S: UserService` instead of
> using `Arc<dyn UserService>`, or box the returned future (the
> [async-trait](https://docs.rs/async-trait) crate does that for you). Also note that a slow
> *blocking* call inside an async handler holds up a runtime thread. Wrap it in
> `tokio::task::spawn_blocking` if you can't avoid it.

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/http-handlers-revisited/v3).

## Room to grow

Say the next feature is a confirmation email after registering. In the old design, the obvious place
for it is the handler, because that's where everything else already is. The handler grows again,
its tests need a fake mail server, and the next feature after that lands there too. This is how
handlers turn into the thousand-line functions nobody wants to touch.

In the new design, sending an email is part of registering a user, so it belongs to the service. You
could give the service an `Emailer` dependency, or write a small `UserService` that delegates to
another one and sends the email afterwards. Either way, the handler and its three tests stay exactly
as they are.

## Wrapping up

### Rust

- An axum handler is an `async fn`. For the simplest ones, call them directly in a test. When
  extractors matter, send a request through the `Router` with `oneshot`.
- Extractors such as `Json<T>` take care of decoding and reject bad requests with `400`, `415` or
  `422` before your handler runs.
- Implement `IntoResponse` for your error type so handlers can use `?` and still answer with the right
  status code.
- Inject dependencies through `State<Arc<dyn YourTrait>>`. The trait needs `Send + Sync` so axum can
  share it between threads.
- A hand-written mock with a `Mutex` inside can record calls even though the trait method takes
  `&self`.

### TDD

- If a handler is hard to test, it's doing too much. The test is telling you about the design.
- Keep handlers to three jobs: take the request apart, call a service, build the response.
- Test the HTTP layer with a stand-in service, and test the business rules without HTTP at all. Both
  kinds of test get simpler and faster.
- Good separation pays off later too: new features land in the service, and the handler and its
  tests don't change.
