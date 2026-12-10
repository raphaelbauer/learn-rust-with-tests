# Time

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time)**

The command line app records wins. Now the product owner wants it to help **run** a game: a group of
friends playing Texas Hold'em around a table, with a laptop keeping track of time.

## Just enough poker

You don't need to know how to play. You only need one rule: as the game goes on, the **blind** goes
up. The blind is the minimum bet, and raising it every so often keeps the game from dragging on
forever. Our app has to tell the table when that happens and what the new amount is.

- The app starts by asking how many people are playing.
- Each blind lasts 5 minutes, plus 1 minute for every player. With 6 players, the blind goes up every
  11 minutes.
- The blinds are 100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000 and 8000 chips.
- When it's time, the app prints the new blind.
- Typing `Ruth wins` still ends the game and records the win.

## The code so far

We continue from [command-line v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/command-line/v3). The `Cli` reads one line and records a
win:

```rust
pub struct Cli<R> {
    store: Arc<dyn PlayerStore>,
    input: R,
}

impl<R: BufRead> Cli<R> {
    pub fn new(store: Arc<dyn PlayerStore>, input: R) -> Self {
        Cli { store, input }
    }

    pub fn play_poker(&mut self) -> io::Result<()> {
        let mut line = String::new();
        self.input.read_line(&mut line)?;
        self.store.record_win(extract_winner(&line));
        Ok(())
    }
}
```

## Doing something later

Two pieces of Rust help us with time:

- [`std::time::Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html) is a span of
  time. You create one with constructors like `Duration::from_secs(5)` or `Duration::from_mins(10)`,
  and you can add them up and multiply them by numbers.
- To run code after a delay without stopping everything else, we'll use tokio, which you met in the
  async chapters. [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html) starts a
  task that runs in the background, and inside it,
  [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html) waits without
  blocking a thread. So "print this in ten minutes" looks like this:

```rust
tokio::spawn(async move {
    tokio::time::sleep(Duration::from_mins(10)).await;
    println!("Blind is now 200");
});
```

How would we test that? We can't wait ten minutes in a test, and we can't look inside a spawned task
to see what it's going to do. As so often, the answer is to put the hard part behind a trait. The
`Cli` will ask a `BlindAlerter` to schedule each alert. In the tests, a spy records what it was asked
to schedule. In the real program, an implementation does the waiting and printing.

To keep the first step small, we'll pretend there are always 5 players, so the blind goes up every 10
minutes.

## Write the test first

The `Cli` tests live in `tests/cli.rs`, so the spy goes into our public `testing` module, next to
`StubPlayerStore`. Here's the test:

```rust
#[test]
fn schedules_printing_of_blind_values() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let blind_alerter = Arc::new(SpyBlindAlerter::default());
    let mut cli = Cli::new(store, input, blind_alerter.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(
        blind_alerter.alerts().len(),
        1,
        "expected a blind alert to be scheduled"
    );
}
```

We start with the simplest question: does playing schedule an alert at all?

## Try to run the test

```text
error[E0432]: unresolved import `time_v1::testing::SpyBlindAlerter`
 --> tests/cli.rs:7:24
  |
7 | use time_v1::testing::{SpyBlindAlerter, StubPlayerStore, assert_player_win};
  |                        ^^^^^^^^^^^^^^^ no `SpyBlindAlerter` in `testing`

error[E0061]: this function takes 2 arguments but 3 arguments were supplied
  --> tests/cli.rs:43:19
   |
43 |     let mut cli = Cli::new(store, input, blind_alerter.clone());
   |                   ^^^^^^^^               --------------------- unexpected argument #3
```

## Make it compile, then watch it fail

First the trait, in a new module `src/blind_alerter.rs`:

```rust
//! Telling the players when the blind goes up.

use std::time::Duration;

/// Schedules an alert telling the players the blind is now `amount`.
pub trait BlindAlerter: Send + Sync {
    fn schedule_alert_at(&self, after: Duration, amount: u32);
}
```

It's `Send + Sync` for the same reason as `PlayerStore`: we'll share alerters between threads behind
an `Arc`.

Then the spy, in `src/testing.rs`. It stores each call as a `(Duration, u32)` pair:

```rust
/// A `BlindAlerter` for tests: it remembers the alerts it is asked to
/// schedule instead of scheduling them.
#[derive(Default)]
pub struct SpyBlindAlerter {
    alerts: Mutex<Vec<(Duration, u32)>>,
}

impl SpyBlindAlerter {
    /// The alerts scheduled so far, as (after, amount) pairs.
    pub fn alerts(&self) -> Vec<(Duration, u32)> {
        self.alerts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl BlindAlerter for SpyBlindAlerter {
    fn schedule_alert_at(&self, after: Duration, amount: u32) {
        self.alerts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((after, amount));
    }
}
```

The `Cli` gets a third dependency:

```rust
pub struct Cli<R> {
    store: Arc<dyn PlayerStore>,
    input: R,
    alerter: Arc<dyn BlindAlerter>,
}

impl<R: BufRead> Cli<R> {
    pub fn new(store: Arc<dyn PlayerStore>, input: R, alerter: Arc<dyn BlindAlerter>) -> Self {
        Cli {
            store,
            input,
            alerter,
        }
    }
    // ...
}
```

The two older tests don't care about alerts, but they still have to pass an alerter. A helper with an
honest name makes that clear to the reader:

```rust
/// An alerter for tests that don't care about blind alerts.
fn dummy_blind_alerter() -> Arc<SpyBlindAlerter> {
    Arc::new(SpyBlindAlerter::default())
}
```

Something that only fills a parameter list and is never really used is often called a **dummy**.

Now the tests compile, but `cargo test` stops with another error:

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> src/bin/cli.rs:14:5
   |
14 |     Cli::new(store, io::stdin().lock()).play_poker()
   |     ^^^^^^^^--------------------------- argument #3 of type `Arc<(dyn BlindAlerter + 'static)>` is missing
```

To run the tests in `tests/`, Cargo also builds the package's programs (so that tests can run them if
they want to). So our `main` has to keep up with every change, and we can't put off integrating our
work even if we wanted to. Fine: let's write the real alerter now.

### The real alerter

```rust
/// A `BlindAlerter` that writes "Blind is now {amount}" to `out` when an
/// alert is due.
///
/// Each alert waits in a tokio task of its own, so this must be used inside a
/// tokio runtime.
pub fn print_alerts_to<W>(out: W) -> impl BlindAlerter
where
    W: Write + Send + 'static,
{
    let out = Arc::new(Mutex::new(out));

    move |after: Duration, amount: u32| {
        let out = Arc::clone(&out);
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            let mut out = out.lock().unwrap_or_else(PoisonError::into_inner);
            // Nobody waits for this task, so there's nobody to report a failed write to.
            let _ = writeln!(out, "Blind is now {amount}");
        });
    }
}
```

There's a lot going on in a few lines, so let's go through it.

- `print_alerts_to` takes the place to print to, any `W` that implements `Write`, so the same code
  could print to the terminal, a file or a buffer.
- Each alert gets its own task, and several tasks might want to print at once. So the writer is
  shared with `Arc` and guarded by a `Mutex`. `'static` and `Send` are what `tokio::spawn` needs:
  a task can outlive the function that spawned it and run on any thread, so it may only hold data
  that lives long enough and can be sent between threads.
- The function returns a **closure** that captures `out`, typed as `impl BlindAlerter`. But a closure
  isn't a `BlindAlerter`… unless we say so.

That last point is a neat trick. In `src/blind_alerter.rs`, we implement the trait for **every**
function and closure with the right signature:

```rust
/// Any function or closure that takes a duration and an amount can be used
/// as a `BlindAlerter`.
impl<F> BlindAlerter for F
where
    F: Fn(Duration, u32) + Send + Sync,
{
    fn schedule_alert_at(&self, after: Duration, amount: u32) {
        self(after, amount)
    }
}
```

This is called a **blanket implementation**: one `impl` that covers a whole family of types. Now
anyone can plug in a simple closure as an alerter without writing a struct, and so can we.

> **Coming from Go:** the Go version declares a function type (`BlindAlerterFunc`) and gives it a
> method to satisfy the interface. Rust closures each have their own anonymous type, so instead we
> implement the trait for all types that implement `Fn(Duration, u32)`.

Re-export it next to the trait (`pub use blind_alerter::{BlindAlerter, print_alerts_to};`) and use it
in `src/bin/cli.rs`:

```rust
use std::io;
use std::sync::Arc;

use time_v1::{Cli, FileSystemPlayerStore, print_alerts_to};

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let alerter = Arc::new(print_alerts_to(io::stdout()));

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    // Reading from the terminal blocks, so it runs on a thread made for blocking work.
    tokio::task::spawn_blocking(move || Cli::new(store, io::stdin().lock(), alerter).play_poker())
        .await?
}
```

- `#[tokio::main]` starts the tokio runtime, which our alerts need.
- Waiting for someone to type is **blocking**: the thread can do nothing else in the meantime. Async
  code shouldn't block the runtime's threads, so
  [`spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html) runs the `Cli` on
  a thread meant for exactly that, while the alerts tick away in their tasks.
- `.await?` waits for the `Cli` to finish. The `?` handles the case where the blocking task itself
  failed (tokio's `JoinError` converts into an `io::Error`), and what's left is the `io::Result`
  that `play_poker` returned, which becomes the result of `main`.

Now everything compiles and our test fails for the right reason:

```text
thread 'schedules_printing_of_blind_values' (28687170) panicked at tests/cli.rs:49:5:
assertion `left == right` failed: expected a blind alert to be scheduled
  left: 0
 right: 1
```

## Write enough code to make it pass

Any alert will do:

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    self.alerter.schedule_alert_at(Duration::from_secs(5), 100);

    let mut line = String::new();
    self.input.read_line(&mut line)?;
    self.store.record_win(extract_winner(&line));
    Ok(())
}
```

Green. And since `main` already uses the real alerter, we can try it. Run the app and wait five
seconds before typing a winner:

```text
Let's play poker
Type {Name} wins to record a win
Blind is now 100
```

## Write the test first

Now let's say exactly what we expect for 5 players: all eleven blinds, ten minutes apart.

```rust
#[test]
fn schedules_printing_of_blind_values() {
    // given
    let input = Cursor::new("Chris wins\n");
    let store = Arc::new(StubPlayerStore::default());
    let blind_alerter = Arc::new(SpyBlindAlerter::default());
    let mut cli = Cli::new(store, input, blind_alerter.clone());

    // when
    cli.play_poker().unwrap();

    // then
    let want = vec![
        (Duration::ZERO, 100),
        (Duration::from_mins(10), 200),
        (Duration::from_mins(20), 300),
        (Duration::from_mins(30), 400),
        (Duration::from_mins(40), 500),
        (Duration::from_mins(50), 600),
        (Duration::from_mins(60), 800),
        (Duration::from_mins(70), 1000),
        (Duration::from_mins(80), 2000),
        (Duration::from_mins(90), 4000),
        (Duration::from_mins(100), 8000),
    ];
    assert_eq!(blind_alerter.alerts(), want);
}
```

The expected schedule reads like a table in the requirements. Comparing whole lists also means a
failure shows us everything at once.

## Try to run the test

```text
thread 'schedules_printing_of_blind_values' (28689184) panicked at tests/cli.rs:63:5:
assertion `left == right` failed
  left: [(5s, 100)]
 right: [(0ns, 100), (600s, 200), (1200s, 300), (1800s, 400), (2400s, 500), (3000s, 600), (3600s, 800), (4200s, 1000), (4800s, 2000), (5400s, 4000), (6000s, 8000)]
```

## Write enough code to make it pass

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    let blinds = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];
    let mut blind_time = Duration::ZERO;
    for blind in blinds {
        self.alerter.schedule_alert_at(blind_time, blind);
        blind_time += Duration::from_mins(10);
    }

    // reading the winner as before
}
```

## Refactor

`play_poker` now does two different things. Moving the scheduling into its own method makes it read
better:

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    self.schedule_blind_alerts();

    let mut line = String::new();
    self.input.read_line(&mut line)?;
    self.store.record_win(extract_winner(&line));
    Ok(())
}

/// Schedules an alert for every blind, ten minutes apart.
fn schedule_blind_alerts(&self) {
    let blinds = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];
    let mut blind_time = Duration::ZERO;
    for blind in blinds {
        self.alerter.schedule_alert_at(blind_time, blind);
        blind_time += Duration::from_mins(10);
    }
}
```

In the tests, `(Duration, u32)` doesn't say what the number is. A small named type does, so the spy
records `ScheduledAlert`s:

```rust
/// An alert that a `SpyBlindAlerter` was asked to schedule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduledAlert {
    pub at: Duration,
    pub amount: u32,
}
```

And a helper keeps the table short:

```rust
/// An alert for `amount` chips, `minutes` after the game started.
fn alert(minutes: u64, amount: u32) -> ScheduledAlert {
    ScheduledAlert {
        at: Duration::from_mins(minutes),
        amount,
    }
}
```

```rust
let want = vec![
    alert(0, 100),
    alert(10, 200),
    alert(20, 300),
    // ...
    alert(100, 8000),
];
assert_eq!(blind_alerter.alerts(), want);
```

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time/v1).

## Write the test first

Not every game has 5 players, so the app should ask. To check that it does, we need to see what the
`Cli` writes, which means it needs somewhere to write to. In `main` that's the terminal, and in tests
it's anything we can read back afterwards.

A `Vec<u8>` implements `Write`, and so does a **mutable reference** to any writer. So the test can lend
the `Cli` a `&mut Vec<u8>`, and look at the bytes once the `Cli` is done with it:

```rust
#[test]
fn prompts_the_user_to_enter_the_number_of_players() {
    // given
    let mut out = Vec::new();
    let mut cli = Cli::new(
        dummy_player_store(),
        dummy_input(),
        &mut out,
        dummy_blind_alerter(),
    );

    // when
    cli.play_poker().unwrap();

    // then
    let got = String::from_utf8(out).unwrap();
    assert_eq!(got, "Please enter the number of players: ");
}
```

That's four dependencies for one `Cli`, and the test needs a dummy for most of them. That smells like
the `Cli` is doing too much. Let's keep an eye on it.

## Try to run the test

```text
error[E0061]: this function takes 3 arguments but 4 arguments were supplied
  --> tests/cli.rs:70:19
   |
70 |     let mut cli = Cli::new(
   |                   ^^^^^^^^
...
73 |         &mut out,
   |         -------- unexpected argument #3 of type `&mut Vec<_>`
```

## Make it compile, then watch it fail

The `Cli` gets a second type parameter for its output:

```rust
pub struct Cli<R, W> {
    store: Arc<dyn PlayerStore>,
    input: R,
    out: W,
    alerter: Arc<dyn BlindAlerter>,
}

impl<R: BufRead, W: Write> Cli<R, W> {
    pub fn new(
        store: Arc<dyn PlayerStore>,
        input: R,
        out: W,
        alerter: Arc<dyn BlindAlerter>,
    ) -> Self {
        Cli {
            store,
            input,
            out,
            alerter,
        }
    }
    // ...
}
```

The other tests don't care about output, so they pass
[`io::sink()`](https://doc.rust-lang.org/std/io/fn.sink.html), a writer that throws everything away.
`main` passes `io::stdout()`.

```text
thread 'prompts_the_user_to_enter_the_number_of_players' (28693842) panicked at tests/cli.rs:82:5:
assertion `left == right` failed
  left: ""
 right: "Please enter the number of players: "
```

## Write enough code to make it pass

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    self.out.write_all(b"Please enter the number of players: ")?;
    self.out.flush()?;

    self.schedule_blind_alerts();
    // ...
}
```

Why `flush`? Standard output collects text until it sees a newline, and our prompt doesn't end with
one, because the user types the answer on the same line. Without `flush`, the question might only
appear after they've answered it.

## Refactor

The prompt is written down twice, once in the test and once in the code. A public constant fixes that:

```rust
/// The question that starts every game.
pub const PLAYER_PROMPT: &str = "Please enter the number of players: ";
```

The code writes `PLAYER_PROMPT.as_bytes()`, and the test compares against `PLAYER_PROMPT`.

## Write the test first

Now the number has to change the schedule. With 7 players, each blind lasts 12 minutes. We change the
prompt test to type `7` and give it a real spy:

```rust
#[test]
fn prompts_the_user_to_enter_the_number_of_players() {
    // given
    let input = Cursor::new("7\n");
    let mut out = Vec::new();
    let blind_alerter = Arc::new(SpyBlindAlerter::default());
    let mut cli = Cli::new(dummy_player_store(), input, &mut out, blind_alerter.clone());

    // when
    cli.play_poker().unwrap();

    // then
    let got = String::from_utf8(out).unwrap();
    assert_eq!(got, PLAYER_PROMPT);

    let want = vec![
        alert(0, 100),
        alert(12, 200),
        alert(24, 300),
        // ... every 12 minutes ...
        alert(120, 8000),
    ];
    assert_eq!(blind_alerter.alerts(), want);
}
```

## Try to run the test

It compiles, and the schedule is still the one for 5 players:

```text
thread 'prompts_the_user_to_enter_the_number_of_players' (28695294) panicked at tests/cli.rs:94:5:
assertion `left == right` failed
  left: [ScheduledAlert { at: 0ns, amount: 100 }, ScheduledAlert { at: 600s, amount: 200 }, ScheduledAlert { at: 1200s, amount: 300 }, ScheduledAlert { at: 1800s, amount: 400 }, ScheduledAlert { at: 2400s, amount: 500 }, ScheduledAlert { at: 3000s, amount: 600 }, ScheduledAlert { at: 3600s, amount: 800 }, ScheduledAlert { at: 4200s, amount: 1000 }, ScheduledAlert { at: 4800s, amount: 2000 }, ScheduledAlert { at: 5400s, amount: 4000 }, ScheduledAlert { at: 6000s, amount: 8000 }]
 right: [ScheduledAlert { at: 0ns, amount: 100 }, ScheduledAlert { at: 720s, amount: 200 }, ScheduledAlert { at: 1440s, amount: 300 }, ScheduledAlert { at: 2160s, amount: 400 }, ScheduledAlert { at: 2880s, amount: 500 }, ScheduledAlert { at: 3600s, amount: 600 }, ScheduledAlert { at: 4320s, amount: 800 }, ScheduledAlert { at: 5040s, amount: 1000 }, ScheduledAlert { at: 5760s, amount: 2000 }, ScheduledAlert { at: 6480s, amount: 4000 }, ScheduledAlert { at: 7200s, amount: 8000 }]
```

## Write enough code to make it pass

Remember, while the bar is red, any shortcut is allowed. We'll tidy up once it's green.

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    self.out.write_all(PLAYER_PROMPT.as_bytes())?;
    self.out.flush()?;

    // We ignore input that isn't a number for now.
    let number_of_players = self.read_line()?.trim().parse().unwrap_or(0);
    self.schedule_blind_alerts(number_of_players);

    let winner_input = self.read_line()?;
    self.store.record_win(extract_winner(&winner_input));
    Ok(())
}

fn read_line(&mut self) -> io::Result<String> {
    let mut line = String::new();
    self.input.read_line(&mut line)?;
    Ok(line)
}

/// Schedules an alert for every blind. The more players there are, the
/// longer each blind lasts: five minutes, plus one per player.
fn schedule_blind_alerts(&self, number_of_players: u32) {
    let blind_increment = Duration::from_mins(5 + u64::from(number_of_players));

    let blinds = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];
    let mut blind_time = Duration::ZERO;
    for blind in blinds {
        self.alerter.schedule_alert_at(blind_time, blind);
        blind_time += blind_increment;
    }
}
```

- [`str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse) turns text into a
  number. Which kind of number? Rust works it out: the result goes to `schedule_blind_alerts`, which
  wants a `u32`.
- `parse` returns a `Result`, and `unwrap_or(0)` quietly turns bad input into 0 players. We'll deal
  with bad input properly soon.
- `u64::from(number_of_players)` widens the `u32` to the `u64` that `from_mins` takes. `from` only
  exists for conversions that can't lose information.

Our new test passes, but three others fail now:

```text
thread 'records_chris_win_from_user_input' (28696551) panicked at tests/cli.rs:21:5:
assertion `left == right` failed: did not record the right winner
  left: [""]
 right: ["Chris"]
```

Their input starts with `Chris wins`, which the `Cli` now reads as the number of players. The second
`read_line` finds nothing left and returns an empty line. Fixing them means adding a number to each
input, like `"5\nChris wins\n"`. Every test of the `Cli` now has to know how a game begins, and that's
another hint that something is off.

## Refactor

Let's listen to what the tests are telling us.

- To check one thing, a test has to set up four dependencies.
- The prompt test checks the output **and** the blind schedule. The win tests check the store, but
  have to type a number of players first.
- The `Cli` reads and writes text, and it also knows how a poker game works: how long blinds last and
  what happens at the end.

That's two jobs. A cleaner split: the `Cli` deals with the user, and something else deals with the
game. The test we'd really like to write for the `Cli` is "given this input, does it start a game
with the right number of players?"

We'll refactor in small steps and run the tests after each one. First, the production code, while the
`Cli` tests stay as they are. The game logic moves into its own type in `src/texas_holdem.rs`:

```rust
//! A game of Texas Hold'em, where the blinds go up as time passes.

use std::sync::Arc;
use std::time::Duration;

use crate::{BlindAlerter, PlayerStore};

/// The blind amounts, in the order the game goes through them.
const BLINDS: [u32; 11] = [100, 200, 300, 400, 500, 600, 800, 1000, 2000, 4000, 8000];

/// Runs a game of Texas Hold'em: alerts the players when the blind goes up,
/// and records the winner.
pub struct TexasHoldem {
    alerter: Arc<dyn BlindAlerter>,
    store: Arc<dyn PlayerStore>,
}

impl TexasHoldem {
    pub fn new(alerter: Arc<dyn BlindAlerter>, store: Arc<dyn PlayerStore>) -> Self {
        TexasHoldem { alerter, store }
    }

    /// Schedules an alert for every blind. The more players there are, the
    /// longer each blind lasts: five minutes, plus one per player.
    pub fn start(&self, number_of_players: u32) {
        let blind_increment = Duration::from_mins(5 + u64::from(number_of_players));

        let mut blind_time = Duration::ZERO;
        for blind in BLINDS {
            self.alerter.schedule_alert_at(blind_time, blind);
            blind_time += blind_increment;
        }
    }

    pub fn finish(&self, winner: &str) {
        self.store.record_win(winner);
    }
}
```

The `Cli` keeps its constructor for now and builds the game itself:
`game: TexasHoldem::new(alerter, store)`. `play_poker` calls `self.game.start(…)` and
`self.game.finish(…)`. The tests stay green, because from the outside nothing changed.

Next, the `Cli` should receive its game instead of building it. That changes its constructor to
`Cli::new(input, out, game)`, and the tests and `main` need updating. In `main`, the pieces are
assembled where they belong, at the edge of the program:

```rust
let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
let alerter = Arc::new(print_alerts_to(io::stdout()));
let game = Arc::new(TexasHoldem::new(alerter, store));
```

Three dependencies instead of four, and the list itself says what the `Cli` is for: input, output, and
a game to drive.

Now that `TexasHoldem` is a type of its own, the tests about the blind schedule and the winner belong
with it, as unit tests in `src/texas_holdem.rs`. They're the old tests with less setup:

```rust
#[test]
fn schedules_alerts_on_game_start_for_5_players() {
    // given
    let blind_alerter = Arc::new(SpyBlindAlerter::default());
    let game = TexasHoldem::new(blind_alerter.clone(), dummy_player_store());

    // when
    game.start(5);

    // then
    let want = vec![
        alert(0, 100),
        alert(10, 200),
        // ...
        alert(100, 8000),
    ];
    assert_eq!(blind_alerter.alerts(), want);
}

// schedules_alerts_on_game_start_for_7_players is the same with 7 players and 12 minutes

#[test]
fn records_the_winner_when_the_game_finishes() {
    // given
    let store = Arc::new(StubPlayerStore::default());
    let game = TexasHoldem::new(dummy_blind_alerter(), store.clone());

    // when
    game.finish("Ruth");

    // then
    assert_player_win(&store, "Ruth");
}
```

What's left for the `Cli` tests is checking that the `Cli` **calls** the game correctly. For that we
want a spy, so the `Cli` must depend on a trait rather than on `TexasHoldem`. What should the trait be
called? From the `Cli`'s point of view, it's just a game that starts and finishes. Which game is
someone else's business:

```rust
//! What the command line app needs from a game of poker.

/// A game of poker, as seen by the people at the table: it starts with some
/// players, and it finishes with a winner.
pub trait Game: Send + Sync {
    fn start(&self, number_of_players: u32);
    fn finish(&self, winner: &str);
}
```

`TexasHoldem`'s two methods move into an `impl Game for TexasHoldem` block, and the `Cli` holds an
`Arc<dyn Game>`:

```rust
/// Helps players through a game of poker from the terminal: it reads what
/// they type and tells the game what happened.
pub struct Cli<R, W> {
    input: R,
    out: W,
    game: Arc<dyn Game>,
}

impl<R: BufRead, W: Write> Cli<R, W> {
    pub fn new(input: R, out: W, game: Arc<dyn Game>) -> Self {
        Cli { input, out, game }
    }

    pub fn play_poker(&mut self) -> io::Result<()> {
        self.out.write_all(PLAYER_PROMPT.as_bytes())?;
        self.out.flush()?;

        // We ignore input that isn't a number for now.
        let number_of_players = self.read_line()?.trim().parse().unwrap_or(0);
        self.game.start(number_of_players);

        let winner_input = self.read_line()?;
        self.game.finish(extract_winner(&winner_input));
        Ok(())
    }
    // ...
}
```

The spy goes into `src/testing.rs`. `None` means "not called yet":

```rust
/// A `Game` for tests: it remembers how it was started and how it finished.
#[derive(Default)]
pub struct GameSpy {
    started_with: Mutex<Option<u32>>,
    finished_with: Mutex<Option<String>>,
}

impl GameSpy {
    /// The number of players the game was started with, if it was started.
    pub fn started_with(&self) -> Option<u32> {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The winner the game was finished with, if it was finished.
    pub fn finished_with(&self) -> Option<String> {
        self.finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Game for GameSpy {
    fn start(&self, number_of_players: u32) {
        *self
            .started_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(number_of_players);
    }

    fn finish(&self, winner: &str) {
        *self
            .finished_with
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(winner.to_string());
    }
}
```

`*guard = value` writes through the `MutexGuard` into the value it protects.

The `Cli` tests now say exactly what the `Cli` is responsible for:

```rust
#[test]
fn prompts_the_user_to_enter_the_number_of_players_and_starts_the_game() {
    // given
    let input = Cursor::new("7\n");
    let mut out = Vec::new();
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(String::from_utf8(out).unwrap(), PLAYER_PROMPT);
    assert_eq!(game.started_with(), Some(7));
}

#[test]
fn finishes_the_game_with_chris_as_the_winner() {
    // given
    let input = Cursor::new("5\nChris wins\n");
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(game.finished_with().as_deref(), Some("Chris"));
}

// finishes_the_game_with_cleo_as_the_winner looks the same
```

`as_deref()` turns an `Option<String>` into an `Option<&str>`, so we can compare it with a string
literal.

Notice the order we did this in. First we changed the production code behind an unchanged interface,
so the existing tests could guard us. Only then did we change the tests to fit the new design. Doing
both at once would have meant changing code with nothing to check it against.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time/v2).

## Write the test first

With the game logic out of the way, the `Cli`'s own edge cases are easy to reach. What if someone types
something that isn't a number? The game shouldn't start:

```rust
#[test]
fn does_not_start_the_game_when_the_number_of_players_is_not_a_number() {
    // given
    let input = Cursor::new("Pies\n");
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(input, io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_eq!(game.started_with(), None, "game should not have started");
}
```

## Try to run the test

```text
thread 'does_not_start_the_game_when_the_number_of_players_is_not_a_number' (28704043) panicked at tests/cli.rs:64:5:
assertion `left == right` failed: game should not have started
  left: Some(0)
 right: None
```

## Write enough code to make it pass

Time to stop ignoring the `Result` from `parse`:

```rust
let Ok(number_of_players) = self.read_line()?.trim().parse() else {
    return Ok(());
};
self.game.start(number_of_players);
```

`let … else` is handy here. If the pattern matches, the variable is available for the rest of the
function. If it doesn't, the `else` block runs, and it must leave the function, here with `return`.

## Write the test first

The user should also learn what went wrong. We extend the test to look at the output:

```rust
// given
let input = Cursor::new("Pies\n");
let mut out = Vec::new();
let game = Arc::new(GameSpy::default());
let mut cli = Cli::new(input, &mut out, game.clone());

// ...

// then
assert_eq!(game.started_with(), None, "game should not have started");
let want = format!("{PLAYER_PROMPT}{BAD_PLAYER_INPUT_ERR_MSG}");
assert_eq!(String::from_utf8(out).unwrap(), want);
```

## Try to run the test

```text
error[E0432]: unresolved import `time_v3::BAD_PLAYER_INPUT_ERR_MSG`
 --> tests/cli.rs:7:15
  |
7 | use time_v3::{BAD_PLAYER_INPUT_ERR_MSG, Cli, PLAYER_PROMPT};
  |               ^^^^^^^^^^^^^^^^^^^^^^^^ no `BAD_PLAYER_INPUT_ERR_MSG` in the root
```

## Make it compile, then watch it fail

```rust
/// What we say when the number of players isn't a number.
pub const BAD_PLAYER_INPUT_ERR_MSG: &str =
    "That's not a number of players. Please start again and type a number, like 5.\n";
```

```text
thread 'does_not_start_the_game_when_the_number_of_players_is_not_a_number' (28704799) panicked at tests/cli.rs:67:5:
assertion `left == right` failed
  left: "Please enter the number of players: "
 right: "Please enter the number of players: That's not a number of players. Please start again and type a number, like 5.\n"
```

## Write enough code to make it pass

```rust
let Ok(number_of_players) = self.read_line()?.trim().parse() else {
    self.out.write_all(BAD_PLAYER_INPUT_ERR_MSG.as_bytes())?;
    return self.out.flush();
};
```

## Refactor

"Write a message and flush" now happens twice, so it gets a name:

```rust
/// Writes `message` and makes sure it shows up straight away.
fn tell_user(&mut self, message: &str) -> io::Result<()> {
    self.out.write_all(message.as_bytes())?;
    self.out.flush()
}
```

The tests have a lot of repetition too. A few helpers let each test state its intent in a couple of
lines:

```rust
/// Input as if the user typed each line and pressed enter.
fn user_sends(lines: &[&str]) -> Cursor<String> {
    let mut input = String::new();
    for line in lines {
        input.push_str(line);
        input.push('\n');
    }
    Cursor::new(input)
}

#[track_caller]
fn assert_messages_sent_to_user(out: &[u8], messages: &[&str]) {
    let got = String::from_utf8_lossy(out);
    let want = messages.concat();
    assert_eq!(got, want, "unexpected messages sent to the user");
}

#[track_caller]
fn assert_game_started_with(game: &GameSpy, number_of_players: u32) {
    assert_eq!(
        game.started_with(),
        Some(number_of_players),
        "game was not started with the right number of players"
    );
}

// assert_game_not_started, assert_finish_called_with and
// assert_game_not_finished follow the same pattern
```

`messages: &[&str]` takes any number of messages, and
[`concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) glues them together.

While we're at it, is every test still pulling its weight? The tests about "Chris" and "Cleo" each
check one thing about finishing a game. Combined with starting, they describe complete games, and
we can drop the separate prompt test because the first one covers it:

```rust
#[test]
fn starts_a_game_with_3_players_and_finishes_it_with_chris_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(user_sends(&["3", "Chris wins"]), &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT]);
    assert_game_started_with(&game, 3);
    assert_finish_called_with(&game, "Chris");
}

#[test]
fn starts_a_game_with_8_players_and_records_cleo_as_the_winner() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut cli = Cli::new(user_sends(&["8", "Cleo wins"]), io::sink(), game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_started_with(&game, 8);
    assert_finish_called_with(&game, "Cleo");
}

#[test]
fn prints_an_error_and_does_not_start_the_game_when_the_number_of_players_is_not_a_number() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(user_sends(&["pies"]), &mut out, game.clone());

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_not_started(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_PLAYER_INPUT_ERR_MSG]);
}
```

Read just the test names and you know what the `Cli` does, and also what it doesn't do: nothing about
blinds or leagues.

## Write the test first

One more hole: what if the last line isn't "someone wins"?

```rust
#[test]
fn prints_an_error_and_does_not_finish_the_game_when_the_winner_is_unclear() {
    // given
    let game = Arc::new(GameSpy::default());
    let mut out = Vec::new();
    let mut cli = Cli::new(
        user_sends(&["3", "Lloyd is a killer"]),
        &mut out,
        game.clone(),
    );

    // when
    cli.play_poker().unwrap();

    // then
    assert_game_not_finished(&game);
    assert_messages_sent_to_user(&out, &[PLAYER_PROMPT, BAD_WINNER_INPUT_MSG]);
}
```

## Try to run the test

After adding the `BAD_WINNER_INPUT_MSG` constant, the test fails like this:

```text
thread 'prints_an_error_and_does_not_finish_the_game_when_the_winner_is_unclear' (28726242) panicked at tests/cli.rs:69:5:
assertion `left == right` failed: game should not have finished
  left: Some("Lloyd is a killer")
 right: None
```

Lloyd just won a game by being a killer.

## Write enough code to make it pass

`extract_winner` should admit when there's no winner in the text. That's what `Option` is for, and
[`strip_suffix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_suffix) already
returns one: the text without the suffix, or `None` if the suffix wasn't there.

```rust
/// What we say when we can't tell who won.
pub const BAD_WINNER_INPUT_MSG: &str =
    "Sorry, I didn't get who won. Type the winner like this: Ruth wins\n";

/// Turns "Cleo wins" into "Cleo". Anything else has no winner in it.
fn extract_winner(line: &str) -> Option<&str> {
    line.trim_end().strip_suffix(" wins")
}
```

```rust
pub fn play_poker(&mut self) -> io::Result<()> {
    self.tell_user(PLAYER_PROMPT)?;

    let Ok(number_of_players) = self.read_line()?.trim().parse() else {
        return self.tell_user(BAD_PLAYER_INPUT_ERR_MSG);
    };
    self.game.start(number_of_players);

    let winner_input = self.read_line()?;
    let Some(winner) = extract_winner(&winner_input) else {
        return self.tell_user(BAD_WINNER_INPUT_MSG);
    };
    self.game.finish(winner);
    Ok(())
}
```

Both `let … else` blocks have the same shape, and `play_poker` reads top to bottom like the
conversation it has with the user.

Here's the app at work, with input piped in so the output is easy to show (`echo 3; sleep 1; echo
"Ruth wins"`), and then once with bad input:

```text
Let's play poker
Type {Name} wins to record a win
Please enter the number of players: Blind is now 100
```

```text
Let's play poker
Type {Name} wins to record a win
Please enter the number of players: That's not a number of players. Please start again and type a number, like 5.
```

The first blind is due straight away, so it shows up right after the prompt. When you type in a
terminal yourself, your answer appears in between.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time/v3).

## Wrapping up

### Where our software is at

- Two programs, a web server and a command line app, built from one library.
- Both record wins through a `PlayerStore`.
- The web server shows the league.
- The command line app runs a game of poker and tells the table when the blind goes up.

### Time in Rust

- `std::time::Duration` measures spans of time, and it can be added and multiplied.
- `tokio::spawn` with `tokio::time::sleep` runs something later without blocking anyone. A spawned
  task must own its data (`'static`) and be able to move between threads (`Send`), which is why shared
  things like our writer live behind `Arc<Mutex<…>>`.
- Blocking work, like waiting for keyboard input, belongs on `spawn_blocking`, not on the threads
  that run async tasks.
- tokio has more timing tools worth knowing: `tokio::time::interval` ticks at a fixed rate, and
  `tokio::time::timeout` gives up on a future that takes too long.

### Closures can implement traits

A blanket `impl<F: Fn(…)> Trait for F` lets any matching function or closure be used where the trait
is expected. It's handy for traits with a single method, and it saved us from writing a struct for the
real alerter.

### Listen to your tests

Our tests got cluttered: four dependencies, dummies everywhere, and tests about the `Cli` that had to
know how poker works. That clutter pointed at a design problem, a `Cli` with two jobs. We split it
up in small steps, first behind an unchanged interface, then in the tests. Afterwards, each type's
dependencies describe its job: the `Cli` needs input, output and a game, and `TexasHoldem` needs an
alerter and a store.

One thing remains untested: `print_alerts_to`, the code that actually waits and prints. Testing it
seems to require waiting for real time to pass. In the next chapter we'll see how to avoid that.
