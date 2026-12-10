# Concurrency

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/concurrency)**

A teammate wrote a function that checks whether a list of websites is up. It's in production and
it works, but people are complaining that it's slow. You've been asked to speed it up without
breaking it.

That's a nice setup for this chapter. The behaviour must not change, so the existing test keeps us
honest. A benchmark will tell us whether we actually made things faster. In between we'll meet
threads, `move` closures, channels, and the two marker traits that make Rust's concurrency safe:
`Send` and `Sync`.

## The code we were given

```rust
use std::collections::HashMap;

/// Checks a single URL and reports whether the website is up.
pub type WebsiteChecker = fn(&str) -> bool;

/// Checks every URL with `checker` and returns the result for each one.
pub fn check_websites(checker: WebsiteChecker, urls: &[String]) -> HashMap<String, bool> {
    let mut results = HashMap::new();

    for url in urls {
        results.insert(url.clone(), checker(url));
    }

    results
}
```

`fn(&str) -> bool` is a **function pointer** type: any plain function that takes a `&str` and
returns a `bool` fits. `type` gives that type a friendlier name. Passing the checker in, rather than
making real HTTP calls inside `check_websites`, is the dependency injection you saw earlier. It's
what lets the test run without a network:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn mock_website_checker(url: &str) -> bool {
        url != "waat://furhurterwe.geds"
    }

    #[test]
    fn checks_every_website() {
        // given
        let websites = vec![
            "http://google.com".to_string(),
            "http://blog.gypsydave5.com".to_string(),
            "waat://furhurterwe.geds".to_string(),
        ];

        // when
        let got = check_websites(mock_website_checker, &websites);

        // then
        let want = HashMap::from([
            ("http://google.com".to_string(), true),
            ("http://blog.gypsydave5.com".to_string(), true),
            ("waat://furhurterwe.geds".to_string(), false),
        ]);
        assert_eq!(got, want);
    }
}
```

`HashMap::from` builds a map from an array of key-value pairs, and `assert_eq!` compares two maps
by their contents, whatever order the entries are stored in.

## Write the test first

"Slow" isn't something a normal test can check. What we need is a **benchmark**: code that runs
`check_websites` many times and reports how long one run takes.

Rust's built-in `#[bench]` attribute only works on the nightly compiler. On stable Rust, the
community standard is [criterion](https://docs.rs/criterion), which also does the statistics for
you and remembers earlier results so it can tell you whether a change helped.

Criterion is only needed for benchmarking, so it goes into `[dev-dependencies]`. Benchmarks live in
a `benches/` folder next to `src/`, and each one is declared in `Cargo.toml`:

```toml
[dev-dependencies]
criterion = { workspace = true }

[[bench]]
name = "check_websites"
harness = false
```

`harness = false` tells Cargo that criterion brings its own `main` function, instead of the
built-in test harness.

In `benches/check_websites.rs`:

```rust
use std::thread;
use std::time::Duration;

use concurrency_v1::check_websites;
use criterion::{Criterion, criterion_group, criterion_main};

fn slow_stub_website_checker(_url: &str) -> bool {
    thread::sleep(Duration::from_millis(20));
    true
}

fn bench_check_websites(c: &mut Criterion) {
    let urls = vec!["a url".to_string(); 100];

    c.bench_function("check_websites", |b| {
        b.iter(|| check_websites(slow_stub_website_checker, &urls));
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(10);
    targets = bench_check_websites
}
criterion_main!(benches);
```

- A benchmark is compiled as a separate program that uses our crate from the outside, just like
  any other user would. That's why it imports `concurrency_v1::check_websites`. Every step of this
  book's chapters is its own crate, named `<chapter>-vN`. In your own project the crate would simply
  be called `concurrency`.
- `slow_stub_website_checker` is a stub that pretends each website takes 20 milliseconds to answer.
  The leading underscore in `_url` says "I know I'm not using this".
- `vec!["a url".to_string(); 100]` creates a vector with 100 copies of the same string.
- `b.iter(...)` is the part criterion measures. It calls the closure over and over.
- Criterion takes 100 samples by default. One run of our slow function takes seconds, so we ask for
  10 samples, the minimum.

## Try to run the test

```sh
cargo bench
```

```text
Benchmarking check_websites: Warming up for 3.0000 s

Warning: Unable to complete 10 samples in 5.0s. You may wish to increase target time to 23.6s.
Benchmarking check_websites: Collecting 10 samples in estimated 23.561 s (10 iterations)
Benchmarking check_websites: Analyzing
check_websites          time:   [2.3540 s 2.3625 s 2.3710 s]
```

The three numbers are a lower bound, the best estimate and an upper bound. One call to
`check_websites` takes about **2.36 seconds**: 100 websites times 20 milliseconds, one after the
other. The warning just says that criterion needed longer than it planned. That's fine for us.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/concurrency/v1).

## Write enough code to make it pass

Picture having to phone a hundred shops to ask whether something is in stock, and every shop puts
you on hold for twenty seconds. Doing it alone, one call after another, takes over half an hour.
With a hundred friends who each make one call at the same time, you're done in twenty seconds plus
the time it takes to collect the answers.

That's **concurrency**: several pieces of work in progress at once. Our checks spend all their time
waiting, so if they wait *together* instead of in a queue, the whole thing gets much faster.

The simplest tool Rust gives you is a **thread**. [`std::thread::spawn`](https://doc.rust-lang.org/std/thread/fn.spawn.html)
takes a closure and runs it on a new operating-system thread, while the code that called `spawn`
carries on straight away. Let's start each check on its own thread, writing the result into the map
just like before:

```rust
use std::collections::HashMap;
use std::thread;

pub fn check_websites(checker: WebsiteChecker, urls: &[String]) -> HashMap<String, bool> {
    let mut results = HashMap::new();

    for url in urls {
        thread::spawn(|| {
            results.insert(url.clone(), checker(url));
        });
    }

    results
}
```

> **Coming from Go:** `thread::spawn(|| …)` is the closest thing to `go func() { … }()`. The
> difference is weight: a goroutine is a tiny task scheduled by the Go runtime, while a Rust
> `std::thread` is a real OS thread with its own stack. A hundred threads are no problem. A hundred
> thousand would be. For huge numbers of tasks that mostly wait, Rust uses `async`, which we meet in
> the next chapter.

### Try to run the test

```text
error[E0373]: closure may outlive the current function, but it borrows `results`, which is owned by the current function
  --> src/lib.rs:10:23
   |
10 |         thread::spawn(|| {
   |                       ^^ may outlive borrowed value `results`
11 |             results.insert(url.clone(), checker(url));
   |             ------- `results` is borrowed here
   |
note: function requires argument type to outlive `'static`
help: to force the closure to take ownership of `results` (and any other referenced variables), use the `move` keyword
   |
10 |         thread::spawn(move || {
   |                       ++++

error[E0499]: cannot borrow `results` as mutable more than once at a time
  --> src/lib.rs:10:23
   |
10 |           thread::spawn(|| {
   |           -             ^^ `results` was mutably borrowed here in the previous iteration of the loop
   |  _________|
   | |
11 | |             results.insert(url.clone(), checker(url));
   | |             ------- borrows occur due to use of `results` in closure
12 | |         });
   | |__________- argument requires that `results` is borrowed for `'static`
```

There are five errors in total, all about the same two problems. Both are worth understanding.

**The thread may outlive the function.** A spawned thread runs on its own schedule. Nothing stops
`check_websites` from returning while the threads are still busy, and when it returns, its local
variables are gone. A closure that *borrows* `results` would then point at freed memory. That's why
`thread::spawn` demands a closure that is `'static`: one that holds no borrowed data, or only
borrows things that live for the whole program.

**A hundred threads would change the same map at once.** The second error says `results` is
borrowed mutably again in every iteration of the loop. The borrowing rules allow one `&mut` at a
time, and that rule is exactly what rules out a **data race**: two threads touching the same memory
at the same moment, with at least one of them writing. A `HashMap` that is being written by two
threads at once can end up corrupted.

> **Coming from Go:** the Go version of this code compiles. Depending on timing it returns an empty
> map, because nothing waits for the goroutines, or it crashes with `fatal error: concurrent map
> writes`. You'd find the race with `go test -race`, and only if your tests happen to hit it. Rust
> rejects it before the program exists.

### Taking ownership with `move`

The compiler suggests `move`. A `move` closure takes ownership of every variable it uses, instead
of borrowing it. The `url` we get from the loop is still a reference into the caller's slice, so we
clone it first and move the clone into the thread:

```rust
for url in urls {
    let url = url.clone();
    thread::spawn(move || {
        let is_up = checker(&url);
        results.insert(url, is_up);
    });
}
```

```text
error[E0382]: use of moved value: `results`
  --> src/lib.rs:17:5
   |
 7 |     let mut results = HashMap::new();
   |         ----------- move occurs because `results` has type `HashMap<String, bool>`, which does not implement the `Copy` trait
 8 |
 9 |     for url in urls {
   |     --------------- inside of this loop
10 |         let url = url.clone();
11 |         thread::spawn(move || {
   |                       ------- value moved into closure here, in previous iteration of loop
...
17 |     results
   |     ^^^^^^^ value used here after move
```

The `url` problem is gone. Each thread now owns its own `String`, and the checker is a function
pointer, which is `Copy`, so every thread gets a copy of it too. But a value has exactly one owner.
The first thread took the map, and there's nothing left for the second thread, or for the
`return` at the end. The help text suggests cloning the map, which would compile and give each
thread its own private map that nobody ever reads. Not what we want.

### Sharing the map

In the Mocking chapter you shared a value between several owners with `Rc<RefCell<…>>`. Let's try
that:

```rust
let results = Rc::new(RefCell::new(HashMap::new()));

for url in urls {
    let url = url.clone();
    let results = Rc::clone(&results);
    thread::spawn(move || {
        let is_up = checker(&url);
        results.borrow_mut().insert(url, is_up);
    });
}

results.take()
```

```text
error[E0277]: `Rc<RefCell<HashMap<String, bool>>>` cannot be sent between threads safely
  --> src/lib.rs:14:23
   |
14 |           thread::spawn(move || {
   |           ------------- ^------
   |           |             |
   |  _________|_____________within this `{closure@src/lib.rs:14:23: 14:30}`
   | |         |
   | |         required by a bound introduced by this call
...
   | |_________^ `Rc<RefCell<HashMap<String, bool>>>` cannot be sent between threads safely
   |
   = help: within `{closure@src/lib.rs:14:23: 14:30}`, the trait `Send` is not implemented for `Rc<RefCell<HashMap<String, bool>>>`
```

`Rc` counts its owners with a plain integer. If two threads cloned or dropped an `Rc` at the same
time, that count could go wrong and the map could be freed while still in use. So `Rc` is not
`Send`. Its thread-safe twin is `Arc`, the *atomically* reference-counted pointer. Swap `Rc` for
`Arc` and try again:

```text
error[E0277]: `RefCell<HashMap<String, bool>>` cannot be shared between threads safely
  --> src/lib.rs:14:23
   |
14 |           thread::spawn(move || {
   |  _________-------------_^
...
   | |_________^ `RefCell<HashMap<String, bool>>` cannot be shared between threads safely
   |
   = help: the trait `Sync` is not implemented for `RefCell<HashMap<String, bool>>`
   = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
   = note: required for `Arc<RefCell<HashMap<String, bool>>>` to implement `Send`
```

The counting is safe now, but `RefCell` checks its borrows at runtime with a counter that isn't
thread-safe either. Two threads could both see "nobody is borrowing" and both write at once.

### `Send` and `Sync`

These two errors introduce the traits behind all of Rust's thread safety:

- **`Send`**: a value of this type can be *moved* to another thread. Almost everything is `Send`:
  `String`, `Vec`, `HashMap`, numbers. `Rc` is the classic exception.
- **`Sync`**: a value of this type can be *shared* between threads, so several threads may hold a
  `&T` to it at the same time. `RefCell` and `Cell` aren't, because their tricks for changing data
  behind a shared reference aren't safe across threads.

You never implement these by hand. The compiler works them out from what a type contains: a struct
is `Send` if all of its fields are. `thread::spawn` requires its closure to be `Send`, so the
compiler checks everything the closure captures. That's how it caught both of our attempts, without
anybody writing a special rule for `HashMap`.

A thread-safe `RefCell` does exist: `Mutex`, which we'll use in the Sync chapter. Here we'll go
another way, so the threads don't share anything at all.

### Sending the results back over a channel

Instead of letting every thread write into the map, each thread can *send its answer back* to the
function that started it. That function is then the only one that ever touches the map.
[`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/) gives you a **channel** for that.
The name stands for *multiple producer, single consumer*: many senders, one receiver.

```rust
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

/// Checks every URL with `checker`, each one on its own thread, and returns the result for each one.
pub fn check_websites(checker: WebsiteChecker, urls: &[String]) -> HashMap<String, bool> {
    let (sender, receiver) = mpsc::channel();

    for url in urls {
        let url = url.clone();
        let sender = sender.clone();
        thread::spawn(move || {
            let is_up = checker(&url);
            // Sending fails only when the receiver is gone, and then nobody wants the result.
            let _ = sender.send((url, is_up));
        });
    }

    drop(sender);
    receiver.iter().collect()
}
```

Step by step:

- `mpsc::channel()` returns two halves, a `Sender` and a `Receiver`. Rust infers what travels
  through the channel from how we use it: tuples of `(String, bool)`.
- Every thread gets its own clone of the sender. Cloning a `Sender` doesn't copy the channel. It
  gives you another handle to the same one.
- `sender.send((url, is_up))` **moves** the tuple into the channel. The `String` isn't copied or
  shared. Ownership of it simply travels from the worker thread to the receiving end.
- `send` returns a `Result`, and Rust warns you if you ignore one. It only fails when the receiver
  has been dropped. In that case there's nobody left who cares about the answer, so `let _ =`
  throws the error away on purpose.
- `receiver.iter()` hands out messages as they arrive and ends once **every** sender has been
  dropped. Each thread drops its sender when it finishes. The original `sender` belongs to this
  function, though, so we `drop` it ourselves once the loop has handed out all the clones.
- An iterator of `(key, value)` pairs can be `collect`ed straight into a `HashMap`.

All the slow work happens in parallel, and the map is filled by one thread only. The data race has
nowhere to happen. Notice that we never wait for the threads explicitly: `thread::spawn` returns a
`JoinHandle` that we ignore, but the receiving loop can't finish until every thread has sent its
answer and dropped its sender.

Forgetting the `drop(sender)` is a classic mistake. The code compiles, and then:

```text
running 1 test
test tests::checks_every_website has been running for over 60 seconds
```

The receiver keeps waiting for a message from a sender that still exists but will never send
anything. If a channel loop hangs, look for a sender that's still alive.

> **Coming from Go:** a Go channel is closed with `close(ch)`. A Rust channel closes itself when
> the last `Sender` is dropped, so ownership does the bookkeeping for you. Also notice that the
> old Go trap of every goroutine seeing the *same* loop variable can't happen here: each `move`
> closure owns its own copy of `url`.

Run the test. It passes. Now the benchmark:

```text
check_websites          time:   [25.421 ms 25.588 ms 25.882 ms]
                        change: [−98.923% −98.915% −98.906%] (p = 0.00 < 0.05)
                        Performance has improved.
```

From 2.36 seconds to about 25 milliseconds: almost a hundred times faster. Criterion remembered the
previous run and worked out the change for us.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/concurrency/v2).

## Letting threads borrow

The channel version works, but cloning every URL only to keep `thread::spawn` happy is a bit of a
shame. The URLs live in the caller's slice the whole time. The trouble is that `thread::spawn` can't
*know* our threads finish before `check_websites` returns.

That's also why the checker has to be a plain function pointer. Your teammate now wants to pass a
closure that remembers which website is known to be down.

### Write the test first

```rust
#[test]
fn accepts_a_closure_that_captures_its_environment() {
    // given
    let websites = websites();
    let down = "http://google.com";

    // when
    let got = check_websites(|url| url != down, &websites);

    // then
    let want = HashMap::from([
        ("http://google.com".to_string(), false),
        ("http://blog.gypsydave5.com".to_string(), true),
        ("waat://furhurterwe.geds".to_string(), true),
    ]);
    assert_eq!(got, want);
}
```

Both tests use the same three URLs now, so they come from a small `websites()` helper in the test
module.

### Try to run the test

```text
error[E0308]: mismatched types
  --> src/lib.rs:66:34
   |
66 |         let got = check_websites(|url| url != down, &websites);
   |                   -------------- ^^^^^^^^^^^^^^^^^ expected fn pointer, found closure
   |                   |
   |                   arguments to this function are incorrect
   |
   = note: expected fn pointer `for<'a> fn(&'a str) -> bool`
                 found closure `{closure@src/lib.rs:66:34: 66:39}`
note: closures can only be coerced to `fn` types if they do not capture any variables
  --> src/lib.rs:66:47
   |
66 |         let got = check_websites(|url| url != down, &websites);
   |                                               ^^^^ `down` captured here
```

A closure that captures nothing can stand in for a function pointer. This one captures `down`, so
it can't.

### Write enough code to make it pass

We want to accept *any* closure, so the checker becomes a generic type `F` with a trait bound
`F: Fn(&str) -> bool`. With `thread::spawn`, `F` would also have to be `Send` and `'static`, and
our closure borrows `down`, which is anything but `'static`.

[`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) solves this. It runs a
closure that may spawn threads, and it **doesn't return until all of those threads have
finished**. Because the compiler can see that guarantee, scoped threads may borrow anything that
outlives the scope: the URLs, the checker, the `down` string in the test.

```rust
use std::collections::HashMap;
use std::thread;

/// Checks every URL with `checker`, each one on its own thread, and returns the result for each one.
///
/// A URL whose check panics is reported as not up.
pub fn check_websites<F>(checker: F, urls: &[String]) -> HashMap<String, bool>
where
    F: Fn(&str) -> bool + Sync,
{
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for url in urls {
            handles.push((url, scope.spawn(|| checker(url))));
        }

        handles
            .into_iter()
            .map(|(url, handle)| (url.clone(), handle.join().unwrap_or(false)))
            .collect()
    })
}
```

- `scope.spawn(|| checker(url))` starts a thread that borrows both `checker` and the `url`. No
  `move`, no clones.
- A thread can return a value. `spawn` hands back a `ScopedJoinHandle`, and `join()` waits for the
  thread and gives you what its closure returned. So we don't need a channel any more.
- `join()` returns a `Result`, which is an `Err` if the thread panicked. We treat a check that
  blew up as "not up" with `unwrap_or(false)`, and say so in the doc comment.
- The value of the last expression in the scope closure, our `HashMap`, becomes the return value
  of `thread::scope`.

Why `+ Sync`? Every thread calls the same checker through a shared reference, `&F`. Sending a
reference to another thread is only safe if the thing it points to can be shared, which is exactly
what `Sync` means. Leave it out and the compiler tells you so:

```text
error[E0277]: `F` cannot be shared between threads safely
  --> src/lib.rs:11:44
   |
11 |             handles.push((url, scope.spawn(|| checker(url))));
   |                                      ----- ^^^^^^^^^^^^^^^ `F` cannot be shared between threads safely
   |                                      |
   |                                      required by a bound introduced by this call
   |
   = note: required for `&F` to implement `Send`
help: consider further restricting type parameter `F` with trait `Sync`
   |
 6 |     F: Fn(&str) -> bool + std::marker::Sync,
   |                         +++++++++++++++++++
```

Plain functions, and closures that only capture `Sync` things like our `&str`, are `Sync`
automatically, so both tests pass. The old test still passes the function `mock_website_checker`,
which now fits the generic `F` just as well.

### Refactor

Now that threads may borrow, it's tempting to go back to the very first idea and let them write
into one map. Scoped threads don't make that any safer, and the compiler still says no:

```text
error[E0499]: cannot borrow `results` as mutable more than once at a time
  --> src/lib.rs:12:25
   |
10 |       thread::scope(|scope| {
   |                      ----- has type `&'1 Scope<'1, '_>`
11 |           for url in urls {
12 |               scope.spawn(|| {
   |               -           ^^ `results` was mutably borrowed here in the previous iteration of the loop
   |  _____________|
   | |
13 | |                 results.insert(url.clone(), checker(url));
   | |                 ------- borrows occur due to use of `results` in closure
```

This time no lifetime is involved. It's the plain "one `&mut` at a time" rule, and it's what
protects you from the data race. Borrowing for *reading* from many threads is fine, borrowing for
*writing* from many threads is not.

Let's check that the refactor didn't cost us anything:

```text
check_websites          time:   [25.612 ms 25.908 ms 26.685 ms]
                        change: [+0.1582% +2.8545% +6.8591%] (p = 0.13 > 0.05)
                        No change in performance detected.
```

Same speed, less cloning, and a more flexible API.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/concurrency/v3).

## Wrapping up

The function's inputs and outputs never changed. We spent the whole chapter refactoring, and the
test checked after every step that we hadn't broken anything, while the benchmark showed whether we
had gained anything. A refactoring meant to make code faster has to be measured, before and after.
Otherwise you're optimising on a hunch.

### Rust

- `std::thread::spawn` runs a closure on a new OS thread. Its closure must be `'static`, so it
  usually is a `move` closure that owns everything it uses.
- `std::thread::scope` waits for all of its threads before returning, so those threads may borrow
  local data. Threads can also return values through their join handles.
- `Send` means a value may move to another thread. `Sync` means it may be shared between threads.
  The compiler works them out for every type and checks them wherever threads are started. `Rc`
  and `RefCell` are not thread-safe, `Arc` is their thread-safe counterpart for sharing.
- Channels from `std::sync::mpsc` move values from many producers to one consumer, and close
  themselves when the last `Sender` is dropped.
- The borrow checker turns data races into compile errors. The code Go would let you run, and catch
  only with `go test -race`, never compiles in Rust.

### TDD

- A benchmark is a test for speed. Write it before you optimise, so you know where you started.
- Changes that keep the behaviour, like this whole chapter, are refactorings. Lean on your tests
  while you do them, and resist the urge to optimise code that isn't working or isn't tidy yet.
