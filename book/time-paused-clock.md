# Revisiting time with a paused clock

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time-paused-clock)**

In [the time chapter](time.md), the command line app learned to announce the blinds. Its tests never
wait for anything. They check *what* gets scheduled: `TexasHoldem` asks a `BlindAlerter` for an alert
of 200 chips after 10 minutes, and a `SpyBlindAlerter` writes that request down.

Those tests run in no time and never flake, and we'd write them the same way again. Still, look at
what they leave out: `print_alerts_to`, the only code that actually sleeps and actually writes
something, is never run by any test. Break its timing or its wording, and the whole suite stays
green.

We skipped it for a reason. Testing it seemed to mean either waiting for real time in the test, or
using tiny durations and hoping a busy machine keeps up. Neither is appealing.

tokio has a better answer: a **paused clock**. Inside a test, you can stop tokio's time and move it
forward yourself, so code that sleeps for minutes runs in microseconds, and always the same way. In
this chapter we'll test the real alerter with it, and learn a few things about our alerter along the
way.

## Just enough about tokio's paused clock

- `#[tokio::test(start_paused = true)]` runs the test with tokio's clock stopped. It needs tokio's
  `test-util` feature, which our workspace turns on, and it only works on the single-threaded runtime
  that `#[tokio::test]` uses by default.
- The paused clock is the one behind `tokio::time`: `sleep`, `sleep_until`, `timeout`, `interval`
  and `tokio::time::Instant`. It doesn't affect `std::time::Instant` or `std::thread::sleep`.
- [`tokio::time::advance(duration)`](https://docs.rs/tokio/latest/tokio/time/fn.advance.html) moves
  the paused clock forward. Every timer that's due by then fires.
- **Auto-advance:** when no task can make any progress, and all of them are waiting for timers, the
  runtime would normally go to sleep until the next timer is due. With a paused clock, it skips the
  waiting: it moves the clock straight to the next deadline. Time never moves on its own while some
  task still has work to do.

That's enough to begin with. The rest we'll find out by running tests.

## The code so far

We continue from [time v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time/v3). The alerter in `src/blind_alerter.rs` looks like this:

```rust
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

## Write the test first

We'll start without the paused clock, to see what it saves us from. The plan: hand the alerter a
buffer, schedule an alert in 5 seconds, wait 6, and look in the buffer. A `Vec<u8>` is a writer, so
let's lend it one:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn prints_the_alert_when_it_is_due() {
        // given
        let mut out = Vec::new();
        let alerter = print_alerts_to(&mut out);

        // when
        alerter.schedule_alert_at(Duration::from_secs(5), 100);
        tokio::time::sleep(Duration::from_secs(6)).await;

        // then
        assert_eq!(String::from_utf8(out).unwrap(), "Blind is now 100\n");
    }
}
```

## Try to run the test

```text
error[E0597]: `out` does not live long enough
  --> src/blind_alerter.rs:53:39
   |
52 |         let mut out = Vec::new();
   |             ------- binding `out` declared here
53 |         let alerter = print_alerts_to(&mut out);
   |                       ----------------^^^^^^^^-
   |                       |               |
   |                       |               borrowed value does not live long enough
   |                       argument requires that `out` is borrowed for `'static`
...
61 |     }
   |     - `out` dropped here while still borrowed
   |
note: requirement that the value outlives `'static` introduced here
  --> src/blind_alerter.rs:30:23
   |
30 |     W: Write + Send + 'static,
   |                       ^^^^^^^

error[E0505]: cannot move out of `out` because it is borrowed
  --> src/blind_alerter.rs:60:38
   |
52 |         let mut out = Vec::new();
   |             ------- binding `out` declared here
53 |         let alerter = print_alerts_to(&mut out);
   |                       -------------------------
   |                       |               |
   |                       |               borrow of `out` occurs here
   |                       argument requires that `out` is borrowed for `'static`
...
60 |         assert_eq!(String::from_utf8(out).unwrap(), "Blind is now 100\n");
   |                                      ^^^ move out of `out` occurs here
```

The compiler has spotted a real problem, not just a technicality. The alert task writes into the
buffer from the background, and the test reads the same buffer. Nothing in this code would stop the
two from happening at the same moment. The first error says the task might outlive `out`. The second
says we can't take the buffer back while the alerter still has it. Either way, the code is rejected
before it ever runs.

> **Coming from Go:** the Go version of this test compiles, and the problem only shows up as a data
> race when you run it with `-race`. In Rust, sharing something between a background task and the
> test has to be spelled out in the types, so this kind of race can't compile.

## Make it compile, then watch it fail

To share the buffer, both sides need a handle to it, and access needs a lock. That's an
`Arc<Mutex<Vec<u8>>>`. A small wrapper makes it a writer:

```rust
/// A writer for tests. Its clones share one buffer, so the test can keep
/// a clone and read what the code under test wrote into another one.
#[derive(Clone, Default)]
struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    fn contents(&self) -> String {
        let bytes = self.0.lock().unwrap();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
```

The alerter gets one clone, and the test keeps another:

```rust
#[tokio::test]
async fn prints_the_alert_when_it_is_due() {
    // given
    let out = SharedBuffer::default();
    let alerter = print_alerts_to(out.clone());

    // when
    alerter.schedule_alert_at(Duration::from_secs(5), 100);
    tokio::time::sleep(Duration::from_secs(6)).await;

    // then
    assert_eq!(out.contents(), "Blind is now 100\n");
}
```

## Write enough code to make it pass

There's nothing to write: the alerter works.

```text
test blind_alerter::tests::prints_the_alert_when_it_is_due ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 6.00s
```

The test is correct, and it costs six seconds of staring at the screen to check a single line. A
real game's schedule can stretch past the ninety-minute mark. Tests this slow don't survive for long:
sooner or later someone marks them `#[ignore]`, or swaps minutes for milliseconds, and then the test
is about a game nobody plays.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time-paused-clock/v1).

## Pausing the clock

Let's stop the clock. And since time is under our control now, surely we don't need the sleep any
more?

```rust
#[tokio::test(start_paused = true)]
async fn prints_the_alert_when_it_is_due() {
    // given
    let out = SharedBuffer::default();
    let alerter = print_alerts_to(out.clone());

    // when
    alerter.schedule_alert_at(Duration::from_secs(5), 100);

    // then
    assert_eq!(out.contents(), "Blind is now 100\n");
}
```

```text
thread 'blind_alerter::tests::prints_the_alert_when_it_is_due' (28772357) panicked at src/blind_alerter.rs:60:9:
assertion `left == right` failed
  left: ""
 right: "Blind is now 100\n"
```

Pausing tokio's clock really does stop it, and nothing in this test moves it on. Worse, the test
never awaits anything, so on the single-threaded test runtime the alert task hasn't been given a
single chance to run. The test still has to wait for the alert. What changes is the price: with the
clock paused, the waiting is free. So the sleep goes back in:

```rust
// when
alerter.schedule_alert_at(Duration::from_secs(5), 100);
tokio::time::sleep(Duration::from_secs(6)).await;
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.00s
```

Here's what happened, step by step:

1. The test sleeps until 6 s. It can't continue, so the runtime runs the alert task, which sleeps
   until 5 s.
2. Now every task is waiting for a timer. Auto-advance moves the clock to the earliest deadline, 5 s.
   The alert task wakes up and writes to the buffer.
3. Everyone is waiting again. The clock jumps to 6 s, and the test wakes up and finds the alert.

No real time passed at all.

## Sleeping is not synchronising

Why 6 seconds, though? We want to know the alert arrives *at* 5 seconds, so why not sleep exactly 5?

```rust
tokio::time::sleep(Duration::from_secs(5)).await;
```

```text
thread 'blind_alerter::tests::prints_the_alert_when_it_is_due' (28782150) panicked at src/blind_alerter.rs:61:9:
assertion `left == right` failed
  left: ""
 right: "Blind is now 100\n"
```

Now both timers are due at the same instant. When the clock reaches 5 s, both tasks wake up, and tokio
may run them in either order. Here our test got its turn first and looked into an empty buffer.

That's worth remembering beyond this test. A sleep says when you'd *like* to look. It doesn't promise
that another task has finished its work by then. The 6-second version passes because the alert is
due a whole second earlier. It doesn't prove the alert arrives at 5 s, only that it arrives
somewhere before 6 s.

With the 6-second sleep back in place, the code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time-paused-clock/v2).

## Listen to the test

Our test works, but look at what it took:

- a `SharedBuffer` type, with a lock and a `Write` implementation, just so the test can see what was
  written;
- a sleep with a "safety margin", because the test has no way to find out exactly when the alert
  arrived.

When a test is this awkward, the design is often trying to tell us something. `print_alerts_to` does
two jobs. It decides **when** an alert is due and what it says, and it also decides **where** the
alert goes. The second job is the reason we needed the shared buffer, and it isn't really the
alerter's business: the command line app wants alerts in the terminal, and the next chapter's web
server will want them somewhere else entirely.

Let's split the two jobs. The alerter keeps the timing and the wording, and hands each finished
message over at the right moment. Where it ends up is for the code that set up the alerter to say.
Handing values from one task to another is exactly what channels do: the alerter sends into one, and
the receiving end goes to whoever wants to hear about the blinds.

## Write the test first

We'd like a function that returns the alerter together with the receiving end of its channel:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::error::TryRecvError;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn sends_the_alert_when_it_is_due_and_not_before() {
        // given
        let (alerter, mut alerts) = blind_alerts();
        let start = Instant::now();

        // when
        alerter.schedule_alert_at(Duration::from_secs(5), 100);

        // then
        tokio::time::advance(Duration::from_millis(4999)).await;
        assert_eq!(
            alerts.try_recv(),
            Err(TryRecvError::Empty),
            "did not expect an alert yet"
        );

        assert_eq!(alerts.recv().await.as_deref(), Some("Blind is now 100"));
        assert_eq!(
            start.elapsed(),
            Duration::from_secs(5),
            "the alert came at the wrong time"
        );
    }
}
```

This test can be precise in a way the old one couldn't.

- `advance` moves the clock to one millisecond before the deadline.
  [`try_recv`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.UnboundedReceiver.html#method.try_recv)
  never waits: it returns a message if one is there, and `Err(TryRecvError::Empty)` if not. Nothing
  should be there yet.
- `recv().await` waits until a message arrives. Our test can't make progress, the alert task is
  waiting for its timer, so auto-advance moves the clock to the next deadline and the alert arrives.
- `start` is a `tokio::time::Instant`, which reads the paused clock. So `start.elapsed()` tells us
  exactly how much paused time passed before the alert arrived. It should be exactly 5 seconds, not
  "somewhere before 6".

No shared buffer, no guessing at a sleep.

## Try to run the test

```text
error[E0425]: cannot find function `blind_alerts` in this scope
  --> src/blind_alerter.rs:54:37
   |
54 |         let (alerter, mut alerts) = blind_alerts();
   |                                     ^^^^^^^^^^^^ not found in this scope
```

## Make it compile, then watch it fail

We take `print_alerts_to` and swap the writer for a channel. An **unbounded** channel never makes the
sender wait, which suits a handful of alerts:

```rust
use tokio::sync::mpsc::{self, UnboundedReceiver};

/// Creates a `BlindAlerter`, and the receiver its alerts arrive on.
///
/// When an alert is due, its message ("Blind is now 100") is sent to the
/// receiver. Each alert waits in a tokio task of its own, so the alerter must
/// be used inside a tokio runtime.
pub fn blind_alerts() -> (impl BlindAlerter, UnboundedReceiver<String>) {
    let (sender, receiver) = mpsc::unbounded_channel();

    let alerter = move |after: Duration, amount: u32| {
        let sender = sender.clone();
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            // If nobody is listening any more, there's nobody left to alert.
            let _ = sender.send(format!("Blind is now {amount}"));
        });
    };

    (alerter, receiver)
}
```

Every task gets its own clone of the sender. Sending only fails when the receiver is gone, and then
there's nobody to tell, so we ignore the result.

It compiles, and the test fails, though not where you might expect:

```text
thread 'blind_alerter::tests::sends_the_alert_when_it_is_due_and_not_before' (28798604) panicked at src/blind_alerter.rs:67:9:
assertion `left == right` failed: the alert came at the wrong time
  left: 9.999s
 right: 5s
```

The alert arrived, with the right text, but almost **5 seconds late**. And that's not because of the
channel. `print_alerts_to` had the same flaw all along, and our old test was too vague to notice.

`tokio::time::sleep(after)` starts counting when the sleep is created, and that happens inside the
task, when the task runs for the first time. Spawning a task doesn't run it straight away. In our test,
the task first ran during `advance`, after the clock had already moved to 4.999 s, so it slept until
9.999 s. In a real program the gap between spawning and running is usually tiny, but on a busy machine
every alert would drift a little later than planned.

## Write enough code to make it pass

The alert is due `after` from when it was **scheduled**. So we work out the deadline right away, and
let the task sleep until then with
[`sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html):

```rust
use tokio::time::Instant;

let alerter = move |after: Duration, amount: u32| {
    // The clock starts now, not whenever the task first gets to run.
    let due = Instant::now() + after;
    let sender = sender.clone();
    tokio::spawn(async move {
        tokio::time::sleep_until(due).await;
        // If nobody is listening any more, there's nobody left to alert.
        let _ = sender.send(format!("Blind is now {amount}"));
    });
};
```

Note that it's `tokio::time::Instant`, not `std::time::Instant`. Only tokio's follows the paused
clock.

The test passes, in no time at all, and it pins down both halves of the requirement: nothing before
the deadline, and the alert exactly at the deadline.

## Refactor

`print_alerts_to` and the `SharedBuffer` can go. Re-export `blind_alerts` instead, and let `main`
decide where alerts end up. For the command line app, that's the terminal:

```rust
#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let (alerter, mut alerts) = blind_alerts();
    let game = Arc::new(TexasHoldem::new(Arc::new(alerter), store));

    tokio::spawn(async move {
        while let Some(alert) = alerts.recv().await {
            println!("{alert}");
        }
    });

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    // Reading from the terminal blocks, so it runs on a thread made for blocking work.
    tokio::task::spawn_blocking(move || {
        Cli::new(io::stdin().lock(), io::stdout(), game).play_poker()
    })
    .await?
}
```

`while let Some(alert) = alerts.recv().await` keeps printing until every sender is gone, which won't
happen before the program ends.

What about the `SpyBlindAlerter`? It still has its job. The `TexasHoldem` tests check the arithmetic:
which amounts get scheduled at which offsets, for a given number of players. They don't need any clock
at all. The paused clock fills a different gap: it checks that the mechanism that does the waiting
actually works.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/time-paused-clock/v3).

## Wrapping up

### What we've covered

- `#[tokio::test(start_paused = true)]` stops tokio's clock for a test. It only moves when you call
  `tokio::time::advance`, or when auto-advance kicks in because every task is waiting for a timer.
- Code that sleeps for minutes can be tested in microseconds, and the result is the same on every run.
- A sleep in a test isn't synchronisation. Two things due at the same instant can run in either
  order, and a sleep with a "safety margin" only proves that something happened before the margin ran
  out.
- When testing gets awkward, look at the design. Our alerter decided both *when* and *where*. Moving
  the *where* out, into a channel, made the code simpler and the test exact.
- An exact test found a real bug: `sleep(after)` inside a spawned task starts counting when the task
  first runs, not when it was spawned. Work out the deadline up front and use `sleep_until`.

### Gotchas

- The paused clock only works on the single-threaded runtime, the default for `#[tokio::test]`.
- `std::time::Instant` and `std::thread::sleep` know nothing about it. Use `tokio::time` in code you
  want to test this way.
- Yielding (`tokio::task::yield_now`) lets other tasks run, but doesn't move a paused clock.
- `advance` moves the clock and yields once. A task that was woken by the move may still be waiting
  for its turn when `advance` returns. Prefer awaiting the thing you actually expect, like
  `recv().await`, over checking right after `advance`.
- If a test awaits something that will never happen, and no timer is pending, it hangs. Wrapping the
  wait in `tokio::time::timeout` turns that into a quick failure. Under a paused clock, auto-advance
  jumps straight to the timeout, so even `timeout(Duration::from_secs(3600), …)` gives up instantly.
- Real network and file IO don't take part in any of this. Tests that need them still run in real
  time.

### Further reading

- [`tokio::time::pause`](https://docs.rs/tokio/latest/tokio/time/fn.pause.html) explains paused time
  and auto-advance in detail.
- [`tokio::time::advance`](https://docs.rs/tokio/latest/tokio/time/fn.advance.html)
- [`#[tokio::test]`](https://docs.rs/tokio/latest/tokio/attr.test.html) lists its options, including
  `start_paused`.
