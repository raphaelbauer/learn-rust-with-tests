# WebSockets

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/websockets)**

The last feature of our poker app brings the game to the browser.

## Where we are

We have two programs built from one library:

- **A command line app** asks how many people are playing, announces each new blind as time goes by,
  and records the winner when someone types `Ruth wins`.
- **A web server** records wins sent to `/players/{name}` and shows the league at `/league`.

Both use the same `game.db.json`.

## What's next

The product owner likes the command line app, but not everyone at the table wants to look at a
terminal. She'd like a web page: type in the number of players, start the game, see the current blind
change by itself as time passes, and finally enter the winner, who gets recorded in the league like
before.

Two new things are needed:

- The server has to serve an HTML page. So far it only returned text and JSON.
- The server has to **push** messages to the browser whenever a blind goes up. With plain HTTP, the
  browser asks and the server answers, so the browser would have to keep asking. A
  [WebSocket](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API) solves that. It starts
  as an HTTP request and then becomes a two-way connection that stays open, so both sides can send
  messages whenever they like.

That's quite a lot of new ground, so we'll take the smallest useful step first: a page that records a
winner over a WebSocket. Once that works, we'll add the blinds.

### What about the JavaScript?

The page needs a little JavaScript, and we won't test it. You could, with a JavaScript test runner or
a browser automation tool, but that's a book of its own. We'll keep the script tiny and keep the logic
on the server, where our tests can reach it.

## The code so far

We continue from [time-paused-clock v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time-paused-clock/v3). The router looks like this:

```rust
pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/league", get(league))
        .route("/players/{name}", get(show_score).post(process_win))
        .with_state(store)
}
```

## Write the test first

The page will live at `/game`. The simplest thing to check is that asking for it works at all. In the
tests in `src/server.rs`:

```rust
#[tokio::test]
async fn get_game_returns_200() {
    let app = player_server(Arc::new(StubPlayerStore::default()));

    let response = send(app, Request::get("/game").body(Body::empty()).unwrap()).await;

    assert_status(&response, StatusCode::OK);
}
```

## Try to run the test

```text
thread 'server::tests::get_game_returns_200' (28846118) panicked at src/server.rs:136:9:
assertion `left == right` failed: did not get correct status
  left: 404
 right: 200
```

## Write enough code to make it pass

One more route:

```rust
.route("/game", get(play_game))
```

```rust
async fn play_game() -> StatusCode {
    StatusCode::OK
}
```

## Refactor

The request gets a helper, like the others:

```rust
fn new_game_request() -> Request<Body> {
    Request::get("/game").body(Body::empty()).unwrap()
}
```

Now for the actual page, in `src/game.html`. For this first step it only has a text box for the
winner:

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>Poker night</title>
</head>
<body>
<main>
    <h1>Poker night</h1>
    <form id="winner-form">
        <label for="winner">Who won?</label>
        <input type="text" id="winner" required>
        <button type="submit">Record the win</button>
    </form>
    <p id="status"></p>
</main>
<script>
    const form = document.getElementById('winner-form');
    const winner = document.getElementById('winner');
    const status = document.getElementById('status');

    const socket = new WebSocket('ws://' + location.host + '/ws');

    form.addEventListener('submit', event => {
        event.preventDefault();
        socket.send(winner.value);
        status.textContent = 'Recorded a win for ' + winner.value + '.';
    });
</script>
</body>
</html>
```

The script opens a WebSocket to `/ws` as soon as the page loads, and sends the winner's name when the
form is submitted. Browsers have WebSockets built in, so there's nothing to install.

How does the page get to the browser? We build it right into the program:

```rust
/// The web page for playing a game, built into the program at compile time.
const GAME_HTML: &str = include_str!("game.html");

async fn play_game() -> Html<&'static str> {
    Html(GAME_HTML)
}
```

- [`include_str!`](https://doc.rust-lang.org/std/macro.include_str.html) reads a file **while
  compiling** and turns its contents into a `&'static str`. The path is relative to the source file
  that uses it. The page becomes part of the binary, so there's no file to find at runtime, and no
  surprises when the server is started from a different folder.
- axum's [`Html`](https://docs.rs/axum/latest/axum/response/struct.Html.html) wrapper sends the text
  with the `content-type: text/html; charset=utf-8` header, so the browser knows to show a page.

> **Coming from Go:** the Go version loads an HTML template from disk when the server runs, which
> means the program has to be started from the right folder to find it. With `include_str!`, a
> missing file is a compile error instead. The price is that changing the page means rebuilding the
> program.

### What about testing the page itself?

We could compare the response with the whole HTML file, but that test would break every time someone
moved a `<div>`, even when nothing is wrong. We could drive a real browser, but that's slow and a lot
of machinery for a page this small. The page has hardly any logic of its own, and it gets compiled in,
so there's little that can go wrong between the file and the response. We'll check it by hand: run
the server and open `http://localhost:5000/game`.

## Write the test first

Next: when a message arrives over a WebSocket, its text is the winner of a game.

So far our tests sent requests straight into the router with `oneshot`. A WebSocket needs a real,
long-lived connection, so this test starts the server on a real port and connects to it with a
WebSocket client. For the client, we add two dev-dependencies:
[tokio-tungstenite](https://docs.rs/tokio-tungstenite), a WebSocket library for tokio, and
[futures-util](https://docs.rs/futures-util), whose `SinkExt` trait gives the connection its `send`
method.

```toml
[dev-dependencies]
futures-util = { workspace = true }
http-body-util = { workspace = true }
tempfile = { workspace = true }
tokio-tungstenite = { workspace = true }
tower = { workspace = true }
```

```rust
use futures_util::SinkExt;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message as WsMessage;

#[tokio::test]
async fn records_the_winner_sent_over_a_websocket() {
    // given
    let store = Arc::new(StubPlayerStore::default());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, player_server(store.clone())).into_future());

    let (mut ws, _) = tokio_tungstenite::connect_async(&url)
        .await
        .unwrap_or_else(|err| panic!("could not open a ws connection on {url}: {err}"));

    // when
    ws.send(WsMessage::text("Ruth")).await.unwrap();

    // then
    assert_player_win(&store, "Ruth");
}
```

- Binding to port `0` asks the operating system for any free port, and `local_addr()` tells us which
  one we got. Tests running at the same time never fight over a port.
- `axum::serve(…)` describes a server that runs until it's stopped. `into_future()` turns that into
  a future, and `tokio::spawn` runs it in the background while the test plays the browser.
- tungstenite has its own `Message` type, which we import as `WsMessage` so it doesn't get mixed up
  with axum's `Message`.

## Try to run the test

```text
thread 'server::tests::records_the_winner_sent_over_a_websocket' (28847195) panicked at src/server.rs:161:35:
could not open a ws connection on ws://127.0.0.1:60232/ws: HTTP error: 404 Not Found
```

The connection starts as an ordinary HTTP request, and our router doesn't know `/ws`.

## Make it compile, then watch it fail

axum handles the WebSocket handshake for us. A handler that takes a
[`WebSocketUpgrade`](https://docs.rs/axum/latest/axum/extract/ws/struct.WebSocketUpgrade.html)
accepts the upgrade, and `on_upgrade` says what to do with the connection afterwards:

```rust
.route("/ws", get(web_socket))
```

```rust
use axum::extract::ws::WebSocketUpgrade;
use axum::response::Response;

async fn web_socket(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(|_socket| async {})
}
```

The connection opens now, but nothing listens on it:

```text
thread 'server::tests::records_the_winner_sent_over_a_websocket' (28847512) panicked at src/server.rs:174:9:
assertion `left == right` failed: did not record the right winner
  left: []
 right: ["Ruth"]
```

## Write enough code to make it pass

Read one message, and if it's text, record a win:

```rust
use axum::extract::ws::{Message, WebSocketUpgrade};

async fn web_socket(ws: WebSocketUpgrade, State(store): State<Arc<dyn PlayerStore>>) -> Response {
    ws.on_upgrade(move |mut socket| async move {
        if let Some(Ok(Message::Text(winner))) = socket.recv().await {
            store.record_win(&winner);
        }
    })
}
```

`socket.recv()` waits for the next message. It returns `None` when the connection is closed, and
`Some(Err(…))` when something went wrong, so the pattern only matches a text message that arrived
safely. (We're ignoring every other case for now.)

Run the test, and… it still fails, with the same complaint as before. Every time.

```text
thread 'server::tests::records_the_winner_sent_over_a_websocket' (28847912) panicked at src/server.rs:181:9:
assertion `left == right` failed: did not record the right winner
  left: []
 right: ["Ruth"]
```

The server does record the win. But the test sends the message and checks the store immediately, and
the server hasn't received it yet. The message still has to travel through the network stack and get
picked up by the server's task.

We could sleep for a few milliseconds before checking. That would work most of the time, but it's a
guess: too short and the test fails on a busy machine, too long and every run is slow. What we really
mean is "give the server a moment to get there, and check as soon as it has". So let's write exactly
that:

```rust
/// Gives the server up to a second to make `condition` true, checking
/// every millisecond. The assertions after it report what went wrong.
async fn wait_for(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(1);
    while !condition() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}
```

```rust
// then
wait_for(|| !store.win_calls().is_empty()).await;
assert_player_win(&store, "Ruth");
```

`wait_for` only waits. When the condition holds, it returns straight away. When the deadline passes,
it returns too, and the normal assertion after it fails with a useful message. A test that passes
takes as long as the server needs, and no longer.

## Refactor

Our code took a few shortcuts, and the test is long. Let's move the noise into helpers:

```rust
/// The client end of a WebSocket connection.
type WsClient = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Starts `app` on a free port, and returns the URL of its WebSocket endpoint.
async fn start_server(app: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}/ws", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

async fn dial_ws(url: &str) -> WsClient {
    let (ws, _response) = tokio_tungstenite::connect_async(url)
        .await
        .unwrap_or_else(|err| panic!("could not open a ws connection on {url}: {err}"));
    ws
}

async fn send_ws_message(ws: &mut WsClient, message: &str) {
    ws.send(WsMessage::text(message))
        .await
        .unwrap_or_else(|err| {
            panic!("could not send {message:?} over the ws connection: {err}")
        });
}
```

A `type` alias gives a long type a short name. Now the test tells its story without the plumbing:

```rust
#[tokio::test]
async fn records_the_winner_sent_over_a_websocket() {
    // given
    let store = Arc::new(StubPlayerStore::default());
    let url = start_server(player_server(store.clone())).await;
    let mut ws = dial_ws(&url).await;

    // when
    send_ws_message(&mut ws, "Ruth").await;

    // then
    wait_for(|| !store.win_calls().is_empty()).await;
    assert_player_win(&store, "Ruth");
}
```

Run the server, open `http://localhost:5000/game`, type a name and press the button. The win shows up
on `/league`. The server reads one message per connection, so reload the page before recording
another win.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/websockets/v1).

## Starting a game from the browser

The page grows a second form. First you enter the number of players and start the game. Then the
current blind is shown, and you can enter the winner:

```html
<form id="start-form">
    <label for="players">How many players?</label>
    <input type="number" id="players" min="1" required>
    <button type="submit">Start the game</button>
</form>

<form id="winner-form" hidden>
    <p id="blind">Waiting for the first blind…</p>
    <label for="winner">Who won?</label>
    <input type="text" id="winner" required>
    <button type="submit">End the game</button>
</form>
```

```js
startForm.addEventListener('submit', event => {
    event.preventDefault();
    const players = document.getElementById('players').value;
    const socket = new WebSocket('ws://' + location.host + '/ws');

    // The first message starts the game, every message back is a blind alert.
    socket.onopen = () => socket.send(players);
    socket.onmessage = message => blind.textContent = message.data;
    socket.onclose = () => blind.textContent = 'The connection to the server was closed.';

    winnerForm.addEventListener('submit', event => {
        event.preventDefault();
        socket.send(document.getElementById('winner').value);
        winnerForm.hidden = true;
        gameOver.hidden = false;
    });

    startForm.hidden = true;
    winnerForm.hidden = false;
});
```

(The full page is in [`src/game.html`](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/websockets/v2/src/game.html).)

So the conversation over the socket is: the browser sends the number of players, the server sends a
message every time the blind goes up, and the browser finally sends the winner.

That's the same conversation the command line app has, over a different wire. And we already have
the right abstraction for it: the `Cli` doesn't know anything about poker, it just calls `start` and
`finish` on a `Game`, and `TexasHoldem` takes care of the rest. The server should do the same.

There's one snag: **where do the alerts go?** Our alerter sends every alert into one channel that's
chosen when the alerter is created, and the command line app prints everything from that channel.
The server, though, may run several games at once, one per WebSocket connection, and each game's
alerts must go to its own connection. We don't know that destination when we build the alerter. We
only know it when a game starts.

So the destination has to become part of the call: you tell the alerter where to send each alert.

### Passing the destination along

Let the compiler guide this change. First the trait gets a new parameter, the sending half of a
channel:

```rust
use tokio::sync::mpsc::UnboundedSender;

/// Schedules an alert telling the players the blind is now `amount`. The
/// alert's message is sent `to` the channel when it is due.
pub trait BlindAlerter: Send + Sync {
    fn schedule_alert_at(&self, after: Duration, amount: u32, to: UnboundedSender<String>);
}
```

```text
error[E0050]: method `schedule_alert_at` has 3 parameters but the declaration in trait `BlindAlerter::schedule_alert_at` has 4
  --> src/blind_alerter.rs:19:26
   |
10 |     fn schedule_alert_at(&self, after: Duration, amount: u32, to: UnboundedSender<String>);
   |                          ---------------------------------------------------------------- trait requires 4 parameters
...
19 |     fn schedule_alert_at(&self, after: Duration, amount: u32) {
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3

error[E0050]: method `schedule_alert_at` has 3 parameters but the declaration in trait `BlindAlerter::schedule_alert_at` has 4
  --> src/testing.rs:83:26
   |
83 |     fn schedule_alert_at(&self, after: Duration, amount: u32) {
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
  ::: src/blind_alerter.rs:10:26
   |
10 |     fn schedule_alert_at(&self, after: Duration, amount: u32, to: UnboundedSender<String>);
   |                          ---------------------------------------------------------------- trait requires 4 parameters

error[E0061]: this method takes 3 arguments but 2 arguments were supplied
  --> src/texas_holdem.rs:32:26
   |
32 |             self.alerter.schedule_alert_at(blind_time, blind);
   |                          ^^^^^^^^^^^^^^^^^------------------- argument #3 of type `UnboundedSender<std::string::String>` is missing
```

A to-do list, delivered by the compiler. Let's work through it.

**The blanket implementation** for closures gets the extra parameter.

**The real alerter** no longer creates a channel. It sends to whatever it's given, so it becomes a
plain function, which the blanket implementation turns into a `BlindAlerter`:

```rust
/// Sends "Blind is now {amount}" `to` the channel once `after` has passed.
///
/// The alert waits in a tokio task of its own, so this must be called inside
/// a tokio runtime.
pub fn alert_when_due(after: Duration, amount: u32, to: UnboundedSender<String>) {
    // The clock starts now, not whenever the task first gets to run.
    let due = Instant::now() + after;
    tokio::spawn(async move {
        tokio::time::sleep_until(due).await;
        // If nobody is listening any more, there's nobody left to alert.
        let _ = to.send(format!("Blind is now {amount}"));
    });
}
```

Its paused-clock test from the last chapter creates the channel itself now, and still passes:

```rust
let (alerts_to, mut alerts) = mpsc::unbounded_channel();
// ...
alert_when_due(Duration::from_secs(5), 100, alerts_to);
```

**The spy** ignores the destination. It only records what was scheduled. The leading underscore in
`_to` tells the compiler that's on purpose.

**`TexasHoldem`** shouldn't decide where alerts go either. That's for whoever starts the game, so
`Game::start` gets the destination too:

```rust
/// A game of poker, as seen by the people at the table: it starts with some
/// players, and it finishes with a winner.
pub trait Game: Send + Sync {
    /// Starts the game. Blind alerts are sent to `alerts_to` as they come up.
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>);
    fn finish(&self, winner: &str);
}
```

```rust
impl Game for TexasHoldem {
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>) {
        let blind_increment = Duration::from_mins(5 + u64::from(number_of_players));

        let mut blind_time = Duration::ZERO;
        for blind in BLINDS {
            self.alerter
                .schedule_alert_at(blind_time, blind, alerts_to.clone());
            blind_time += blind_increment;
        }
    }
    // ...
}
```

A channel can have many senders, and cloning one is cheap. Each alert gets its own clone, and the
channel stays open until the last one is gone.

In the `TexasHoldem` tests nobody cares about the alerts, so they pass a dummy:

```rust
/// Somewhere to send alerts that nobody reads.
fn dummy_alerts_destination() -> UnboundedSender<String> {
    mpsc::unbounded_channel().0
}
```

`.0` keeps the sender and drops the receiver straight away. Sending into such a channel fails, and
the alert task quietly ignores that.

**The `Cli`** needs to know where its game's alerts go, so it gets an `alerts_to` field and a fourth
constructor parameter, and passes a clone to `start`:

```rust
pub fn new(input: R, out: W, alerts_to: UnboundedSender<String>, game: Arc<dyn Game>) -> Self {
    // ...
}
```

```rust
self.game.start(number_of_players, self.alerts_to.clone());
```

That wiring deserves a test. The `GameSpy` learns to send a canned alert when it starts:

```rust
/// A `Game` for tests: it remembers how it was started and how it finished.
/// It can also send a canned blind alert when it starts.
#[derive(Default)]
pub struct GameSpy {
    blind_alert: Option<String>,
    started_with: Mutex<Option<u32>>,
    finished_with: Mutex<Option<String>>,
}

impl GameSpy {
    /// A spy that sends `alert` to the alerts destination when the game starts.
    pub fn with_blind_alert(alert: &str) -> Self {
        GameSpy {
            blind_alert: Some(alert.to_string()),
            ..Default::default()
        }
    }
    // ...
}

impl Game for GameSpy {
    fn start(&self, number_of_players: u32, alerts_to: UnboundedSender<String>) {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(number_of_players);

        if let Some(alert) = &self.blind_alert {
            let _ = alerts_to.send(alert.clone());
        }
    }
    // ...
}
```

…and a new test in `tests/cli.rs` checks that the alert reaches the `Cli`'s destination:

```rust
#[test]
fn sends_the_blind_alerts_of_the_game_to_the_alerts_destination() {
    // given
    let game = Arc::new(GameSpy::with_blind_alert("Blind is 100"));
    let (alerts_to, mut alerts) = mpsc::unbounded_channel();
    let mut cli = Cli::new(
        user_sends(&["3", "Chris wins"]),
        io::sink(),
        alerts_to,
        game.clone(),
    );

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(alerts.try_recv().as_deref(), Ok("Blind is 100"));
}
```

The other `Cli` tests pass `dummy_alerts_destination()`. Since the server tests will need the
`assert_game_started_with` and `assert_finish_called_with` helpers too, they move from `tests/cli.rs`
into the public `testing` module.

Finally, the command line `main` now owns the channel. It prints whatever arrives, and hands the
sending half to the `Cli`:

```rust
let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store));
let (alerts_to, mut alerts) = mpsc::unbounded_channel();

tokio::spawn(async move {
    while let Some(alert) = alerts.recv().await {
        println!("{alert}");
    }
});

// ...

tokio::task::spawn_blocking(move || {
    Cli::new(io::stdin().lock(), io::stdout(), alerts_to, game).play_poker()
})
.await?
```

Everything is green again, and nothing changed for the person at the terminal.

## Write the test first

Now the server can play a `Game`. Let's write the test the way we'd describe a game in the browser:
start with 3 players, declare Ruth the winner. It replaces the test from v1:

```rust
#[tokio::test]
async fn starts_a_game_with_3_players_and_declares_ruth_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let url = start_server(player_server(dummy_player_store(), game.clone())).await;
    let mut ws = dial_ws(&url).await;

    // when
    send_ws_message(&mut ws, "3").await;
    send_ws_message(&mut ws, "Ruth").await;

    // then
    wait_for(|| game.finished_with().is_some()).await;
    assert_game_started_with(&game, 3);
    assert_finish_called_with(&game, "Ruth");
}
```

It reads almost exactly like the matching `Cli` test, and that's no accident: same requirements,
different way in.

## Try to run the test

```text
error[E0061]: this function takes 1 argument but 2 arguments were supplied
   --> src/server.rs:176:32
    |
176 |         let url = start_server(player_server(dummy_player_store(), game.clone())).await;
    |                                ^^^^^^^^^^^^^                       ------------ unexpected argument #2 of type `std::sync::Arc<GameSpy>`
    |
note: function defined here
   --> src/server.rs:15:8
    |
 15 | pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    |        ^^^^^^^^^^^^^
```

## Make it compile, then watch it fail

The server needs the game, and the handlers need to reach it. Axum gives every handler the same
state, so the store and the game travel together in a small struct:

```rust
/// What the handlers share: where the scores live, and the game to play.
#[derive(Clone)]
struct ServerState {
    store: Arc<dyn PlayerStore>,
    game: Arc<dyn Game>,
}

/// Builds the routes of our player server.
pub fn player_server(store: Arc<dyn PlayerStore>, game: Arc<dyn Game>) -> Router {
    Router::new()
        .route("/game", get(play_game))
        .route("/league", get(league))
        .route("/players/{name}", get(show_score).post(process_win))
        .route("/ws", get(web_socket))
        .with_state(ServerState { store, game })
}
```

axum clones the state for every request, which is why it must be `Clone`. Cloning two `Arc`s is
cheap. The other handlers take `State(state): State<ServerState>` and use `state.store`. The other
tests pass a `dummy_game()`, a `GameSpy` nobody looks at, and the integration test does the same.

```text
thread 'server::tests::starts_a_game_with_3_players_and_declares_ruth_the_winner' (28857538) panicked at src/server.rs:192:9:
assertion `left == right` failed: game was not started with the right number of players
  left: None
 right: Some(3)
```

This run took a full second, because `wait_for` waited for a game that never finished. Our
`#[track_caller]` helpers from the `testing` module point at the line in the test.

## Write enough code to make it pass

The WebSocket handler hands the connection to a function that plays one game:

```rust
async fn web_socket(ws: WebSocketUpgrade, State(state): State<ServerState>) -> Response {
    ws.on_upgrade(move |socket| run_game(socket, state.game))
}

/// Plays one game over a WebSocket: the first message says how many players
/// there are, the second one who won.
async fn run_game(mut socket: WebSocket, game: Arc<dyn Game>) {
    let Some(number_of_players) = next_text(&mut socket).await else {
        return;
    };
    let Ok(number_of_players) = number_of_players.trim().parse() else {
        return;
    };

    // Nobody reads these alerts yet.
    let (alerts_to, _alerts) = mpsc::unbounded_channel();
    game.start(number_of_players, alerts_to);

    if let Some(winner) = next_text(&mut socket).await {
        game.finish(&winner);
    }
}

/// The next text message from the browser, or `None` once the connection is
/// closed.
async fn next_text(socket: &mut WebSocket) -> Option<String> {
    while let Some(Ok(message)) = socket.recv().await {
        if let Message::Text(text) = message {
            return Some(text.to_string());
        }
    }
    None
}
```

`next_text` skips messages that aren't text, and turns a closed or broken connection into `None`.
The `let … else` lines end the game quietly if the browser goes away or sends nonsense.

The test passes. The alerts are still thrown away, but before we deal with them, let's wire up the
real thing. The web server's `main` builds a `TexasHoldem` just like the command line app does, and
shares the store with it:

```rust
#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store, game)).await
}
```

Apart from the missing alerts, you can now play a whole game in the browser.

## Write the test first

How do we test that alerts reach the browser? We could spy on what the server passes to `start`, but
that would test how the server is built, not what it does. What it *does* is send messages down the
WebSocket, and our test holds the other end of that WebSocket. So let's look there.

The `GameSpy` can already send a canned alert when it starts. We use that, and read from the socket:

```rust
#[tokio::test]
async fn starts_a_game_with_3_players_sends_blind_alerts_and_declares_ruth_the_winner() {
    // given
    let game = Arc::new(GameSpy::with_blind_alert("Blind is 100"));
    let url = start_server(player_server(dummy_player_store(), game.clone())).await;
    let mut ws = dial_ws(&url).await;

    // when
    send_ws_message(&mut ws, "3").await;
    send_ws_message(&mut ws, "Ruth").await;

    // then
    wait_for(|| game.finished_with().is_some()).await;
    assert_game_started_with(&game, 3);
    assert_finish_called_with(&game, "Ruth");

    assert_eq!(receive_ws_message(&mut ws).await, "Blind is 100");
}
```

Receiving needs `StreamExt` from futures-util, which gives the connection a `next` method:

```rust
/// The next text message the server sent.
async fn receive_ws_message(ws: &mut WsClient) -> String {
    match ws.next().await {
        Some(Ok(WsMessage::Text(text))) => text.to_string(),
        other => panic!("expected a text message over the ws connection, got {other:?}"),
    }
}
```

## Try to run the test

```text
thread 'server::tests::starts_a_game_with_3_players_sends_blind_alerts_and_declares_ruth_the_winner' (28859675) panicked at src/server.rs:272:22:
expected a text message over the ws connection, got Some(Err(Protocol(ResetWithoutClosingHandshake)))
```

No alert. Instead, the connection was dropped: after the winner, `run_game` returns, the socket is
dropped, and the connection closes without a proper goodbye.

(The panic points into the helper, not the test. `#[track_caller]` doesn't work on `async fn`s, so
we rely on the message and the test name instead.)

We were lucky here. Imagine the server kept the connection open after the game. Then `ws.next()`
would wait for a message that never comes, and the test would **hang forever**, never passing or
failing. A test suite that hangs is worse than one that fails, so let's make sure that can't happen.
[`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) wraps a future and
gives up after a while:

```rust
/// The next text message the server sent. Gives up after a second, so a
/// message that never comes fails the test instead of hanging it.
async fn receive_ws_message(ws: &mut WsClient) -> String {
    let message = tokio::time::timeout(Duration::from_secs(1), ws.next())
        .await
        .expect("timed out waiting for a message over the ws connection");
    match message {
        Some(Ok(WsMessage::Text(text))) => text.to_string(),
        other => panic!("expected a text message over the ws connection, got {other:?}"),
    }
}
```

## Write enough code to make it pass

The server must forward every alert to the socket **while** it waits for the winner. Two things to
wait for at once: that's a job for `tokio::select!`:

```rust
let (alerts_to, mut alerts) = mpsc::unbounded_channel();
game.start(number_of_players, alerts_to);

loop {
    tokio::select! {
        // Deliver alerts that are already waiting before anything else.
        biased;

        Some(alert) = alerts.recv() => {
            if socket.send(Message::text(alert)).await.is_err() {
                return;
            }
        }
        winner = next_text(&mut socket) => {
            if let Some(winner) = winner {
                game.finish(&winner);
            }
            return;
        }
    }
}
```

- Each time round the loop, `select!` waits for whichever comes first: an alert from the game, or a
  message from the browser.
- An alert goes straight down the socket. If sending fails, the browser is gone, and so is our game.
- A message from the browser is the winner, and it ends the game. `None` means the browser closed the
  connection, and the game simply ends without a winner.
- `Some(alert) = alerts.recv()` is a pattern. When every sender is gone, `recv()` returns `None`, the
  pattern doesn't match, and `select!` stops watching that branch and keeps waiting on the other.
- Normally `select!` picks at random among branches that are ready at the same moment, to be fair.
  `biased;` makes it check them in order instead. If an alert and the winner arrive together, the
  alert goes out first.

> `select!` cancels the branches that didn't win: their futures are dropped. That's safe here.
> Dropping `alerts.recv()` loses nothing, and dropping `next_text` before it has received a message
> loses nothing either.

The test passes, and the server sends alerts.

## Refactor

The server change was small. On the test side, `wait_for` and the timeout in `receive_ws_message`
already make sure our tests neither guess at sleeps nor hang. That's the whole toolkit for testing
asynchronous code from the outside: wait for a condition with a deadline, and put a time limit on
anything that could wait forever.

Let's play a real game. Start the web server and ask for the page:

```sh
curl -i http://localhost:5000/game
```

```text
HTTP/1.1 200 OK
content-type: text/html; charset=utf-8
content-length: 1837
date: Thu, 10 Dec 2026 09:14:20 GMT

<!DOCTYPE html>
<html lang="en">
<head>
```

In a browser at `http://localhost:5000/game`, start a game with 3 players, and the first blind
appears straight away. Here's the same conversation driven by a small WebSocket client instead of a
browser (`>` is what the client sent, `<` what the server sent back), followed by the league:

```text
> 3
< Blind is now 100
> Ruth
[{"name":"Ruth","wins":1}]
```

To watch the blinds go up without waiting eight minutes for each one, temporarily change
`Duration::from_mins` to `Duration::from_secs` in `TexasHoldem::start` and rebuild.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/websockets/v2).

## Wrapping up

Our application is complete. A game can be run from the terminal or from the browser. Either way, the
players hear about the blinds as they go up, and the winner ends up in the league, which survives
restarts and is sorted by wins.

We took a lot of small steps to get here, and every one of them ended in working software. When the
design had to change, like the alert destination in this chapter, the compiler listed what to fix
and the tests told us when we were done.

One wish is left. A JSON file is fine for a group of friends, but most real services keep their data
in a database. In the [last chapter](sql.md) we move the league into PostgreSQL.

### WebSockets

- A WebSocket starts as an HTTP request and then stays open, so the server can send messages whenever
  it wants. Browsers support them out of the box.
- In axum, a handler takes a `WebSocketUpgrade` and passes the connection to `on_upgrade`. From then
  on, `recv()` and `send()` read and write messages.
- `include_str!` builds files like HTML pages into the binary.
- `tokio::select!` lets one task wait for several things at once: here, alerts from the game and
  messages from the browser. Channels connect the game's alert tasks to the connection that should
  hear about them.

### Testing asynchronous code

- To test a WebSocket endpoint, start the real server on port `0` and connect a real client, such as
  tokio-tungstenite.
- Don't sleep and hope. Wait for the condition you expect, with a deadline (`wait_for`), and then
  assert, so failures still come with good messages.
- Put a time limit on anything that could wait forever (`tokio::time::timeout`). A failing test is
  annoying, but a hanging one is worse.
- Prefer checking what the code really does (messages arriving on the socket) over spying on how it
  does it. Spies are still great for the parts you can't observe from the outside, like which game the
  server started.
