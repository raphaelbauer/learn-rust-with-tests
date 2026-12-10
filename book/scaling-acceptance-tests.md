# Scaling acceptance tests

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests)**

In the [previous chapter](intro-to-acceptance-tests.md) we wrote acceptance tests after the code was
done, to prove that it worked. This chapter turns that around. We'll use acceptance tests to *drive*
the work, and we'll organise them so that they stay cheap to change while the system grows. Along
the way you'll get a light introduction to gRPC.

Acceptance tests are also your best friend when you inherit code without any tests. Before you
change a single line of such a codebase, wrap it in a few acceptance tests. They don't care how
messy the inside is, so they give you a safety net for cleaning it up.

By the end of this chapter you will have seen:

- how to split acceptance tests into **specifications**, **drivers** and the system itself
- how one specification can test your domain code, an HTTP server and a gRPC server
- how to build and run a Docker image from a test with the `testcontainers` crate
- how to generate gRPC code with `tonic` in a build script
- how to keep slow tests out of your everyday `cargo test` with `#[ignore]`

## Where these ideas come from

The ideas in this chapter come from people who have thought about acceptance tests for a long time.
If you want to go deeper:

- Dave Farley's talk [How to write acceptance tests](https://www.youtube.com/watch?v=JDD5EEJgpHU)
- Nat Pryce's talk [E2E functional tests that can run in milliseconds](https://www.youtube.com/watch?v=Fk4rCn4YLLU)
- [Growing Object-Oriented Software, Guided by Tests](http://www.growing-object-oriented-software.com)
  (GOOS) by Steve Freeman and Nat Pryce
- Riya Dattani and Chris James' talk [Acceptance tests, BDD and Go](https://www.youtube.com/watch?v=ZMWJCk_0WrY),
  which this chapter's structure is based on

## Where we left off

An acceptance test checks the system from the outside, the way its users see it. It has no access
to the internals and only cares about **what** the system does, not **how** it does it. Think of it
as a description of the behaviour that a businessperson would recognise.

## What makes acceptance tests painful

Most teams agree they need acceptance tests. Many of them also end up resenting the ones they have,
because the suite becomes:

- slow to run
- brittle, failing whenever something unrelated changes
- flaky, failing every now and then for no clear reason
- expensive to maintain, so that changing the software feels harder than it should
- tied to one special environment, so you only find out about problems long after you pushed

Here is a typical story. A team tests its website by remote-controlling a headless browser: click
this button, type into that field, read the text of this `<div>`. Over time the markup changes. A
`<div>` becomes a `<section>`, a class name gets renamed, a form is split in two. Users barely
notice, but half the acceptance tests break, and fixing them eats more time than the change itself.

### Tests that know too much

An acceptance test can change for two reasons:

- **The behaviour changed.** The system should now do something different, so the test should
  change too. That's fine, and even desirable.
- **The implementation changed.** The system does the same thing in a different way. Ideally the
  test doesn't change at all, or only a little.

In a lot of suites, the second reason causes most of the work. It can get so bad that people avoid
improving the system because they dread updating the tests. The cause is almost always the same:
the tests were written like unit tests, with every detail of *how* baked into them. Acceptance
tests need a little more design than that.

## Building them to last

If we want tests that change only when behaviour changes, we need to keep "what the system does"
and "how we talk to it" apart.

### Essential and accidental complexity

It helps to sort the complexity in a system into two piles:

- **Accidental complexity** comes from the fact that we are using computers: networks, protocols,
  serialisation, disks, containers.
- **Essential complexity** comes from the problem itself. Think of a library: "a member can't have
  more than five books on loan at once". That rule was true when loans were recorded on index cards,
  long before anyone wrote software for it.

You should be able to explain the essential complexity to someone who knows nothing about
programming. It deserves to be modelled clearly in your domain code, and in your acceptance tests.

### Specifications, drivers and the system

Dave Farley's answer is to split an acceptance test into layers:

1. **Specifications** (test cases) say what the system should do, in the language of the domain.
2. A **DSL**, a small vocabulary such as "greet someone", that the specifications are written in.
3. **Drivers** translate that vocabulary into real calls: HTTP requests, gRPC calls, clicks in a
   browser.
4. **The system under test**.

You already know the trick that makes this work. When you want an HTTP handler to stay out of the
database business, you put a trait between them. We'll do the same in our tests. In Rust terms:

```text
     greet_specification(&driver)        <- what the system should do
                  |
                  v
          trait Greeter                  <- the vocabulary (DSL)
                  ^
   implemented by |
     +------------+--------------+------------------+
     |                           |                  |
 GreetAdapter              HTTP Driver          gRPC Driver      <- how to talk to it
 (calls domain code)       (reqwest)            (tonic client)
     |                           |                  |
 fn greet()                axum server          tonic server     <- the system
```

### What the separation buys you

Because a specification doesn't know which driver it's talking to, you can reuse it:

- **Point a driver somewhere else.** A driver that takes a base URL can run your specifications
  against your laptop, a staging environment or even production. Teams that can only run their
  acceptance tests in some shared environment wait a long time for feedback, and staging never
  quite matches production anyway: a cache header, a configuration value or a downstream service
  will always be a little different.
- **Swap in a different driver.** A website with an API behind it can be checked with a browser
  driver for the pages and an HTTP driver for the API, using the same specifications. And if your
  domain code models the essential complexity, a driver can call it directly. Then the same
  specification runs as a unit test in microseconds.

### When should a specification change?

With this structure, a specification only changes when the behaviour changes. If the HTTP API gets
a new shape, you change the HTTP driver. If the markup changes, you change the browser driver. Every
driver is reused by many specifications, so an implementation change touches one well-known place
instead of fifty tests.

### Letting acceptance tests drive the work

Acceptance tests can also guide the work itself. The approach from GOOS goes like this:

1. Pick the next, smallest useful behaviour, and describe it as an acceptance test. It will fail for
   a while, and that's fine: it's the goal you're steering towards.
2. Drop into the usual TDD loop to build the units that make it pass. The design can stay rough for
   now, because you're still learning about the problem.
3. As the code grows, listen to your tests. When a unit gets too big, split it and introduce
   collaborators. Test doubles help here, because a lot of the interesting behaviour lives in how
   units talk to each other.

The first step is usually the biggest one. It means a web server, routing, a build, a container,
all for one trivial behaviour. That's exactly why you keep that first behaviour tiny.

### Why not start from the bottom?

The opposite approach is to build the pieces first and integrate them later. Sometimes that's the
right call, but it's risky. Code that was built in isolation, without a test that checks it against a
real need, often:

- doesn't work the way the rest of the system needs
- does things nobody asked for
- doesn't fit together with the other pieces
- has to be rewritten once it meets reality

All of that is wasted effort. Outside-in keeps every piece of work connected to a behaviour someone
actually wants.

## Building it

You'll need [Docker](https://www.docker.com) for this chapter, because we'll run our programs in
containers, just like they would run in production. To control Docker from a test we use the
[testcontainers](https://docs.rs/testcontainers) crate.

Our system is a greeting service. We start with one crate, `scaling-acceptance-tests-v1`. Its library
holds the specifications and the code, and its binaries are the servers we ship.

### The specification

Create `src/specifications.rs`:

```rust
//! Specifications describe what the system does, without saying how anyone
//! talks to it. Any driver that implements [`Greeter`] can run them.

/// Whatever goes wrong inside a driver: a network error, a bad response, ...
pub type DriverError = Box<dyn std::error::Error + Send + Sync>;

/// Something that can greet. Drivers implement this for one way of talking to the system.
pub trait Greeter {
    fn greet(&self) -> impl Future<Output = Result<String, DriverError>> + Send;
}

/// Checks that `greeter` says hello to the world.
///
/// This is test code: it panics when the system misbehaves.
pub async fn greet_specification(greeter: &impl Greeter) {
    let got = greeter.greet().await.expect("greeting failed");
    assert_eq!(got, "Hello, world");
}
```

and declare it in `src/lib.rs` with `pub mod specifications;`.

Let's look at the pieces:

- `Greeter` is our tiny DSL. It knows nothing about HTTP or containers. It only says "you can ask
  this thing to greet".
- Talking to a server is asynchronous, so `greet` returns a future. If you write `async fn greet`
  in a public trait, the compiler warns you:

  ```text
  warning: use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified
   --> src/lib.rs:4:5
    |
  4 |     async fn greet(&self) -> Result<String, DriverError>;
    |     ^^^^^
    |
  help: you can alternatively desugar to a normal `fn` that returns `impl Future` and add any desired bounds such as `Send`, but these cannot be relaxed without a breaking API change
    |
  4 -     async fn greet(&self) -> Result<String, DriverError>;
  4 +     fn greet(&self) -> impl std::future::Future<Output = Result<String, DriverError>> + Send;
  ```

  With `async fn`, callers can't tell whether the future is `Send`, which they need to move it to
  another thread with `tokio::spawn`. So we follow the suggestion. Implementations can still write
  a plain `async fn`. The compiler checks that their futures really are `Send`.
- `DriverError` is a boxed trait object, so every driver can return whatever error it runs into.
- `greet_specification` is generic over any `Greeter`. It panics with `expect` and `assert_eq!`
  because it *is* a test, even though it lives in the library. Keeping it there means every test,
  in this crate or another, can use it. A bigger project might move specifications and drivers into
  a crate of their own that the others only use as a dev-dependency.

That might seem like a lot of ceremony for checking a string. But acceptance tests that are tied
too closely to the implementation are far more expensive in the long run than a trait that turns
out to be unnecessary.

## Greeting over HTTP

To greet over HTTP we need three things:

1. A **driver** that knows how to talk to our API with an HTTP client. It implements `Greeter`.
2. An **HTTP server** that answers greeting requests.
3. An **acceptance test** that starts the server, plugs the driver into the specification and
   cleans up afterwards.

## Write the test first

Setting up a black-box test that builds your program, runs it and cleans up after it is real work.
That's why it pays to do it at the very start of a project, with a trivial behaviour, so the
infrastructure is ready when the actual features come.

It helps to work backwards from the specification. We want to call `greet_specification`, and to do
that we need a driver. Create `tests/greeter_server.rs`:

```rust
use scaling_acceptance_tests_v1::driver::Driver;
use scaling_acceptance_tests_v1::specifications::greet_specification;

#[tokio::test]
async fn greeter_server_says_hello() {
    let driver = Driver {
        base_url: "http://localhost:8080".to_string(),
    };
    greet_specification(&driver).await;
}
```

The driver gets a `base_url` field, so we can point it at different environments later.

## Try to run the test

```text
error[E0432]: unresolved import `scaling_acceptance_tests_v1::driver`
 --> code/scaling-acceptance-tests/v1/tests/greeter_server.rs:1:34
  |
1 | use scaling_acceptance_tests_v1::driver::Driver;
  |                                  ^^^^^^ could not find `driver` in `scaling_acceptance_tests_v1`
```

This first step is bigger than usual. We'll create several files and write more code than we're
used to before anything passes. Still, the rule of the red phase stands: do whatever it takes to
get the test running, and clean up once it's green.

## Make it compile, then watch it fail

Create `src/driver.rs` and add `pub mod driver;` to `src/lib.rs`:

```rust
use crate::specifications::{DriverError, Greeter};

pub struct Driver {
    pub base_url: String,
}

impl Greeter for Driver {
    async fn greet(&self) -> Result<String, DriverError> {
        let response = reqwest::get(format!("{}/greet", self.base_url)).await?;
        Ok(response.text().await?)
    }
}
```

- `?` converts both `reqwest` errors into our `DriverError`. We don't write tests for those error
  paths. All the driver does with an error is pass it on, and tests that prove "you return the error
  you were given" rarely catch anything.
- `reqwest::get` uses a fresh client with default settings, and no timeout. We'll fix that once the
  test passes.

The driver needs `reqwest` and the test needs `tokio`, so add both under `[dependencies]` in
`Cargo.toml`. The server will need `tokio` too.

The test compiles now, and fails:

```text
thread 'greeter_server_says_hello' panicked at code/scaling-acceptance-tests/v1/src/specifications.rs:16:37:
greeting failed: reqwest::Error { kind: Request, url: "http://localhost:8080/greet", source: hyper_util::client::legacy::Error(Connect, ConnectError("tcp connect error", 127.0.0.1:8080, Os { code: 61, kind: ConnectionRefused, message: "Connection refused" })) }
```

Of course: there's no server. The test has to build our program, start it and stop it again
afterwards.

### Starting the server in a container

Many teams ship their services as Docker images, so we'll test the image itself. The
`testcontainers` crate can build an image from a Dockerfile, start a container from it and remove
the container when the test is done. Add it as a dev-dependency:

```toml
[dev-dependencies]
testcontainers = { workspace = true }
```

and change the test:

```rust
use scaling_acceptance_tests_v1::driver::Driver;
use scaling_acceptance_tests_v1::specifications::greet_specification;
use testcontainers::GenericBuildableImage;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::{AsyncBuilder, AsyncRunner};

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const WORKSPACE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

#[tokio::test]
#[ignore = "needs Docker"]
async fn greeter_server_says_hello() {
    // given
    let image = GenericBuildableImage::new("scaling-acceptance-tests-v1", "latest")
        .with_dockerfile(format!("{CRATE_DIR}/Dockerfile"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v1")
        .build_image()
        .await
        .expect("could not build the image");
    let container = image
        .with_exposed_port(8080.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container");
    let port = container.get_host_port_ipv4(8080).await.unwrap();

    let driver = Driver {
        base_url: format!("http://localhost:{port}"),
    };

    // then
    greet_specification(&driver).await;
}
```

There's a lot going on, so step by step:

- **The build context.** `GenericBuildableImage` collects the files Docker needs and builds the
  image. Our crate is part of the book's Cargo workspace, so inheriting its settings
  (`edition.workspace = true`, `axum = { workspace = true }`) needs the workspace's `Cargo.toml`
  and `Cargo.lock` too. We add both, plus our crate's folder at the same relative path it has in
  the workspace. `CARGO_MANIFEST_DIR` is set by Cargo to the folder of the crate being compiled. In
  a project of your own, the crate would usually *be* the workspace, and the context would simply be
  the project folder.
- **Starting the container.** `with_exposed_port(8080.tcp())` publishes the container's port 8080.
  Docker maps it to a random free port on your machine, and `get_host_port_ipv4` tells us which
  one. Like the free port in the previous chapter, that means tests never fight over a port.
- **Waiting for readiness.** `WaitFor::message_on_stdout("listening on")` makes `start` wait until
  the program prints that line. Our server will print it right after it binds its port.
- **Cleaning up.** `container` removes the container when it's dropped, at the end of the test.
- **Keeping it out of the way.** Not everyone who runs `cargo test` has Docker running, and this test
  is slow. `#[ignore = "needs Docker"]` skips it unless you ask for it:

  ```sh
  cargo test -- --ignored
  ```

Run it:

```text
thread 'greeter_server_says_hello' panicked at code/scaling-acceptance-tests/v1/tests/greeter_server.rs:21:10:
could not build the image: Client(CopyToContainerError(IoError(Os { code: 2, kind: NotFound, message: "No such file or directory" })))
```

We asked for a `Dockerfile` that doesn't exist. Create one next to `Cargo.toml`:

```dockerfile
# Build stage: compile the server with the full Rust toolchain.
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin scaling-acceptance-tests-v1-httpserver

# Final stage: a small image with nothing but the compiled program.
FROM debian:trixie-slim
COPY --from=builder /app/target/release/scaling-acceptance-tests-v1-httpserver /usr/local/bin/greeter
EXPOSE 8080
CMD ["greeter"]
```

This is a **multi-stage build**. The first stage has the whole Rust toolchain and compiles the
program. The second stage starts from a small Debian image and copies only the finished binary
across, so the image we ship stays small. There's plenty to optimise here, but the beauty of having
a black-box test is that you can improve the Dockerfile later and know immediately whether the
image still works.

Run the test again:

```text
could not build the image: Client(BuildImage { descriptor: "scaling-acceptance-tests-v1:latest", err: DockerStreamError { error: "process \"/bin/sh -c cargo build --release --bin scaling-acceptance-tests-v1-httpserver\" did not complete successfully: exit code: 101" } })
```

`cargo build` failed inside the container. If you run the same command on your machine you'll see
why: there's no binary with that name yet. (`testcontainers` sends the full build log to the
[`log`](https://docs.rs/log) crate, so you can see it by installing a logger in your tests.)

Now we need a program, but **only** one that listens on port 8080. The greeting comes later, after
we've watched the test fail for the right reason. Create `src/bin/httpserver.rs`:

```rust
use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/greet", get(|| async {}));
    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await
}
```

and give the binary a name that's unique in the workspace in `Cargo.toml`:

```toml
[[bin]]
name = "scaling-acceptance-tests-v1-httpserver"
path = "src/bin/httpserver.rs"
```

- The handler is a closure that returns `()`, which axum turns into an empty `200 OK`.
- Inside a container we must listen on `0.0.0.0`, all network interfaces. A server listening on
  `127.0.0.1` would only accept connections from inside the container itself.
- The `println!` is our readiness signal for `WaitFor`.

Run the test once more:

```text
thread 'greeter_server_says_hello' panicked at code/scaling-acceptance-tests/v1/src/specifications.rs:17:5:
assertion `left == right` failed
  left: ""
 right: "Hello, world"
```

The whole chain works: the test built an image, started a container, waited for the server, and the
driver talked to it over HTTP. The only thing missing is the behaviour.

## Write enough code to make it pass

```rust
let app = Router::new().route("/greet", get(|| async { "Hello, world" }));
```

```text
test greeter_server_says_hello ... ok
```

## Refactor

A driver without a timeout can hang forever when a server misbehaves. Let the test hand the driver
a properly configured client instead:

```rust
pub struct Driver {
    pub base_url: String,
    pub client: reqwest::Client,
}

impl Greeter for Driver {
    async fn greet(&self) -> Result<String, DriverError> {
        let url = format!("{}/greet", self.base_url);
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}
```

```rust
let client = reqwest::Client::builder()
    .timeout(Duration::from_secs(1))
    .build()
    .unwrap();
let driver = Driver {
    base_url: format!("http://localhost:{port}"),
    client,
};
```

`main` should only plug building blocks together, so move the routing into the library, in
`src/handler.rs`:

```rust
//! The HTTP side of the greeter service.

use axum::{Router, routing::get};

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new().route("/greet", get(greet))
}

async fn greet() -> &'static str {
    "Hello, world"
}
```

```rust
use scaling_acceptance_tests_v1::handler;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, handler::router()).await
}
```

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests/v1). As in the rest of the book, the crate's name
ends in `v1`. In a real project it would just be `greeter`.

## Stepping back

That was a lot of work for a server that returns a constant string. But look at what we have now:
a specification, a driver, a Dockerfile and a test that builds the image we would ship and checks
it from the outside. From here on, new behaviour comes in through the specification, and the
rest of the code follows wherever it leads. The container setup shouldn't need to change unless the way we
build the program does.

The first run is slow, because Docker compiles every dependency in release mode. On my machine that
took between 20 and 40 seconds. When nothing changed, Docker reuses the cached image and the
whole acceptance test takes under a second.

Let's check that promise with the next requirement: greeting a particular person.

## Write the test first

Change the specification:

```rust
pub trait Greeter {
    fn greet(&self, name: &str) -> impl Future<Output = Result<String, DriverError>> + Send;
}

pub async fn greet_specification(greeter: &impl Greeter) {
    let got = greeter.greet("Mike").await.expect("greeting failed");
    assert_eq!(got, "Hello, Mike");
}
```

To greet a specific person, the system needs to be told a name, so the vocabulary gets a parameter.

## Try to run the test

```text
error[E0050]: method `greet` has 1 parameter but the declaration in trait `Greeter::greet` has 2
  --> code/scaling-acceptance-tests/v1/src/driver.rs:12:20
   |
12 |     async fn greet(&self) -> Result<String, DriverError> {
   |                    ^^^^^ expected 2 parameters, found 1
   |
  ::: code/scaling-acceptance-tests/v1/src/specifications.rs:9:14
   |
 9 |     fn greet(&self, name: &str) -> impl Future<Output = Result<String, DriverError>> + Send;
   |              ----------------- trait requires 2 parameters
```

The specification changed, so the driver has to follow.

## Make it compile, then watch it fail

The driver sends the name as a query parameter:

```rust
use reqwest::Url;

use crate::specifications::{DriverError, Greeter};

/// Drives our system through its HTTP API.
pub struct Driver {
    pub base_url: String,
    pub client: reqwest::Client,
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        let url = Url::parse_with_params(&format!("{}/greet", self.base_url), [("name", name)])?;
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}
```

[`Url::parse_with_params`](https://docs.rs/url/latest/url/struct.Url.html#method.parse_with_params)
builds `.../greet?name=Mike` and encodes the value properly, so a name with spaces or `&` in it
can't break the URL. `reqwest` re-exports `Url` from the `url` crate.

The test runs, and fails:

```text
assertion `left == right` failed
  left: "Hello, world"
 right: "Hello, Mike"
```

## Write enough code to make it pass

The handler reads the name from the query string:

```rust
use axum::extract::Query;
use axum::{Router, routing::get};
use serde::Deserialize;

pub fn router() -> Router {
    Router::new().route("/greet", get(greet))
}

#[derive(Deserialize)]
struct GreetParams {
    #[serde(default)]
    name: String,
}

async fn greet(Query(params): Query<GreetParams>) -> String {
    format!("Hello, {}", params.name)
}
```

`Query<GreetParams>` is an axum **extractor**: axum parses the query string into our struct before
it calls the handler. Pattern matching in the parameter list unpacks it straight away.
`#[serde(default)]` turns a missing `name` into an empty string instead of a `400 Bad Request`.
`serde` is a new dependency in `Cargo.toml`.

The test passes.

## Refactor

A handler should deal with HTTP and nothing else. Greeting people is our domain, so it gets its own
function, in `src/greet.rs`:

```rust
//! The heart of the service: how we greet people. No HTTP in sight.

/// Greets `name`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}")
}
```

```rust
async fn greet_handler(Query(params): Query<GreetParams>) -> String {
    greet::greet(&params.name)
}
```

(The handler is now called `greet_handler`, so the two names don't clash.)

## Adapters: making a function fit a trait

Now that greeting is a plain function, it can have unit tests of its own. That's much simpler than
going through a container, a driver and an HTTP server just to check a string.

But why write a new test at all? The specification captures the essential complexity of greeting,
and modelling that complexity is the domain code's whole job. The two should fit together. Let's try it, in a test
module in `src/greet.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::specifications::greet_specification;

    #[tokio::test]
    async fn greets_people_by_name() {
        greet_specification(&greet).await;
    }
}
```

```text
error[E0277]: the trait bound `for<'a> fn(&'a str) -> String {greet::greet}: Greeter` is not satisfied
  --> code/scaling-acceptance-tests/v2/src/greet.rs:15:29
   |
15 |         greet_specification(&greet).await;
   |         ------------------- ^^^^^^ the trait `Greeter` is not implemented for fn item `for<'a> fn(&'a str) -> String {greet::greet}`
   |         |
   |         required by a bound introduced by this call
   |
help: the trait `Greeter` is implemented for `Driver`
```

We *know* that `greet` can greet, but it has the wrong shape: it's a function, not a type that
implements `Greeter`. Making something fit an interface it wasn't written for is the job of the
**adapter pattern**. Design patterns get a lot of eye-rolling, but they're mostly a shared
vocabulary. Saying "we need an adapter here" is quicker than explaining the whole idea every time.

Add an adapter to `src/specifications.rs`:

```rust
/// Turns a plain greeting function into a [`Greeter`], so the specifications
/// can run against our domain code directly.
pub struct GreetAdapter<F>(pub F);

impl<F> Greeter for GreetAdapter<F>
where
    F: Fn(&str) -> String + Sync,
{
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        Ok((self.0)(name))
    }
}
```

- `GreetAdapter` is a **newtype**, a struct with a single unnamed field. It holds any function or
  closure `F` that turns a `&str` into a `String`.
- `(self.0)(name)` calls the function stored in field `0`. The extra parentheses tell Rust that we
  are calling a field, not a method named `0`.
- `+ Sync` is needed because the future returned by `greet` borrows `self`, and the trait promised
  that this future is `Send`. Sharing a reference across threads requires the referenced value to be
  `Sync`. Ordinary functions always are.

The test becomes:

```rust
use crate::specifications::{GreetAdapter, greet_specification};

#[tokio::test]
async fn greets_people_by_name() {
    greet_specification(&GreetAdapter(greet)).await;
}
```

It passes, and it doesn't need Docker, a network or even a millisecond.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests/v2).

## What made that easy

That change was easy. Partly because the feature is small, sure, but also because we followed a
routine that works for any change from the outside in. We picked one small step forward and wrote
it into the specification. The compiler errors then led us through the driver until the acceptance
test compiled and ran. We changed the system until the test agreed with the specification, and only
then tidied up.

We didn't touch the Docker setup at all. Changing the specification forced changes in the driver and
then in the implementation, and nothing else. The whole suite, including building and starting a
container, still runs quickly:

```text
test greet::tests::greets_people_by_name ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

test greeter_server_greets_people ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 35.25s
```

(That was a run where the image had to be rebuilt. Without changes it's well under a second.)

Now your CTO decides that gRPC is the way forward. The greeting service must be available over gRPC
as well, and the HTTP API has to stay.

That's **accidental complexity**. Nothing about greeting has changed, only the way people reach us.
So the specifications shouldn't change either. Patterns such as "ports and adapters" (also known as
hexagonal architecture) are mostly about this separation: domain code in the middle, and everything
technical around it, in **adapters**.

### Tidy up before the next feature

Sometimes the best move is to refactor *before* you change anything. Kent Beck's well-known advice
is to split a change in two: first reshape the code so the change becomes easy (which may be hard
work), and then make the change, which is now the easy part.

Our HTTP code is mixed in with everything else at the top of the crate. Let's move it into an
`adapters::httpserver` module. And while we're at it, the domain code deserves a better home than a
module named after its only function.

Resist the urge to create a `domain` module and throw everything into it. Think about which ideas
belong together and name the module after that idea. Code that reads `interactions::greet(name)`
tells you more than `domain::greet(name)`. Here is the new layout:

```text
src
├── adapters
│   ├── httpserver
│   │   ├── driver.rs
│   │   └── handler.rs
│   └── httpserver.rs
├── adapters.rs
├── bin
│   └── httpserver.rs
├── domain
│   └── interactions.rs
├── domain.rs
├── lib.rs
└── specifications.rs
tests
├── common
│   └── mod.rs
└── greeter_server.rs
```

A Rust module can have children. The file `src/adapters.rs` declares `pub mod httpserver;`, Rust
looks for the child in `src/adapters/httpserver.rs`, and that one in turn declares `pub mod driver;`
and `pub mod handler;`, which live in `src/adapters/httpserver/`. Nothing in the code changes apart
from the `use` lines. The handler now calls `interactions::greet`:

```rust
use crate::domain::interactions;

async fn greet(Query(params): Query<GreetParams>) -> String {
    interactions::greet(&params.name)
}
```

The domain code is the essential complexity. The adapters make it usable in the real world. The
binaries in `src/bin` compose them into programs, and the acceptance tests check those programs
from the outside.

There's one more thing to tidy up. The acceptance test has four steps: build an image, start it and
wait until it listens, create a driver, and run the specification. The first two will be exactly the
same for a gRPC server. Shared test code goes into `tests/common/mod.rs`:

```rust
//! Runs our servers in Docker containers, so the acceptance tests can treat
//! them exactly like the images we would ship.

use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::{AsyncBuilder, AsyncRunner};
use testcontainers::{ContainerAsync, GenericBuildableImage, GenericImage};

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const WORKSPACE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

/// Builds an image from `dockerfile`, starts it and waits until the server
/// inside is listening. The container is removed when the value is dropped.
pub async fn start_docker_server(dockerfile: &str, port: u16) -> ContainerAsync<GenericImage> {
    GenericBuildableImage::new("scaling-acceptance-tests-v3", "latest")
        .with_dockerfile(format!("{CRATE_DIR}/{dockerfile}"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v3")
        .build_image()
        .await
        .expect("could not build the image")
        .with_exposed_port(port.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container")
}
```

The function returns the container, and the caller must hold on to it. As soon as it's dropped, the
container is removed. The test gets shorter:

```rust
mod common;

use std::time::Duration;

use common::start_docker_server;
use scaling_acceptance_tests_v3::adapters::httpserver::driver::Driver;
use scaling_acceptance_tests_v3::specifications::greet_specification;

const PORT: u16 = 8080;

#[tokio::test]
#[ignore = "needs Docker"]
async fn greeter_server_greets_people() {
    // given
    let server = start_docker_server("Dockerfile", PORT).await;
    let port = server.get_host_port_ipv4(PORT).await.unwrap();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .unwrap();
    let driver = Driver {
        base_url: format!("http://localhost:{port}"),
        client,
    };

    // then
    greet_specification(&driver).await;
}
```

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests/v3).

## A gRPC server

The new feature is a second way into the same domain code. Greeting itself doesn't change, so the
specification stays exactly as it is, and both the specification and the domain code get reused
unchanged. Only the plumbing in between is new.

## Write the test first

To keep the two servers apart, rename `tests/greeter_server.rs` to `tests/http_greeter_server.rs`
(and its test to `http_greeter_server_greets_people`). Then add `tests/grpc_greeter_server.rs`. It
looks a lot like the HTTP one, which is by design:

```rust
mod common;

use common::start_docker_server;
use scaling_acceptance_tests_v4::adapters::grpcserver::driver::Driver;
use scaling_acceptance_tests_v4::specifications::greet_specification;

const PORT: u16 = 50051;

#[tokio::test]
#[ignore = "needs Docker"]
async fn grpc_greeter_server_greets_people() {
    // given
    let server = start_docker_server("grpcserver.Dockerfile", PORT).await;
    let port = server.get_host_port_ipv4(PORT).await.unwrap();
    let driver = Driver {
        addr: format!("http://localhost:{port}"),
    };

    // then
    greet_specification(&driver).await;
}
```

The only differences: another Dockerfile, because it's another program, and another driver, one
that speaks gRPC.

## Try to run the test

```text
error[E0433]: cannot find `grpcserver` in `adapters`
 --> code/scaling-acceptance-tests/v4/tests/grpc_greeter_server.rs:4:44
  |
4 | use scaling_acceptance_tests_v4::adapters::grpcserver::driver::Driver;
  |                                            ^^^^^^^^^^ could not find `grpcserver` in `adapters`
```

## Make it compile, then watch it fail

Add `pub mod grpcserver;` to `src/adapters.rs`, `pub mod driver;` to the new
`src/adapters/grpcserver.rs`, and a driver that does nothing yet in
`src/adapters/grpcserver/driver.rs`:

```rust
use crate::specifications::{DriverError, Greeter};

pub struct Driver {
    pub addr: String,
}

impl Greeter for Driver {
    async fn greet(&self, _name: &str) -> Result<String, DriverError> {
        Ok(String::new())
    }
}
```

The test compiles, but there's no `grpcserver.Dockerfile` yet. It's the same as the HTTP one, except
for the binary and the port:

```dockerfile
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin scaling-acceptance-tests-v4-grpcserver

FROM debian:trixie-slim
COPY --from=builder /app/target/release/scaling-acceptance-tests-v4-grpcserver /usr/local/bin/greeter
EXPOSE 50051
CMD ["greeter"]
```

And a program, declared as another `[[bin]]` in `Cargo.toml`, in `src/bin/grpcserver.rs`:

```rust
fn main() {
    println!("implement me");
}
```

Run the test:

```text
thread 'grpc_greeter_server_greets_people' panicked at code/scaling-acceptance-tests/v4/tests/common/mod.rs:26:10:
could not start the container: WaitContainer(WaitLog(EndOfStream([b"implement me\n"])))
```

`testcontainers` waited for "listening on", but the program printed "implement me" and exited, so
the log ended without the line it was waiting for. Time to build a real gRPC server and client.

## Write enough code to make it pass

### A short gRPC primer

If gRPC is new to you, [grpc.io](https://grpc.io) has a good introduction. The name stands for a
*remote procedure call*: one program calls a function in another program over the network, almost as
if it were local. For us it's one more adapter in front of the domain code.

The twist is that you don't write the server and client from scratch. You describe the service with
**Protocol Buffers**, and a code generator writes the boring parts. Generators exist for most
mainstream languages, so a team using Java or Go can generate a client from the same file and talk to
our Rust service.

Create `proto/greet.proto`:

```protobuf
syntax = "proto3";

package greet;

service Greeter {
  rpc Greet (GreetRequest) returns (GreetReply);
}

message GreetRequest {
  string name = 1;
}

message GreetReply {
  string message = 1;
}
```

You don't need to know much Protocol Buffers to read this: a service with one method, `Greet`, plus
the message it takes and the message it returns. The numbers identify each field on the wire.

The Rust gRPC library is [tonic](https://docs.rs/tonic), and it uses [prost](https://docs.rs/prost)
for the messages. Code generation happens in a **build script**: a `build.rs` file next to
`Cargo.toml` that Cargo compiles and runs before it compiles the crate itself. Create it:

```rust
//! Generates the gRPC client and server code from `proto/greet.proto`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Use the protoc binary that ships with protoc-bin-vendored, so nobody
    // has to install the Protocol Buffers compiler.
    let mut config = tonic_prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path()?);

    tonic_prost_build::configure().compile_with_config(
        config,
        &["proto/greet.proto"],
        &["proto"],
    )?;
    Ok(())
}
```

The generator needs `protoc`, the Protocol Buffers compiler. Instead of asking everyone (and our
Dockerfile) to install it, the `protoc-bin-vendored` crate ships a `protoc` binary for each common
platform, and we hand its path to the generator. You'll often see build scripts set the `PROTOC`
environment variable instead. In edition 2024 `std::env::set_var` is `unsafe`, though, because
changing the environment can race with other threads, and this workspace forbids `unsafe` code.
`protoc_executable` does the same job safely.

The dependencies go into `Cargo.toml`. Build scripts get their own section:

```toml
[dependencies]
prost = { workspace = true }
tonic = { workspace = true }
tonic-prost = { workspace = true }

[build-dependencies]
protoc-bin-vendored = { workspace = true }
tonic-prost-build = { workspace = true }
```

The generated code ends up in Cargo's output folder. We pull it into a module in
`src/adapters/grpcserver.rs`:

```rust
pub mod driver;

/// Code generated from `proto/greet.proto` by `build.rs`.
pub mod proto {
    tonic::include_proto!("greet");
}
```

Now the driver can use the generated client:

```rust
use super::proto::GreetRequest;
use super::proto::greeter_client::GreeterClient;
use crate::specifications::{DriverError, Greeter};

pub struct Driver {
    pub addr: String,
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        // TODO: don't connect again for every call, fix once we're green
        let mut client = GreeterClient::connect(self.addr.clone()).await?;
        let request = GreetRequest {
            name: name.to_string(),
        };
        let reply = client.greet(request).await?;
        Ok(reply.into_inner().message)
    }
}
```

The generated `GreetRequest` is a plain struct with a `name` field. The client's methods return a
`tonic::Response`, and `into_inner` unwraps the message inside.

For the server side, tonic generates a trait that we must implement. Here's what it looks like in
the generated code:

```rust
#[async_trait]
pub trait Greeter: std::marker::Send + std::marker::Sync + 'static {
    async fn greet(
        &self,
        request: tonic::Request<super::GreetRequest>,
    ) -> std::result::Result<tonic::Response<super::GreetReply>, tonic::Status>;
}
```

(It's called `Greeter` because that's the name of the service in the `.proto` file. It has nothing to
do with our specification's `Greeter`, so we'll always refer to it through its module.)

Green comes first, so the first server lives entirely in `main`:

```rust
use scaling_acceptance_tests_v4::adapters::grpcserver::proto::greeter_server::{
    Greeter, GreeterServer,
};
use scaling_acceptance_tests_v4::adapters::grpcserver::proto::{GreetReply, GreetRequest};
use tokio::net::TcpListener;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;
use tonic::{Request, Response, Status};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:50051").await?;
    println!("listening on {}", listener.local_addr()?);

    Server::builder()
        .add_service(GreeterServer::new(GreetServer))
        .serve_with_incoming(TcpIncoming::from(listener))
        .await?;
    Ok(())
}

struct GreetServer;

#[tonic::async_trait]
impl Greeter for GreetServer {
    async fn greet(&self, _request: Request<GreetRequest>) -> Result<Response<GreetReply>, Status> {
        Ok(Response::new(GreetReply {
            message: "fixme".to_string(),
        }))
    }
}
```

- `main` binds the port itself and only then prints "listening on", so the readiness message is
  true when the test sees it. `TcpIncoming::from(listener)` hands the bound listener to tonic.
- `GreeterServer::new(...)` wraps our implementation in a service tonic can serve.
- `#[tonic::async_trait]` is needed because the generated trait uses the `async-trait` style.

Calling the domain code would be a one-line change, but let's run the test with the hard-coded
`"fixme"` first. That way we check that all the plumbing works before we worry about behaviour:

```text
thread 'grpc_greeter_server_greets_people' panicked at code/scaling-acceptance-tests/v4/src/specifications.rs:17:5:
assertion `left == right` failed
  left: "fixme"
 right: "Hello, Mike"
```

The driver reached our server inside the container and got an answer. Now use the domain code:

```rust
use scaling_acceptance_tests_v4::domain::interactions;

async fn greet(&self, request: Request<GreetRequest>) -> Result<Response<GreetReply>, Status> {
    let name = request.into_inner().name;
    Ok(Response::new(GreetReply {
        message: interactions::greet(&name),
    }))
}
```

Green. The specification that checks our HTTP server now checks a gRPC server as well.

## Refactor

We cut a few corners to get here. With the test green, we can fix them safely.

### Moving the server out of `main`

The `GreetServer` belongs with the other gRPC code, in `src/adapters/grpcserver/server.rs`. If the
service definition changes, every affected line should be in one place.

```rust
//! Answers gRPC calls by asking our domain code.

use tonic::{Request, Response, Status};

use super::proto::greeter_server::{self, GreeterServer};
use super::proto::{GreetReply, GreetRequest};
use crate::domain::interactions;

/// Our implementation of the `Greeter` service from `greet.proto`.
pub struct GreetServer;

impl GreetServer {
    /// Wraps the service so tonic can serve it.
    pub fn service() -> GreeterServer<GreetServer> {
        GreeterServer::new(GreetServer)
    }
}

#[tonic::async_trait]
impl greeter_server::Greeter for GreetServer {
    async fn greet(&self, request: Request<GreetRequest>) -> Result<Response<GreetReply>, Status> {
        let name = request.into_inner().name;
        Ok(Response::new(GreetReply {
            message: interactions::greet(&name),
        }))
    }
}
```

`main` is back to wiring things together:

```rust
use scaling_acceptance_tests_v4::adapters::grpcserver::server::GreetServer;
use tokio::net::TcpListener;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:50051").await?;
    println!("listening on {}", listener.local_addr()?);

    Server::builder()
        .add_service(GreetServer::service())
        .serve_with_incoming(TcpIncoming::from(listener))
        .await?;
    Ok(())
}
```

### One connection per driver

There's only one specification so far, but there will be more, and connecting again for every call
is wasteful. A tonic `Channel` can connect **lazily**: it's created without a connection, connects
on first use and then keeps the connection open. So the driver creates its client once:

```rust
use tonic::transport::Channel;

use super::proto::GreetRequest;
use super::proto::greeter_client::GreeterClient;
use crate::specifications::{DriverError, Greeter};

/// Drives our system through its gRPC API.
pub struct Driver {
    client: GreeterClient<Channel>,
}

impl Driver {
    /// Creates a driver for the server at `addr`, e.g. `http://localhost:50051`.
    ///
    /// It connects on first use and then keeps reusing the connection.
    /// Must be called from inside a tokio runtime.
    pub fn new(addr: String) -> Result<Driver, DriverError> {
        let channel = Channel::from_shared(addr)?.connect_lazy();
        Ok(Driver {
            client: GreeterClient::new(channel),
        })
    }
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        let request = GreetRequest {
            name: name.to_string(),
        };
        // Clients are cheap to clone, and they all share one connection.
        let reply = self.client.clone().greet(request).await?;
        Ok(reply.into_inner().message)
    }
}
```

The generated client's methods take `&mut self`, but `Greeter::greet` only has `&self`. Cloning the
client solves that cheaply: clones share the same underlying channel. In the test, the driver is now
created with `Driver::new(format!("http://localhost:{port}")).unwrap()`.

If you need "do this once, on first use" for something that has no lazy mode built in, look at
[`tokio::sync::OnceCell`](https://docs.rs/tokio/latest/tokio/sync/struct.OnceCell.html).

### A Dockerfile for both servers

The two Dockerfiles differ only in the binary they build. A Dockerfile can take **build arguments**,
so one file is enough:

```dockerfile
# Build stage: compile one of our servers with the full Rust toolchain.
FROM rust:1-slim-trixie AS builder
ARG bin_to_build
WORKDIR /app
COPY . .
RUN cargo build --release --bin scaling-acceptance-tests-v4-${bin_to_build} \
    && cp target/release/scaling-acceptance-tests-v4-${bin_to_build} /app/server

# Final stage: a small image with nothing but the compiled program.
FROM debian:trixie-slim
COPY --from=builder /app/server /usr/local/bin/server
CMD ["server"]
```

`start_docker_server` now takes the name of the binary and passes it as a build argument with
`BuildImageOptions`. Each binary gets its own image name, so the two images don't overwrite each
other:

```rust
use testcontainers::core::{BuildImageOptions, IntoContainerPort, WaitFor};

/// Builds an image for the binary `bin_to_build` (`"httpserver"` or
/// `"grpcserver"`), starts it and waits until the server inside is
/// listening. The container is removed when the value is dropped.
pub async fn start_docker_server(bin_to_build: &str, port: u16) -> ContainerAsync<GenericImage> {
    let image_name = format!("scaling-acceptance-tests-v4-{bin_to_build}");
    let options = BuildImageOptions::new().with_build_arg("bin_to_build", bin_to_build);

    GenericBuildableImage::new(image_name, "latest")
        .with_dockerfile(format!("{CRATE_DIR}/Dockerfile"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v4")
        .build_image_with(options)
        .await
        .expect("could not build the image")
        .with_exposed_port(port.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container")
}
```

The tests ask for their binary, `start_docker_server("grpcserver", PORT)` and
`start_docker_server("httpserver", PORT)`.

### Fast tests and slow tests

Acceptance tests check the system the way users see it, but compared with unit tests they:

- are slower
- give less focused feedback when they fail
- tell you nothing about the internal design

The [test pyramid](https://martinfowler.com/articles/practical-test-pyramid.html) sums up the mix you
want: lots of unit tests, a few acceptance tests. As a project grows, its acceptance tests can take
minutes, and people who just want to check a small change shouldn't have to wait for them every time.
Ideally, anyone who clones the project can run its tests with nothing more than Cargo (and Docker, for
the full suite).

That's what `#[ignore = "needs Docker"]` gives us. A plain `cargo test` runs the fast tests and lists
the slow ones as skipped:

```text
test grpc_greeter_server_greets_people ... ignored, needs Docker
test http_greeter_server_greets_people ... ignored, needs Docker
```

`cargo test -- --ignored` runs only the ignored tests, and `cargo test -- --include-ignored` runs
everything. In a CI pipeline you'd usually do the latter.

But look at what a plain `cargo test` checks now: the domain code, and nothing else. Neither
adapter is tested without Docker. Since specifications don't care which driver they get, we can add
a middle layer. Each adapter module gets a test that serves the adapter **in the test process**, on a
free port, and runs the specification against it with the real driver. In
`src/adapters/httpserver.rs`:

```rust
#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::{driver::Driver, handler};
    use crate::specifications::greet_specification;

    #[tokio::test]
    async fn greets_people_over_http() {
        // given
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async { axum::serve(listener, handler::router()).await });
        let driver = Driver {
            base_url,
            client: reqwest::Client::new(),
        };

        // then
        greet_specification(&driver).await;
    }
}
```

and the same for gRPC in `src/adapters/grpcserver.rs`:

```rust
#[tokio::test]
async fn greets_people_over_grpc() {
    // given
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(
        Server::builder()
            .add_service(GreetServer::service())
            .serve_with_incoming(TcpIncoming::from(listener)),
    );
    let driver = Driver::new(addr).unwrap();

    // then
    greet_specification(&driver).await;
}
```

These run in milliseconds and check that the driver and the adapter really speak the same protocol.
What they can't check is the Dockerfile, the binary's `main` or the port inside the image. That's what
the slower container tests are for.

```text
test domain::interactions::tests::greets_people_by_name ... ok
test adapters::grpcserver::tests::greets_people_over_grpc ... ok
test adapters::httpserver::tests::greets_people_over_http ... ok
```

### How many acceptance tests?

Most of your tests should be quick unit tests, with acceptance tests kept for a handful of things.
Choosing those things is a judgement call. Good candidates are the behaviours the people paying for
the system would mention in a meeting, like "customers can check out", because those are what you
most need to see working from end to end. A path through several steps, such as signing up and then
logging in, is another. Edge cases are not, and neither are small variations of a journey that
already has an acceptance test: a unit test on the domain code gives you the same confidence for a
fraction of the cost.

The code is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests/v4).

## A new feature: cursing

All that effort should make the next feature easy. Building a system that is easy to change takes
work, but that work is much cheaper at the start of a project than later.

The new feature: our service learns to curse.

## Write the test first

This is new behaviour, so it starts with a specification:

```rust
/// Something that can be rude to people.
pub trait MeanGreeter {
    fn curse(&self, name: &str) -> impl Future<Output = Result<String, DriverError>> + Send;
}

/// Checks that `meany` curses people by name.
///
/// This is test code: it panics when the system misbehaves.
pub async fn curse_specification(meany: &impl MeanGreeter) {
    let got = meany.curse("Chris").await.expect("cursing failed");
    assert_eq!(got, "Go to hell, Chris!");
}
```

Pick one of the acceptance tests, the gRPC one here, and run the new specification in it as well:

```rust
// then
greet_specification(&driver).await;
curse_specification(&driver).await;
```

## Try to run the test

```text
error[E0277]: the trait bound `scaling_acceptance_tests_v5::adapters::grpcserver::driver::Driver: MeanGreeter` is not satisfied
  --> code/scaling-acceptance-tests/v5/tests/grpc_greeter_server.rs:19:25
   |
19 |     curse_specification(&driver).await;
   |     ------------------- ^^^^^^^ the trait `MeanGreeter` is not implemented for `scaling_acceptance_tests_v5::adapters::grpcserver::driver::Driver`
   |     |
   |     required by a bound introduced by this call
```

The driver doesn't know how to curse yet.

## Make it compile, then watch it fail

```rust
impl MeanGreeter for Driver {
    async fn curse(&self, _name: &str) -> Result<String, DriverError> {
        Ok(String::new())
    }
}
```

```text
thread 'grpc_greeter_server_greets_people' panicked at code/scaling-acceptance-tests/v5/src/specifications.rs:30:5:
assertion `left == right` failed
  left: ""
 right: "Go to hell, Chris!"
```

## Write enough code to make it pass

The service definition needs a `Curse` method:

```protobuf
service Greeter {
  rpc Greet (GreetRequest) returns (GreetReply);
  rpc Curse (GreetRequest) returns (GreetReply);
}
```

Reusing `GreetRequest` and `GreetReply` couples the two methods together, which isn't great. We'll
deal with that when we refactor. Right now we want a passing test.

There's no command to run to regenerate the code. Unless a build script says otherwise, Cargo
reruns it whenever a file in the package changes, so the next `cargo test` picks up the new method.

The client now has a `curse` method, so the driver can use it:

```rust
impl MeanGreeter for Driver {
    async fn curse(&self, name: &str) -> Result<String, DriverError> {
        let request = GreetRequest {
            name: name.to_string(),
        };
        let reply = self.client.clone().curse(request).await?;
        Ok(reply.into_inner().message)
    }
}
```

and the generated server trait now requires a `curse` method too, so the compiler sends us to
`GreetServer`:

```rust
async fn curse(&self, request: Request<GreetRequest>) -> Result<Response<GreetReply>, Status> {
    let name = request.into_inner().name;
    Ok(Response::new(GreetReply {
        message: format!("Go to hell, {name}!"),
    }))
}
```

The tests pass.

## Refactor

Over to you this time, with the finished code in v5 to compare against:

- Move the cursing rule out of the gRPC server into the domain, next to `greet`, and run the
  specification against it as a unit test with a `CurseAdapter` (a twin of `GreetAdapter`).
- Give `Curse` its own `CurseRequest` and `CurseReply` messages, so the two methods can change
  independently.
- Rename the test to `grpc_greeter_server_greets_and_curses_people`.

The domain ends up like this:

```rust
/// Tells `name` where to go.
pub fn curse(name: &str) -> String {
    format!("Go to hell, {name}!")
}
```

```rust
#[tokio::test]
async fn curses_people_by_name() {
    curse_specification(&CurseAdapter(curse)).await;
}
```

## The HTTP server learns to curse

Another exercise. The specification and the domain code already exist, so this should be quick:

- Run `curse_specification` in the HTTP acceptance test (and in the in-process adapter test).
- Implement `MeanGreeter` for the HTTP driver.
- Add a `/curse` route to the router that calls the domain code.

Work in small steps and run the tests often. Here's one way to end up, starting with the router:

```rust
pub(crate) const GREET_PATH: &str = "/greet";
pub(crate) const CURSE_PATH: &str = "/curse";

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new()
        .route(GREET_PATH, get(greet))
        .route(CURSE_PATH, get(curse))
}

#[derive(Deserialize)]
struct NameParams {
    #[serde(default)]
    name: String,
}

async fn greet(Query(params): Query<NameParams>) -> String {
    interactions::greet(&params.name)
}

async fn curse(Query(params): Query<NameParams>) -> String {
    interactions::curse(&params.name)
}
```

The driver shares its HTTP code between both methods, and uses the same path constants as the
router, so the two can't drift apart:

```rust
impl Driver {
    async fn get_text(&self, path: &str, name: &str) -> Result<String, DriverError> {
        let url = Url::parse_with_params(&format!("{}{path}", self.base_url), [("name", name)])?;
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        self.get_text(GREET_PATH, name).await
    }
}

impl MeanGreeter for Driver {
    async fn curse(&self, name: &str) -> Result<String, DriverError> {
        self.get_text(CURSE_PATH, name).await
    }
}
```

## A new rule, driven by a unit test

Not every change deserves an acceptance test. When the concerns are separated well, the variations
and edge cases of a business rule are easiest to drive with unit tests on the domain code.

New rule: if the name is empty, greet the whole world. That's a variation of greeting, so a unit test
next to `greet` is enough:

```rust
#[test]
fn greets_the_world_when_the_name_is_empty() {
    assert_eq!(greet(""), "Hello, World");
}
```

```text
assertion `left == right` failed
  left: "Hello, "
 right: "Hello, World"
```

```rust
/// Greets `name`, or the whole world if we don't know who is there.
pub fn greet(name: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };
    format!("Hello, {name}")
}
```

It passes, and both servers follow the new rule without any further work, because they both call the
same domain function.

The code is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/scaling-acceptance-tests/v5).

## Wrapping up

To keep a system cheap to change, its acceptance tests have to work for you instead of becoming a
maintenance burden. Built well, they can even lead the way: they describe the next behaviour you want
and tell you when you've got there.

Picture someone from the business asking for a new feature. You write down the behaviour as a
specification, in domain terms and with no technology in it. That specification becomes the
goal for the work. Techniques from behaviour-driven development such as
[Example Mapping](https://cucumber.io/blog/bdd/example-mapping-introduction/) help you find the
right examples before you write any code.

A good test for your specifications: hand them to the least technical person who understands the
domain. If they can follow them, you've kept the accidental complexity out. Specifications like that
double as documentation of what the system does, which is the idea behind tools such as
[Cucumber](https://cucumber.io).

### The ideas

- Specifications describe the essential complexity of the problem and leave the accidental
  complexity to drivers. That's what lets one specification check the domain code, an in-process
  adapter and a container.
- `testcontainers` can build the image you intend to ship and run it from a test, so you check the
  real artefact on your own machine.
- A short introduction to multi-stage Docker builds for Rust programs.
- gRPC with tonic: a `.proto` file, code generation in `build.rs` with `tonic-prost-build`, and
  `protoc-bin-vendored` so nobody needs to install `protoc`.
- We didn't start with a fancy folder structure. The structure grew out of the work: adapters,
  domain and specifications appeared when the code needed them.

### Rust

- A trait method can return `impl Future<Output = ...> + Send`, and implementors can still write
  `async fn`. That's the recommended shape for async methods in public traits.
- `Box<dyn Error + Send + Sync>` lets every driver return its own kind of error.
- A newtype such as `GreetAdapter<F>(F)` adapts a plain function to a trait.
- Modules nest through files: `adapters.rs` declares `pub mod httpserver;`, which lives in
  `adapters/httpserver.rs`.
- `#[ignore = "reason"]` keeps slow tests out of a plain `cargo test`. `--ignored` and
  `--include-ignored` bring them back.
- A build script (`build.rs`) runs before the crate is compiled and can generate code, which
  `tonic::include_proto!` pulls in.

### Reading list

- Our "DSL" is just a couple of traits. That's enough for now, but as a system grows it can get
  clumsy. The [Screenplay pattern](https://cucumber.io/blog/bdd/understanding-screenplay-part-1/)
  is one way to structure larger specifications.
- [Growing Object-Oriented Software, Guided by Tests](http://www.growing-object-oriented-software.com)
  shows this outside-in style in depth. If you've enjoyed this book, you'll get a lot out of it.
- Try a third adapter: a small website with forms to greet and curse, and a driver that controls a
  real browser through WebDriver. The specifications won't need to change, which is the whole point.
