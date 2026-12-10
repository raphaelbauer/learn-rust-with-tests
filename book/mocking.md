# Mocking

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking)**

Here's the task: write a program that counts down from 3. It prints each number on its own line,
pauses for a second after each one, and finishes with "Go!":

```text
3
2
1
Go!
```

We'll write a `countdown` function and call it from `main`:

```rust
fn main() {
    countdown();
}
```

The program is tiny, but it has something we haven't tested before: **time**. Along the way you'll
see how to replace a slow or awkward dependency with a stand-in your test controls, and how Rust's
ownership rules shape that stand-in.

Before writing any code, cut the work into slices, each of which gives us a program that runs:

1. Print 3.
2. Print 3, 2, 1 and Go!
3. Pause for a second between the lines.

Small slices keep you honest. After each one you have software that works and tests that prove it,
instead of a half-built design that only works "once everything is done".

## Write the test first

`countdown` writes text, and the [Dependency Injection](dependency-injection.md) chapter showed us
how to test that: pass in a writer. The program will use standard output, and the test will use a
`Vec<u8>`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn prints_3() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();

        // when
        countdown(&mut buffer)?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "3");
        Ok(())
    }
}
```

## Try to run the test

```text
error[E0425]: cannot find function `countdown` in this scope
  --> src/lib.rs:12:9
   |
12 |         countdown(&mut buffer)?;
   |         ^^^^^^^^^ not found in this scope
```

## Make it compile, then watch it fail

We already know what the signature should be from the last chapter: any writer will do, and
writing can fail.

```rust
use std::io::{self, Write};

pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    Ok(())
}
```

```text
thread 'tests::prints_3' panicked at src/lib.rs:22:9:
assertion `left == right` failed
  left: ""
 right: "3"
```

## Write enough code to make it pass

```rust
pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    write!(out, "3")
}
```

## Refactor

There's nothing to tidy yet, so let's finish the slice by wiring `countdown` into a program. With
the function in `src/lib.rs`, add `src/main.rs`:

```rust
use mocking_v1::countdown;
use std::io;

fn main() -> io::Result<()> {
    countdown(&mut io::stdout())
}
```

As before, the binary imports the library by its package name. In a real project that would be a
name like `countdown` rather than `mocking_v1`.

```sh
cargo run
```

```text
3
```

It doesn't do much, but it runs from end to end and it's tested. From here on, every slice only
has to change a little of something that already works.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v1).

## Counting down from 3

### Write the test first

```rust
#[test]
fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
    // given
    let mut buffer = Vec::new();

    // when
    countdown(&mut buffer)?;

    // then
    let got = String::from_utf8(buffer)?;
    assert_eq!(got, "3\n2\n1\nGo!");
    Ok(())
}
```

`\n` inside a string literal is a line break.

### Try to run the test

```text
thread 'tests::prints_3_2_1_go' panicked at src/lib.rs:22:9:
assertion `left == right` failed
  left: "3"
 right: "3\n2\n1\nGo!"
```

### Write enough code to make it pass

```rust
pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    for i in (1..=3).rev() {
        writeln!(out, "{i}")?;
    }

    write!(out, "Go!")
}
```

`1..=3` is a **range** from 1 up to and including 3 (`1..3` would stop before 3). `.rev()` turns
it around, so the loop sees 3, 2, 1. `writeln!` is `write!` with a line break at the end. Every
write can fail, so each one ends with `?` to hand an error straight back to the caller.

### Refactor

Give the magic values names:

```rust
const FINAL_WORD: &str = "Go!";
const COUNTDOWN_START: u32 = 3;

pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
    }

    write!(out, "{FINAL_WORD}")
}
```

```sh
cargo run
```

```text
3
2
1
Go!
```

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v2).

Now for the pauses. The standard library can put the current thread to sleep:

```rust
use std::thread;
use std::time::Duration;

pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
        thread::sleep(Duration::from_secs(1));
    }

    write!(out, "{FINAL_WORD}")
}
```

`Duration` is the standard type for a span of time. Run the program and you get a proper,
suspenseful countdown.

## Mocking

The program works, and the test still passes. But look at the last line of the test run:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.01s
```

Two things are wrong with this:

- **The test takes three seconds.** That doesn't sound like much, but tests that are run hundreds
  of times a day need to be fast, and every further test of `countdown` would add another three
  seconds. You'd start running the tests less often, and they'd stop helping you.
- **The pauses aren't tested.** Delete the `thread::sleep` line and the test still passes. One of
  the three requirements has no test at all.

The cause is the same as in the last chapter: `countdown` reaches out to a dependency, the real
clock, that the test can't control. And the fix is the same: inject it. Then the program can pass
in real sleeping, and the test can pass in a stand-in that doesn't sleep at all but **records**
that it was asked to.

## Write the test first

First, describe the dependency as a trait:

```rust
pub trait Sleeper {
    fn sleep(&mut self);
}
```

Note what `sleep` doesn't take: a duration. `countdown` only needs to say "pause now", and how
long that pause is will be up to whoever creates the sleeper. That keeps `countdown` simple and
gives the caller control.

Why `&mut self`? A sleeper that records its calls has to change itself every time it's called.
Declaring that in the trait lets our test sleeper do it in plain Rust. With `&self`, it would have
to use the runtime tricks we'll meet later in this chapter. The real sleeper doesn't change
anything, and that's fine: a method that's *allowed* to change `self` doesn't have to.

Now the stand-in for the tests. It lives in the `tests` module, because only tests need it:

```rust
#[derive(Default)]
struct SpySleeper {
    calls: usize,
}

impl Sleeper for SpySleeper {
    fn sleep(&mut self) {
        self.calls += 1;
    }
}
```

This kind of test double is called a **spy**. It behaves just enough like the real thing to be
used, and it records how it was used, so the test can ask about it afterwards. Ours counts how many
times `sleep` was called. (`usize` is the unsigned integer type Rust uses for counts and sizes.)

Update the test to pass in a spy and check it was called three times:

```rust
#[test]
fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
    // given
    let mut buffer = Vec::new();
    let mut spy_sleeper = SpySleeper::default();

    // when
    countdown(&mut buffer, &mut spy_sleeper)?;

    // then
    let got = String::from_utf8(buffer)?;
    assert_eq!(got, "3\n2\n1\nGo!");
    assert_eq!(
        spy_sleeper.calls, 3,
        "the sleeper should be called once per number"
    );
    Ok(())
}
```

## Try to run the test

```text
error[E0061]: this function takes 1 argument but 2 arguments were supplied
  --> src/lib.rs:44:9
   |
44 |         countdown(&mut buffer, &mut spy_sleeper)?;
   |         ^^^^^^^^^              ---------------- unexpected argument #2 of type `&mut SpySleeper`
   |
note: function defined here
  --> src/lib.rs:12:8
   |
12 | pub fn countdown(out: &mut impl Write) -> io::Result<()> {
   |        ^^^^^^^^^
```

## Make it compile, then watch it fail

Add the parameter, in the same style as the writer:

```rust
pub fn countdown(out: &mut impl Write, sleeper: &mut impl Sleeper) -> io::Result<()> {
```

Now `main` doesn't compile any more:

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> src/main.rs:5:5
   |
 5 |     countdown(&mut io::stdout())
   |     ^^^^^^^^^------------------- argument #2 of type `&mut _` is missing
```

The program needs a real `Sleeper`, one that actually waits:

```rust
pub struct DefaultSleeper;

impl Sleeper for DefaultSleeper {
    fn sleep(&mut self) {
        thread::sleep(Duration::from_secs(1));
    }
}
```

`DefaultSleeper` has no fields at all. A struct like that is called a **unit struct**, and its
only value is written `DefaultSleeper`.

```rust
use mocking_v3::{DefaultSleeper, countdown};
use std::io;

fn main() -> io::Result<()> {
    countdown(&mut io::stdout(), &mut DefaultSleeper)
}
```

Everything compiles. The test runs, and fails:

```text
thread 'tests::prints_3_2_1_go' panicked at src/lib.rs:57:9:
assertion `left == right` failed: the sleeper should be called once per number
  left: 0
 right: 3

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s
```

`countdown` still calls `thread::sleep` itself, so the test takes three seconds and the spy never
hears a thing.

## Write enough code to make it pass

Use the injected sleeper:

```rust
pub fn countdown(out: &mut impl Write, sleeper: &mut impl Sleeper) -> io::Result<()> {
    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
        sleeper.sleep();
    }

    write!(out, "{FINAL_WORD}")
}
```

```text
test tests::prints_3_2_1_go ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

From three seconds to no time at all, and the pauses are now part of what we test. `cargo run`
still counts down at the right pace, because `main` passes in the `DefaultSleeper`.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v3).

## Testing the order

One important property is still untested. The pauses must come *between* the lines: print, sleep,
print, sleep, and so on. Our test only counts sleeps. It doesn't know when they happen.

If you're not sure whether your tests would catch a mistake, make the mistake on purpose and see.
Change `countdown` to do all of its sleeping first:

```rust
pub fn countdown(out: &mut impl Write, sleeper: &mut impl Sleeper) -> io::Result<()> {
    for _ in (1..=COUNTDOWN_START).rev() {
        sleeper.sleep();
    }

    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
    }

    write!(out, "{FINAL_WORD}")
}
```

(`_` is a loop variable we don't use.) The test still passes. The output is right and there are
three sleeps, but the countdown would now wait three seconds and then print everything at once.

We need a spy that sees writes *and* sleeps and records them in one list, in the order they
happen. So one spy has to play both roles: the writer and the sleeper.

### Write the test first

A spy that implements both traits:

```rust
const WRITE: &str = "write";
const SLEEP: &str = "sleep";

#[derive(Default)]
struct SpyCountdownOperations {
    calls: Vec<&'static str>,
}

impl Sleeper for SpyCountdownOperations {
    fn sleep(&mut self) {
        self.calls.push(SLEEP);
    }
}

impl Write for SpyCountdownOperations {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls.push(WRITE);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
```

`Write` needs two methods. `write` reports how many bytes it accepted, and we pretend to accept
them all. `flush` would push buffered data out, and we have none. The list holds `&'static str`:
references to string literals, which live for the whole program, like the two constants.

Now hand the spy to `countdown` as both dependencies:

```rust
#[test]
fn sleeps_before_every_print() -> io::Result<()> {
    // given
    let mut spy = SpyCountdownOperations::default();

    // when
    countdown(&mut spy, &mut spy)?;

    // then
    assert_eq!(
        spy.calls,
        vec![WRITE, SLEEP, WRITE, SLEEP, WRITE, SLEEP, WRITE]
    );
    Ok(())
}
```

### Try to run the test

```text
error[E0499]: cannot borrow `spy` as mutable more than once at a time
  --> src/lib.rs:79:29
   |
79 |         countdown(&mut spy, &mut spy)?;
   |         --------- --------  ^^^^^^^^ second mutable borrow occurs here
   |         |         |
   |         |         first mutable borrow occurs here
   |         first borrow later used by call
```

This is the borrowing rule from the [Ownership chapter](ownership-borrowing-and-errors.md): one
writer at a time. `countdown` asks for two exclusive references, and both would point at the same
spy. It doesn't matter that `countdown` happens to use them one after the other. The compiler
checks the *signature*, and the signature promises `countdown` that each reference is the only way
to reach its value. Two of them pointing at one value would break that promise.

So what now? We could change `countdown` to take a single parameter that is both a writer and a
sleeper. But then we'd be bending the real API out of shape to suit a test, and every caller would
need one value that does both jobs.

The better option keeps the API as it is. We pass in **two** spies, and they share **one** list of
calls. Rust has tools for exactly that.

### Sharing a value: `Rc` and `RefCell`

[`Rc<T>`](https://doc.rust-lang.org/std/rc/struct.Rc.html) ("reference counted") is a pointer that
allows a value to have **several owners**. Cloning an `Rc` doesn't copy the value. It creates
another handle to the same value and increases a counter. When the last handle is dropped, the
value is dropped too. `Rc` only works within one thread. Its thread-safe sibling, `Arc`, comes up
when we get to concurrency.

An `Rc` only hands out shared references (`&T`), and you can't change a value through those. That
rule is what keeps sharing safe. For the cases where you need to change a shared value anyway,
there's [`RefCell<T>`](https://doc.rust-lang.org/std/cell/struct.RefCell.html). It moves the
borrow check from compile time to **runtime**:

- `borrow()` gives you shared access, `borrow_mut()` exclusive access.
- The rules are the same as always: many readers or one writer. Break them and the program panics:

```rust
use std::cell::RefCell;

fn main() {
    let calls = RefCell::new(Vec::new());

    let mut first = calls.borrow_mut();
    let mut second = calls.borrow_mut();

    first.push("write");
    second.push("sleep");
}
```

```text
thread 'main' panicked at src/main.rs:7:28:
RefCell already borrowed
```

Changing something through a shared reference like this is called **interior mutability**. It's
safe, because the checks still happen. They just happen while the program runs instead of while
it compiles. That has a cost, so use it when you need it, not by default. Test doubles are a
classic place where it's worth it.

Put together, `Rc<RefCell<Vec<&'static str>>>` reads as "a shared, changeable list". Here's the
spy rebuilt around one:

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct SpyCountdownOperations {
    calls: Rc<RefCell<Vec<&'static str>>>,
}

impl SpyCountdownOperations {
    fn calls(&self) -> Vec<&'static str> {
        self.calls.borrow().clone()
    }
}

impl Sleeper for SpyCountdownOperations {
    fn sleep(&mut self) {
        self.calls.borrow_mut().push(SLEEP);
    }
}

impl Write for SpyCountdownOperations {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls.borrow_mut().push(WRITE);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
```

`#[derive(Clone)]` clones the field, and cloning an `Rc` makes a new handle to the same list. So
every clone of the spy writes into the same `Vec`. The `calls()` method copies the list out, so the
test can compare it without holding on to a borrow.

The test makes two clones, one for each role, and checks the list through a third handle:

```rust
#[test]
fn sleeps_before_every_print() -> io::Result<()> {
    // given
    let spy = SpyCountdownOperations::default();
    let mut writer = spy.clone();
    let mut sleeper = spy.clone();

    // when
    countdown(&mut writer, &mut sleeper)?;

    // then
    assert_eq!(
        spy.calls(),
        vec![WRITE, SLEEP, WRITE, SLEEP, WRITE, SLEEP, WRITE]
    );
    Ok(())
}
```

`writer` and `sleeper` are different values, so lending each of them out exclusively is fine.

### Run the test

With the broken `countdown` still in place:

```text
thread 'tests::sleeps_before_every_print' panicked at src/lib.rs:92:9:
assertion `left == right` failed
  left: ["sleep", "sleep", "sleep", "write", "write", "write", "write", "write", "write", "write"]
 right: ["write", "sleep", "write", "sleep", "write", "sleep", "write"]
```

The test catches the mistake: all the sleeps come first. Now put `countdown` back the way it was,
and run the tests again:

```text
thread 'tests::sleeps_before_every_print' panicked at src/lib.rs:89:9:
assertion `left == right` failed
  left: ["write", "write", "sleep", "write", "write", "sleep", "write", "write", "sleep", "write"]
 right: ["write", "sleep", "write", "sleep", "write", "sleep", "write"]
```

Still red, and the output shows why: every line arrives as *two* writes. `writeln!(out, "{i}")`
hands the number and the line break to the writer in separate `write` calls. That's how Rust's
formatting machinery happens to work, and a different writer, or a different version of Rust,
might do it differently.

Our spy is too nosy. We care that something was *printed* between two sleeps, not how many `write`
calls the printing took. So let's teach the spy to treat a run of writes as one:

```rust
impl Write for SpyCountdownOperations {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut calls = self.calls.borrow_mut();
        // One printed line can arrive in several `write` calls, so a run of
        // writes counts as a single "write" operation.
        if calls.last() != Some(&WRITE) {
            calls.push(WRITE);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
```

`last()` returns an `Option` with a reference to the last item, or `None` if the list is empty. If
the last thing recorded was already a write, this one belongs to the same print.

Both tests pass. This little detour is worth remembering: a spy sees *how* your code does its job,
and that makes it easy to test details nobody cares about by accident.

### Refactor

The new spy can also stand in for the sleeper in the output test, and then `SpySleeper` has no job
left. Delete it:

```rust
#[test]
fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
    // given
    let mut buffer = Vec::new();
    let mut sleeper = SpyCountdownOperations::default();

    // when
    countdown(&mut buffer, &mut sleeper)?;

    // then
    let got = String::from_utf8(buffer)?;
    assert_eq!(got, "3\n2\n1\nGo!");
    Ok(())
}
```

Now each test checks one thing: the first what gets printed, the second the order of printing
and sleeping.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v4).

## A sleeper you can configure

It would be nice to choose the length of the pause in `main`, instead of having one second built
into `DefaultSleeper`.

### Write the test first

We need a sleeper that holds two things: the **duration** to sleep, and the **function** that does
the sleeping. In `main` that function will be `std::thread::sleep`. In the test it will be a stand-in
that only records the duration it was given.

```rust
pub struct ConfigurableSleeper<F> {
    duration: Duration,
    sleep_fn: F,
}

impl<F: FnMut(Duration)> ConfigurableSleeper<F> {
    pub fn new(duration: Duration, sleep_fn: F) -> Self {
        Self { duration, sleep_fn }
    }
}
```

There's some new syntax here:

- `ConfigurableSleeper<F>` is a **generic** struct. `F` stands for the type of the sleep function,
  whatever it turns out to be.
- `F: FnMut(Duration)` restricts `F` to things you can call with a `Duration`. `FnMut` is one of
  three traits for callable things:
  - `Fn` can be called any number of times and only reads what it captured.
  - `FnMut` can be called any number of times and may change what it captured.
  - `FnOnce` can only be called once.

  We pick `FnMut` because our test's stand-in will change a spy each time it's called.
- `Self` inside an `impl` block is a short name for the type being implemented.

The spy for time, in the tests module:

```rust
#[derive(Default)]
struct SpyTime {
    duration_slept: Duration,
}

impl SpyTime {
    fn set_duration_slept(&mut self, duration: Duration) {
        self.duration_slept = duration;
    }
}
```

And the test:

```rust
#[test]
fn configurable_sleeper_sleeps_for_the_configured_time() {
    // given
    let sleep_time = Duration::from_secs(5);
    let mut spy_time = SpyTime::default();
    let mut sleeper =
        ConfigurableSleeper::new(sleep_time, |duration| spy_time.set_duration_slept(duration));

    // when
    sleeper.sleep();

    // then
    assert_eq!(spy_time.duration_slept, sleep_time);
}
```

`|duration| spy_time.set_duration_slept(duration)` is a **closure**: an anonymous function written
inline. Between the bars are its parameters, after them its body. Unlike a normal function, a
closure can use variables from where it was written. This one borrows `spy_time` mutably and calls
a method on it, which is why it's an `FnMut`.

The closure holds that borrow for as long as `sleeper` exists. After the `sleeper.sleep()` call,
`sleeper` is never used again, so the borrow ends there, and the `then` step can read `spy_time`.

### Try to run the test

```text
error[E0599]: no method named `sleep` found for struct `ConfigurableSleeper<F>` in the current scope
   --> src/lib.rs:103:17
    |
 17 | pub struct ConfigurableSleeper<F> {
    | --------------------------------- method `sleep` not found for this struct
...
103 |         sleeper.sleep();
    |                 ^^^^^ method not found in `ConfigurableSleeper<{closure@src/lib.rs:100:50: 100:60}>`
    |
    = help: items from traits can only be used if the trait is implemented and in scope
note: `Sleeper` defines an item `sleep`, perhaps you need to implement it
```

Notice the type in the message: `ConfigurableSleeper<{closure@src/lib.rs:100:50: 100:60}>`. Every
closure has its own unique type that you can't write down, which is one reason we made the struct
generic.

### Make it compile, then watch it fail

```rust
impl<F: FnMut(Duration)> Sleeper for ConfigurableSleeper<F> {
    fn sleep(&mut self) {}
}
```

```text
thread 'tests::configurable_sleeper_sleeps_for_the_configured_time' panicked at src/lib.rs:110:9:
assertion `left == right` failed
  left: 0ns
 right: 5s
```

### Write enough code to make it pass

```rust
impl<F: FnMut(Duration)> Sleeper for ConfigurableSleeper<F> {
    fn sleep(&mut self) {
        (self.sleep_fn)(self.duration);
    }
}
```

The parentheses around `self.sleep_fn` matter. `self.sleep_fn(…)` would look for a *method*
called `sleep_fn`. `(self.sleep_fn)(…)` takes the *field* and calls the function stored in it.

All tests pass.

### Cleanup and refactor

Use the new sleeper in `main`:

```rust
use mocking_v5::{ConfigurableSleeper, countdown};
use std::io;
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    let mut sleeper = ConfigurableSleeper::new(Duration::from_secs(1), thread::sleep);
    countdown(&mut io::stdout(), &mut sleeper)
}
```

`thread::sleep` is passed without parentheses, as a value. A plain function implements `FnMut`
too, so it fits wherever our closure did.

The program behaves exactly as before, and the tests didn't change. `ConfigurableSleeper` can now
do everything `DefaultSleeper` did, and more, so delete `DefaultSleeper`.

> **Why a generic instead of `Box<dyn FnMut(Duration)>`?** A boxed trait object would work in
> `main`, but a `Box<dyn …>` stored in a struct must not borrow anything unless you add lifetime
> annotations, and our test's closure borrows `spy_time`. The generic version accepts both without
> any extra ceremony.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v5).

## But isn't mocking evil?

You'll hear people say that mocking makes tests brittle and code worse. Mocks can certainly be
misused, but the problems usually point somewhere else: at the design of the code, or at what the
tests choose to check. Here are some things worth keeping in mind.

**Mock at the edges.** Replace things your test can't control or can't afford: the clock, the
network, the file system, random numbers, other services. Logic that only computes something from
its inputs needs no test doubles at all.

**Many doubles means a design problem.** If a test needs five fake collaborators before it can call
a function, the function is probably doing too much. Splitting it up, or grouping several
fine-grained dependencies behind one meaningful trait, usually makes both the code and the tests
simpler.

**Check outcomes before interactions.** "What did it write?" is a sturdier question than "which
methods did it call, in what order?". Prefer a real lightweight implementation, like our
`Vec<u8>`, or a simple fake over a spy. Use a spy when the interaction *is* the behaviour you care
about, as with the pauses between lines. And even then, record only what matters. Our spy almost
pinned down how many `write` calls a line takes, which nobody cares about.

**Refactoring shouldn't break tests.** Refactoring means changing the code without changing what it
does. If a refactoring forces you to rewrite tests, those tests were checking how the code works
rather than what it does. When you write a test, ask yourself whether it would survive a
reasonable rewrite of the code behind it.

**Test through the public API.** Rust lets the `tests` module call private functions, and once in a
while that's useful. But private functions are details that change freely. Tests tied to them make
change harder without making the behaviour any safer.

### What about mocking libraries?

There are crates that generate test doubles for you. The best known is
[mockall](https://docs.rs/mockall): put `#[automock]` on a trait and it generates a mock type where
you set up expected calls and return values. In a large team, generated mocks bring a consistent
style to many tests.

We wrote our doubles by hand, and that's a good way to start. You can see there's no magic: a test
double is just another implementation of a trait. You also get practice implementing traits, and
you notice when a trait grows so big that hand-writing a double for it becomes a chore. That's
useful design feedback, and a library would hide it from you.

## Bonus: writing your own iterator

We've been counting down with `(1..=COUNTDOWN_START).rev()`, a range turned around. Ranges are
iterators, and so are the things `.rev()`, `.map()` and `.filter()` return. Iterators are
everywhere in Rust, so it's worth seeing how to write one yourself.

### Write the test first

```rust
#[test]
fn counts_down_from_a_number() {
    let got: Vec<u32> = count_down_from(3).collect();

    assert_eq!(got, vec![3, 2, 1]);
}
```

`collect()` runs an iterator to the end and gathers its items into a collection. The type
annotation on `got` tells it which collection we want.

### Try to run the test

```text
error[E0425]: cannot find function `count_down_from` in this scope
  --> src/lib.rs:82:29
   |
82 |         let got: Vec<u32> = count_down_from(3).collect();
   |                             ^^^^^^^^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

An iterator is any type that implements the
[`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) trait. It needs one type and
one method: `Item`, the type of the things it produces, and `next`, which returns the next one as
`Some(item)`, or `None` when there are no more.

```rust
struct CountDown {
    next: u32,
}

impl Iterator for CountDown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }
}

pub fn count_down_from(from: u32) -> impl Iterator<Item = u32> {
    CountDown { next: from }
}
```

The return type `impl Iterator<Item = u32>` means "some iterator of `u32`s". Callers can use
everything iterators offer, but they don't learn about `CountDown`, which can stay private.

```text
thread 'tests::counts_down_from_a_number' panicked at src/lib.rs:100:9:
assertion `left == right` failed
  left: []
 right: [3, 2, 1]
```

### Write enough code to make it pass

```rust
fn next(&mut self) -> Option<u32> {
    if self.next == 0 {
        return None;
    }

    let current = self.next;
    self.next -= 1;
    Some(current)
}
```

`next` takes `&mut self` because producing an item moves the iterator forward. Every other
iterator method, from `map` to `collect` to `sum`, is built on top of `next`, so you get all of
them for free.

### Refactor

Use it in `countdown`:

```rust
for i in count_down_from(COUNTDOWN_START) {
    writeln!(out, "{i}")?;
    sleeper.sleep();
}
```

A `for` loop works with anything that implements `Iterator`, so the loop calls our `next` until it
returns `None`. The tests still pass. Whether this reads better than `(1..=COUNTDOWN_START).rev()`
is a matter of taste. But now you know what's behind every `for` loop in Rust.

The final code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/mocking/v6).

## Wrapping up

### Working in slices

- When a problem isn't trivial, split it into thin slices that each end in working, tested
  software. Get something running end to end early, then grow it one small step at a time.
- When you doubt a test, break the code on purpose. If the tests stay green, you've found a missing
  test.

### Mocking

- Without a test double, the pauses in our countdown couldn't be tested at all, and the test that
  did exist took three seconds.
- A dependency you can't control in a test, like time, becomes a trait. The program passes the
  real implementation, and tests pass a double.
- A **spy** is a test double that records how it was used. There are other kinds too, such as
  stubs, fakes and mocks with expectations. "Test double" is the umbrella term. Martin Fowler's
  short [article on test doubles](https://martinfowler.com/bliki/TestDouble.html) explains the
  differences.
- Use doubles at the edges of your system, check outcomes before interactions, and keep spies from
  recording details you don't care about.

### Rust

- A trait method with `&mut self` lets a test double record calls without any tricks.
- Two `&mut` borrows of one value can't coexist, even in a test. `Rc` lets several handles own one
  value, and `RefCell` allows changing it through them, with the borrow rules checked at runtime.
- Closures capture their surroundings. `Fn`, `FnMut` and `FnOnce` describe how they may be called,
  and a generic struct like `ConfigurableSleeper<F>` can store one. Plain functions such as
  `thread::sleep` fit the same traits.
- Implementing `Iterator` takes one method, `next`, and gives you the whole iterator toolbox and
  `for` loops for free.
