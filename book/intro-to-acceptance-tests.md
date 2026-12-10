# Introduction to acceptance tests

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/graceful-shutdown)**

Servers don't run forever. You deploy a new version, the platform moves your service to another
machine, traffic drops and the autoscaler removes a copy. Each time, a running process gets told to
stop. What it does in the next second decides whether some unlucky user sees an error page.

This chapter is about stopping well, which is called **graceful shutdown**. We'll add it to a small
axum server, and then write a test that proves it works by starting the *real* program, sending it a
real signal and watching what happens from the outside. That kind of test is an **acceptance test**,
and it's a different tool from the unit tests you have written so far.

By the end of this chapter you will have seen:

- how to shut down an axum server gracefully with `tokio::signal`
- how an integration test can start one of your crate's binaries with `CARGO_BIN_EXE_<name>`
- how to send a process a Unix signal from a test and check how it exits
- what acceptance tests are good at, what they cost and where they sit next to unit tests

## How a platform stops your program

A lot of software runs on [Kubernetes](https://kubernetes.io/) these days, so let's use it as the
example. Other platforms behave much the same.

When Kubernetes wants to stop a pod (one running copy of your service), it doesn't pull the plug
straight away. It sends the process a `SIGTERM` signal first. That's a polite request: "please
finish up and exit". Then it waits for a grace period, 30 seconds by default. If the process is still
alive after that, it gets `SIGKILL`, and `SIGKILL` can't be caught or ignored. The kernel simply
ends the process.

Teams that deploy many times a day go through this cycle constantly. Each deploy replaces every pod,
and each replaced pod receives a `SIGTERM`.

## An abrupt stop

If a program does nothing special, `SIGTERM` ends it immediately. That's the default action for that
signal. For a web server this is bad news for every request that is being worked on at that moment:
the connection drops, and the client gets no response at all, or an error from a proxy in between.

Picture a pipeline whose end-to-end tests call your API while a deploy is happening. Every now and
then a test fails because the server vanished halfway through a request. Nothing is actually wrong
with the code, but somebody still has to stop what they are doing and investigate. Real users hit the
same problem, only nobody tells you about it.

## A polite stop

A graceful server reacts to `SIGTERM` in three steps:

1. stop accepting new connections
2. let the requests that are already in flight finish
3. exit

The new copy of the service is already taking traffic by then, so nothing is lost.

## Shutting down axum gracefully

axum has this built in. `axum::serve(listener, app)` gives you a server, and
[`with_graceful_shutdown`](https://docs.rs/axum/latest/axum/serve/struct.Serve.html#method.with_graceful_shutdown)
takes a **future** that acts as the trigger. As soon as that future completes, axum stops accepting
connections and waits for the open ones to finish. The future can be anything: a signal from the
operating system, a message on a channel, a `CancellationToken`.

The signals themselves come from [`tokio::signal`](https://docs.rs/tokio/latest/tokio/signal/index.html).
`tokio::signal::ctrl_c()` completes on Ctrl-C (`SIGINT`), and
`tokio::signal::unix::signal(SignalKind::terminate())` gives you a stream of `SIGTERM`s.

> **Coming from Go:** Go's `http.Server.Shutdown` plus `signal.Notify` does the same job. In Rust the
> trigger is a future instead of a channel, and `tokio::select!` waits for whichever signal arrives
> first.

### The server

We need a program to experiment with. Its only handler is slow on purpose, so a request is in flight
long enough for us to interrupt it. Put this in `src/lib.rs`:

```rust
use std::time::Duration;

use axum::{Router, routing::get};
use tokio::net::TcpListener;

/// How long the slow handler takes to answer.
pub const SLOW_RESPONSE_DELAY: Duration = Duration::from_secs(1);

/// The routes of our application.
pub fn app() -> Router {
    Router::new().route("/", get(slow_handler))
}

/// Takes its time, then says hello.
async fn slow_handler() -> &'static str {
    tokio::time::sleep(SLOW_RESPONSE_DELAY).await;
    "Hello, world"
}

/// Serves [`app`] on `listener` until `shutdown` completes.
///
/// After that it stops accepting new connections, lets every request that is
/// already in flight finish, and only then returns.
pub async fn serve(
    listener: TcpListener,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, app())
        .with_graceful_shutdown(shutdown)
        .await
}
```

A quick tour of the axum parts, since the application chapters introduce axum properly later:

- A `Router` maps paths to handlers. `get(slow_handler)` says "call `slow_handler` for `GET`
  requests to `/`".
- A handler is an `async fn`. Its return value becomes the response, and a `&'static str` turns into
  a `200 OK` with that text as the body.
- `axum::serve` takes a tokio `TcpListener` that is already bound to a port, plus the router.

The interesting part is `serve`. It doesn't decide *what* triggers the shutdown. The caller passes
that in as `shutdown`, any future that produces `()`. This is dependency injection again, with a
future as the dependency. The `Send + 'static` bounds are there because axum runs the future on
another task, which might be on another thread and might outlive the function that created it.

### A unit test

Because the trigger is injected, a test can use a trigger it controls. A `CancellationToken` from
the Context chapter fits nicely:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn finishes_in_flight_requests_before_shutting_down() {
        // given
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let shutdown = CancellationToken::new();
        let server = tokio::spawn(serve(listener, shutdown.clone().cancelled_owned()));

        // when
        let in_flight = tokio::spawn(reqwest::get(url.clone()));
        tokio::time::sleep(Duration::from_millis(50)).await;
        shutdown.cancel();

        // then
        let response = in_flight.await.unwrap().unwrap();
        assert_eq!(response.text().await.unwrap(), "Hello, world");
        server.await.unwrap().unwrap();
        assert!(
            reqwest::get(url).await.is_err(),
            "server still accepts requests"
        );
    }
}
```

- Binding to port `0` lets the operating system pick any free port, so tests never fight over one.
- `cancelled_owned()` returns a future that owns its own clone of the token. That makes it
  `'static`, which `serve` asks for. (`cancelled()` borrows the token, so it can't outlive it.)
- We start a request, wait 50 milliseconds so it's surely in flight, then pull the trigger. The
  request still gets its full answer, `serve` returns `Ok`, and new requests are refused.

`reqwest` and `tokio-util` are only needed by tests, so they go under `[dev-dependencies]` in
`Cargo.toml`.

```text
running 1 test
test tests::finishes_in_flight_requests_before_shutting_down ... ok
```

### Listening for signals

Finally `src/main.rs` turns all of this into a program:

```rust
use std::env;

use graceful_shutdown_v1::serve;
use tokio::net::TcpListener;
use tokio::signal;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    println!("listening on {}", listener.local_addr()?);

    serve(listener, shutdown_signal()).await?;

    println!("shut down gracefully, every response was sent");
    Ok(())
}

/// Completes when the process receives Ctrl-C (SIGINT) or SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        // Without a signal handler we can't shut down gracefully, so crashing is fine.
        signal::ctrl_c().await.expect("failed to listen for Ctrl-C");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    // Other platforms have no SIGTERM, so wait for Ctrl-C only.
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
```

- The port comes from the `PORT` environment variable, with `8080` as the default. Being able to
  choose the port will matter in a moment.
- `#[cfg(unix)]` compiles the `SIGTERM` part only on Unix-like systems. Windows has no such signal,
  so there we use `std::future::pending()`, a future that never completes.
- `tokio::select!` waits for both futures and finishes as soon as either one does.
- `main` is allowed to `expect`: if we can't even install a signal handler, crashing on startup is
  the honest thing to do.

The library name is `graceful_shutdown_v1` because every step of this book lives in its own crate.
In a real project the crate would just be called something like `greeter`.

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/graceful-shutdown/v1).

## Fast feedback and slow feedback

The unit test proves that `serve` drains in-flight requests when its trigger fires. That's useful,
and it runs in about a second. But it doesn't touch `main` at all. Does `main` really pass the signal
future in? Does `SIGTERM` (not only Ctrl-C) trigger it? Does the process exit with a success code
afterwards? A typo in `shutdown_signal` would slip straight past our test.

So you try it by hand. Start the server in one terminal:

```sh
cargo run
```

```text
listening on 127.0.0.1:8080
```

Send it a request from a second terminal:

```sh
curl localhost:8080
```

And while `curl` is still waiting, quickly send `SIGTERM` from a third one:

```sh
pkill -TERM -f graceful-shutdown-v1
```

`curl` still prints its answer:

```text
Hello, world
```

and the server says goodbye:

```text
shut down gracefully, every response was sent
```

It works! But think about doing that after every change. Three terminals, a race against a
one-second timer, and reading output with your own eyes. It's slow, easy to get wrong and boring,
which means it will be skipped exactly when it matters. You also can't run it in a CI pipeline.
Every manual check you repeat is a test waiting to be automated.

## Acceptance tests

Almost every test so far in this book has been a unit test: a small piece of code tested in
isolation, in milliseconds. Unit tests let you refactor without fear, push you towards a modular
design and tell you exactly what broke. Keep writing lots of them.

Still, each one only sees a small part of the system. Nothing in a unit test proves that the parts
are wired together correctly into a program that does what your users need. If you want to be able
to ship at any moment, you need a check for that too, and it can't be manual. That's the job of an
**acceptance test**.

### A definition

An acceptance test treats your system as a **black box**: it can't see the code inside. It
uses the system the way a user or another program would, through its public surface (an HTTP API, a
command line, a web page) and only checks what it can observe from out there. You'll also hear them
called functional tests or end-to-end tests.

Not being able to look inside is the point. The test can't take shortcuts, poke at private state or
call a helper that real users never call, so when it passes, it passed for the same reasons the
system will work for real users.

You have seen a milder version of this idea already: integration tests in Rust's `tests/` folder can
only use the crate's public API. An acceptance test goes one step further and only sees the
compiled program.

### What you get

- When they pass, the whole system behaves as intended, not just its pieces.
- They do what manual testing does, but faster, more reliably and at no human cost.
- They document how the system behaves, and unlike a wiki page, they fail when that documentation
  stops being true.
- No test doubles. Everything is real.

### What they cost

- They take more effort to write. Starting processes, picking ports and waiting for readiness is
  fiddly code.
- They are slow. Ours waits for real network round trips and a deliberately slow handler.
- They depend on how the system is deployed and started, so changes there ripple into the tests.
- When one fails, it tells you *that* something is wrong, rarely *where*. Debugging can take a while.
- They say nothing about the internal quality of the code. A tangled mess can pass them just fine.
- Some situations are impractical to set up from the outside, like a disk filling up halfway through
  a request.

So relying on acceptance tests alone is a mistake. A suite with hundreds of them becomes slow and
expensive to maintain, and it drags down your **lead time**: the time between a change being merged
and that change running in production. Teams that deploy many times a day aim to keep this in the
range of minutes, and a test suite that takes an hour makes that impossible.

The usual guide is the [test pyramid](https://martinfowler.com/articles/practical-test-pyramid.html):
a wide base of fast unit tests, a smaller layer of integration tests, and a few acceptance tests at
the top for the journeys that matter most.

## Writing the acceptance test

Our manual check had these steps, and the test will do the same:

1. Build the program.
2. Start it, and wait until it accepts connections.
3. Send it a request.
4. Before the response arrives, send `SIGTERM`.
5. Check that the response arrives anyway.
6. Check that the server then refuses new requests and exits successfully.

Step 1 is free in Rust. When you run `cargo test`, Cargo builds every binary of the package before
it compiles the integration tests in `tests/`, and it tells those tests where the binaries are with
an environment variable named `CARGO_BIN_EXE_<name>`. The variable exists at *compile time*, so you
read it with the `env!` macro, which turns it into a `&'static str` and fails the build if the
variable is missing.

> **Coming from Go:** in Go you shell out to `go build` from the test and clean up the binary
> afterwards. Cargo has already built it, and it lives in the `target` folder.

### Write the test first

The test lives in `tests/graceful_shutdown.rs`, outside the library, where it can only use the
program from the outside:

```rust
// Sending SIGTERM only makes sense on Unix-like systems.
#![cfg(unix)]

mod common;

use std::time::Duration;

use common::{TestProgram, assert_can_get, assert_cant_get};

const PROGRAM: &str = env!("CARGO_BIN_EXE_graceful-shutdown-v2");

#[tokio::test]
async fn finishes_in_flight_requests_when_terminated() {
    // given
    let mut program = TestProgram::launch(PROGRAM).await;
    assert_can_get(program.url()).await;

    // when
    tokio::join!(
        assert_can_get(program.url()),
        program.send_sigterm_after(Duration::from_millis(50)),
    );

    // then
    assert_cant_get(program.url()).await;
    assert!(program.wait_for_exit().await.success());
}
```

We write the test the way we'd like to read it and invent the helpers as we go:

- `#![cfg(unix)]` with a `!` applies to the whole file. On Windows this test file compiles to
  nothing, instead of failing over a signal that doesn't exist there.
- The first `assert_can_get` checks the server works at all before we start interrupting it.
- The **when** part fires a slow request and, 50 milliseconds later, the signal. Rust futures are
  lazy: calling `assert_can_get(...)` only *builds* a future, and nothing happens until someone
  polls it. `tokio::join!` polls both futures at the same time and waits until both are done, so
  the request is in flight when the signal arrives.
- Afterwards the server should refuse connections and exit with a success status.

### Try to run the test

```sh
cargo test
```

```text
error[E0583]: file not found for module `common`
 --> tests/graceful_shutdown.rs:4:1
  |
4 | mod common;
  | ^^^^^^^^^^^
  |
  = help: to create the module `common`, create file "tests/common.rs" or "tests/common/mod.rs"
```

### Make it compile, then watch it fail

The compiler offers two places for the module, but in the `tests` folder only one of them works for
us. Cargo treats *every* `.rs` file directly inside `tests/` as a separate test crate, so
`tests/common.rs` would be run as a (test-less) test of its own. Files in a subfolder are left alone,
so shared helpers go in `tests/common/mod.rs`, and each test file that needs them says `mod common;`.

Here is the code that does the boring work of running a program for a test:

```rust
//! Helpers for black-box tests: start one of our binaries, talk to it over
//! HTTP and send it signals, just like a user or Kubernetes would.

use std::net::TcpListener;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

/// A running copy of one of our binaries. Dropping it kills the process.
pub struct TestProgram {
    process: Child,
    url: String,
}

impl TestProgram {
    /// Starts `binary` on a free port and waits until it accepts connections.
    pub async fn launch(binary: &str) -> TestProgram {
        let port = free_port();
        let process = Command::new(binary)
            .env("PORT", port.to_string())
            .stdout(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .expect("could not start the program");

        wait_for_server_listening(port).await;

        TestProgram {
            process,
            url: format!("http://127.0.0.1:{port}"),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Waits for `delay`, then sends SIGTERM, like Kubernetes does to stop a pod.
    pub async fn send_sigterm_after(&self, delay: Duration) {
        sleep(delay).await;
        let pid = self.process.id().expect("the program is not running");
        let status = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status()
            .expect("could not run kill");
        assert!(status.success(), "kill -TERM {pid} failed");
    }

    /// Waits until the program has exited and returns how it ended.
    pub async fn wait_for_exit(&mut self) -> ExitStatus {
        timeout(Duration::from_secs(5), self.process.wait())
            .await
            .expect("the program did not exit in time")
            .expect("could not wait for the program")
    }
}

/// Asks the OS for a port nobody is using right now.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("could not find a free port");
    listener.local_addr().expect("no local address").port()
}

async fn wait_for_server_listening(port: u16) {
    for _ in 0..30 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return;
        }
        sleep(Duration::from_millis(100)).await;
    }
    panic!("nothing seems to be listening on port {port}");
}
```

Most of it is plumbing, but a few decisions are worth a closer look:

- **A free port for every run.** `free_port` binds to port `0`, reads which port the OS handed out
  and closes the listener again. The program then gets that number through `PORT`. Two tests running
  side by side never collide, and neither do tests and a server you left running on 8080. There's a
  tiny window in which another process could grab the port in between, which is a fine trade for a
  test.
- **Waiting for readiness.** A freshly started process needs a moment before it listens. Sending a
  request too early fails for the wrong reason, and sleeping for a fixed time is either too slow or
  too flaky. So we try to open a TCP connection every 100 ms, and give up with a clear message
  after three seconds.
- **Cleaning up with `Drop`.** `kill_on_drop(true)` tells tokio to kill the child process when the
  `Child` value is dropped. `TestProgram` owns the `Child`, so the server goes away when the test
  ends, *even if it panicked halfway through*. Nobody has to remember to call a cleanup function.
- **Sending the signal.** `kill -TERM <pid>` is exactly what you'd type in a terminal, run with
  `std::process::Command`. The standard library has no portable API for sending signals, and running
  `kill` keeps us free of `unsafe` code and extra crates.
- **Timeouts everywhere.** `tokio::time::timeout` wraps a future and gives up after a while. A
  hanging process should fail the test with a message, not hang your CI job forever.
- `stdout(Stdio::null())` hides the program's `println!`s from the test output. Its `stderr` still
  comes through, so if the program panics you'll see why.

The two assertion helpers go into the same file:

```rust
/// Fails unless a GET to `url` succeeds within three seconds.
pub async fn assert_can_get(url: &str) {
    match timeout(Duration::from_secs(3), reqwest::get(url)).await {
        Ok(Ok(response)) => assert!(
            response.status().is_success(),
            "GET {url} answered {}",
            response.status()
        ),
        Ok(Err(err)) => panic!("GET {url} failed: {err}"),
        Err(_) => panic!("timed out waiting for GET {url}"),
    }
}

/// Fails unless a GET to `url` fails within half a second.
pub async fn assert_cant_get(url: &str) {
    match timeout(Duration::from_millis(500), reqwest::get(url)).await {
        Ok(Ok(response)) => panic!("GET {url} should fail, but answered {}", response.status()),
        Ok(Err(_)) => {}
        Err(_) => panic!("timed out waiting for GET {url} to fail"),
    }
}
```

`timeout` wraps the `Result` from `reqwest` in another `Result`, so there are three cases: an
answer, a request error, or no news in time. Matching on the nested `Ok(Ok(..))` and `Ok(Err(..))`
spells them all out.

Since these helpers are `async`, we can't use `#[track_caller]` on them. The compiler warns that it
would do nothing:

```text
warning: `#[track_caller]` on async functions is a no-op
```

A failure will point at the helper instead of the test, which is why every panic message includes
the URL and what went wrong.

Integration tests can use the crate's dev-dependencies, so `reqwest` is already available from the
unit test, and `tokio` is a normal dependency anyway. Run the tests:

```text
running 1 test
test finishes_in_flight_requests_when_terminated ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.12s
```

### Make sure it can fail

It passed straight away, because the program already existed when we wrote the test. A test you
have never seen fail hasn't proved anything yet, so let's break the program on purpose. Change the
end of `main` to serve the app without any shutdown trigger (and import `app` instead of `serve`):

```rust
axum::serve(listener, app()).await
```

and run the tests again:

```text
running 1 test
test finishes_in_flight_requests_when_terminated ... FAILED

---- finishes_in_flight_requests_when_terminated stdout ----

thread 'finishes_in_flight_requests_when_terminated' panicked at tests/common/mod.rs:85:25:
GET http://127.0.0.1:64096 failed: error sending request for url (http://127.0.0.1:64096/)
```

That's precisely the failure our users would get: the request was cut off. Put the graceful
shutdown back, and the test passes again.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/graceful-shutdown/v2).

## A program without grace

The difference between the two behaviours is the whole point of this chapter, so let's keep both
around. A second binary serves the same app with no shutdown trigger. Binaries in `src/bin/` are
found automatically, but we give it an explicit, unique name in `Cargo.toml`:

```toml
[[bin]]
name = "graceful-shutdown-v3-without-grace"
path = "src/bin/without_graceful_shutdown.rs"
```

```rust
//! The same server, minus the graceful shutdown. Kept around so the
//! acceptance tests can show what goes wrong without it.

use std::env;

use graceful_shutdown_v3::app;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    println!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app()).await
}
```

Its acceptance test, `tests/without_graceful_shutdown.rs`, reuses every helper and expects the
opposite outcome:

```rust
// Sending SIGTERM only makes sense on Unix-like systems.
#![cfg(unix)]

mod common;

use std::os::unix::process::ExitStatusExt;
use std::time::Duration;

use common::{TestProgram, assert_can_get, assert_cant_get};

const PROGRAM: &str = env!("CARGO_BIN_EXE_graceful-shutdown-v3-without-grace");
const SIGTERM: i32 = 15;

#[tokio::test]
async fn drops_in_flight_requests_when_terminated() {
    // given
    let mut program = TestProgram::launch(PROGRAM).await;
    assert_can_get(program.url()).await;

    // when
    tokio::join!(
        assert_cant_get(program.url()),
        program.send_sigterm_after(Duration::from_millis(50)),
    );

    // then
    assert_cant_get(program.url()).await;
    assert_eq!(program.wait_for_exit().await.signal(), Some(SIGTERM));
}
```

A process that was killed by a signal has no exit code. On Unix, the
[`ExitStatusExt`](https://doc.rust-lang.org/std/os/unix/process/trait.ExitStatusExt.html) trait adds
a `signal()` method to `ExitStatus` that tells you which signal ended it. Here it's 15, `SIGTERM`.

You can see the same thing by hand. Start this binary, `curl` it and send `SIGTERM`, and `curl`
reports:

```text
curl: (52) Empty reply from server
```

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/graceful-shutdown/v3).

## Was it worth it?

The helpers in `tests/common/mod.rs` took some effort. That's typical for acceptance tests: the
ceremony of starting, waiting and cleaning up is the hard part. But it's written once, and the tests
on top of it are short and read like a description of the behaviour.

Here is the whole crate being tested:

```text
     Running unittests src/lib.rs

test tests::finishes_in_flight_requests_before_shutting_down ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s

     Running tests/graceful_shutdown.rs

test finishes_in_flight_requests_when_terminated ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.12s

     Running tests/without_graceful_shutdown.rs

test drops_in_flight_requests_when_terminated ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.17s
```

A few seconds, and we know that the real binary, started the way a platform starts it, survives a
real `SIGTERM` without dropping a request. No terminals, no racing a timer, and it runs in CI on every
commit.

## Wrapping up

You added a new kind of test to your toolbox. The details of an acceptance test depend on what you
are building, but the idea is always the same: drive the system through the same door your users
use. For an HTTP API that means an HTTP client. For a website it means a real (headless) browser
clicking links and filling in forms. For a command-line tool it means running the binary with
arguments and reading its output.

### Bigger systems

Our program is a single process with no dependencies, which is rare. Real services talk to databases,
queues and other services, and an acceptance test needs all of those running too. Tools such as
Docker Compose or Testcontainers can start that environment for you. The next chapter uses
Testcontainers.

### Writing them first

Here we wrote the acceptance tests after the code. You can also start with one: write the acceptance
test for a feature first, watch it fail, and let it guide the smaller unit-tested steps until it
passes. As a system grows, though, acceptance tests can become slow, brittle and painful to change.
The next chapter shows how to drive development with them while keeping that cost under control.

### For library authors

If you publish a crate, a small example program with an acceptance test like ours shows people that
your crate really does what its README claims, in a real program. Rust also gives you
[documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html):
code examples in doc comments that `cargo test` compiles and runs, so your examples can't quietly
go stale.

### Rust

- `axum::serve(...).with_graceful_shutdown(future)` stops accepting connections when the future
  completes, and waits for in-flight requests to finish.
- `tokio::signal::ctrl_c()` and `tokio::signal::unix::signal(SignalKind::terminate())` turn OS signals
  into futures, and `tokio::select!` waits for the first one.
- `#[cfg(unix)]` and `#![cfg(unix)]` keep Unix-only code and tests away from other platforms.
- Integration tests find the crate's binaries through `env!("CARGO_BIN_EXE_<name>")`. Cargo builds
  them before the tests run.
- Shared test helpers live in `tests/common/mod.rs`, because each file directly in `tests/` is its
  own test crate.
- `tokio::process::Command` with `kill_on_drop(true)` ties a child process to a value's lifetime, so
  `Drop` cleans up even when a test panics.
- `ExitStatusExt::signal()` tells you which signal ended a process.

### TDD

- Unit tests are fast and precise, but they can't prove that the pieces add up to a working program.
- Acceptance tests can. They treat the program as a black box and exercise it the way its users do.
- They are slower, costlier and less precise when they fail, so write few of them and save them for
  the behaviour that matters most. Unit tests remain the bulk of your suite.
- Even a test written after the code should be seen failing once, by breaking the code on purpose.
