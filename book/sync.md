# Sync

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sync)**

We want a counter that many threads can use at the same time without losing a single count.

We'll begin with a plain counter that works on one thread. Then we'll try to use it from a thousand
threads, see what the compiler thinks of that, and make it thread-safe with tools from
[`std::sync`](https://doc.rust-lang.org/std/sync/): `Mutex`, `Arc` and atomics.

## Write the test first

The API is small: a way to add one, and a way to read the current value.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incrementing_the_counter_3_times_leaves_it_at_3() {
        let mut counter = Counter::new();
        counter.inc();
        counter.inc();
        counter.inc();

        assert_eq!(counter.value(), 3);
    }
}
```

## Try to run the test

```text
error[E0433]: cannot find type `Counter` in this scope
 --> src/lib.rs:7:27
  |
7 |         let mut counter = Counter::new();
  |                           ^^^^^^^ use of undeclared type `Counter`
```

## Make it compile, then watch it fail

```rust
#[derive(Debug, Default)]
pub struct Counter {}

impl Counter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inc(&mut self) {}

    pub fn value(&self) -> usize {
        0
    }
}
```

`#[derive(Default)]` gives `Counter` a `Counter::default()` that sets every field to its default
value: zero for numbers, empty for strings and collections. `new()` simply calls it. Rust has no
special constructor syntax. `new` is a convention, and so is offering `Default` alongside it.
Clippy even warns you if a type has a `new()` without arguments but no `Default`.

`inc` takes `&mut self`, because adding one changes the counter. `value` only reads, so `&self` is
enough.

```text
thread 'tests::incrementing_the_counter_3_times_leaves_it_at_3' panicked at src/lib.rs:27:9:
assertion `left == right` failed
  left: 0
 right: 3
```

## Write enough code to make it pass

```rust
/// Counts how many times [`Counter::inc`] was called.
#[derive(Debug, Default)]
pub struct Counter {
    value: usize,
}

impl Counter {
    /// Creates a counter that starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the counter.
    pub fn inc(&mut self) {
        self.value += 1;
    }

    /// Returns the current count.
    pub fn value(&self) -> usize {
        self.value
    }
}
```

The `value` field is private, so code outside this module can't write `Counter { value: 0 }`. It
has to go through `Counter::new()`, and it can never set the count to anything it likes.

## Refactor

More counter tests are coming, so let's give the assertion a name:

```rust
#[test]
fn incrementing_the_counter_3_times_leaves_it_at_3() {
    // given
    let mut counter = Counter::new();

    // when
    counter.inc();
    counter.inc();
    counter.inc();

    // then
    assert_counter(&counter, 3);
}

#[track_caller]
fn assert_counter(got: &Counter, want: usize) {
    assert_eq!(got.value(), want);
}
```

The helper only reads the counter, so it borrows it with `&Counter`.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sync/v1).

## Using the counter from many threads

New requirement: the counter must be safe to use from many threads at the same time.

### Write the test first

A thousand threads, each adding one. Afterwards the counter must say 1000:

```rust
#[test]
fn runs_safely_concurrently() {
    // given
    let wanted_count = 1000;
    let mut counter = Counter::new();

    // when
    thread::scope(|scope| {
        for _ in 0..wanted_count {
            scope.spawn(|| counter.inc());
        }
    });

    // then
    assert_counter(&counter, wanted_count);
}
```

(with `use std::thread;` at the top of the test module.)

You met `thread::scope` in the Concurrency chapter: it doesn't return until every thread spawned
inside it has finished. So when we reach the assertion, all thousand increments have happened.

> **Coming from Go:** `thread::scope` does the job of a `sync.WaitGroup`, except you can't get the
> bookkeeping wrong. There's no `Add` or `Done` to forget, because waiting is built into the end of
> the scope.

### Try to run the test

```text
error[E0499]: cannot borrow `counter` as mutable more than once at a time
  --> src/lib.rs:53:29
   |
51 |         thread::scope(|scope| {
   |                        ----- has type `&'1 Scope<'1, '_>`
52 |             for _ in 0..wanted_count {
53 |                 scope.spawn(|| counter.inc());
   |                 ------------^^---------------
   |                 |           |  |
   |                 |           |  borrows occur due to use of `counter` in closure
   |                 |           `counter` was mutably borrowed here in the previous iteration of the loop
   |                 argument requires that `counter` is borrowed for `'1`
```

`inc` takes `&mut self`, and a `&mut` is an *exclusive* borrow: while one thread has it, nobody else
may touch the counter. A thousand threads can't all have exclusive access at once, so the compiler
refuses.

It's worth knowing what it saved us from. `self.value += 1` looks like one step, but the processor
does three: read the value, add one, write it back. Two threads can interleave those steps like
this:

```text
thread 1: reads 41
thread 2: reads 41
thread 1: writes 42
thread 2: writes 42
```

Two increments went in and the counter moved by one. The other one was silently lost. The Go
version of this test compiles, runs, and fails with something like `got 939, want 1000`, and the
number is different every run. In Rust, the same mistake is a compile error.

### Write enough code to make it pass

For many threads to call `inc` at the same time, it has to take a *shared* reference, `&self`. But
then how does it change anything?

Rust has a name for this: **interior mutability**. Some types let you change what's inside them
through a shared reference because they check access themselves while the program runs. You've met
`RefCell` in the Mocking chapter, which does that for a single thread and, as the Concurrency
chapter showed, isn't `Sync`. Its thread-safe counterpart is
[`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), short for *mutual exclusion*: a
lock that only one thread can hold at a time.

```rust
use std::sync::{Mutex, PoisonError};

/// Counts how many times [`Counter::inc`] was called. Safe to share between threads.
#[derive(Debug, Default)]
pub struct Counter {
    value: Mutex<usize>,
}

impl Counter {
    /// Creates a counter that starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the counter.
    pub fn inc(&self) {
        let mut value = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        *value += 1;
    }

    /// Returns the current count.
    pub fn value(&self) -> usize {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
```

There's a lot packed into those few lines:

- `Mutex<usize>` **contains** the number. The only way to get at it is through `lock()`, so you
  can't forget to lock.
- `lock()` waits until no other thread holds the lock, and then gives you a **guard**. The guard
  behaves like a `&mut usize`, so `*value += 1` changes the number inside.
- The lock is released when the guard is dropped. In `inc` that's at the closing brace. In `value`
  the guard is a temporary that is dropped at the end of the statement, right after we copied the
  number out.
- `lock()` returns a `Result`. It's an `Err` if another thread **panicked while holding the lock**,
  which is called *poisoning*: the mutex warns you that the data may be half-updated.
  `unwrap_or_else(PoisonError::into_inner)` says "I'll take the data anyway". That's safe here
  because a `usize` can't be left half-incremented. For data with rules that must always hold
  together, you'd think harder about what to do.
- `Mutex<usize>` implements `Default` (an unlocked mutex around a zero), so `#[derive(Default)]`
  and `new()` keep working unchanged.

> **Coming from Go:** a Go `sync.Mutex` sits *next to* the data it protects, and it's up to you to
> call `Lock` before touching the data and `Unlock` after, usually with `defer`. A Rust `Mutex<T>`
> wraps the data, and unlocking is done by the guard's `Drop`. Go code sometimes embeds the mutex
> in the struct, which accidentally makes `Lock` and `Unlock` part of the type's public API. Rust
> has no embedding, and our `value` field is private, so nobody outside can touch the lock.

Run the tests. They pass, but the compiler has a remark:

```text
warning: variable does not need to be mutable
  --> src/lib.rs:36:13
   |
36 |         let mut counter = Counter::new();
   |             ----^^^^^^^
   |             |
   |             help: remove this `mut`
```

`inc` no longer needs `&mut self`, so the counter no longer needs to be declared `mut`. Remove
the `mut` in both tests. That's a nice sign: the type now says, right in its signatures, that it
can be shared.

### Threads that own the counter

`thread::scope` works because all the threads end before the scope does. Sometimes threads have to
outlive the function that starts them, like a background worker that keeps a counter of requests.
Then you use `thread::spawn`, and the counter needs to be handed to every thread.

### Write the test first

```rust
#[test]
fn can_be_shared_with_threads_that_own_it() {
    // given
    let wanted_count = 1000;
    let counter = Counter::new();

    // when
    let mut handles = Vec::new();
    for _ in 0..wanted_count {
        handles.push(thread::spawn(|| counter.inc()));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    // then
    assert_counter(&counter, wanted_count);
}
```

`thread::spawn` returns a `JoinHandle`, and `join()` waits for that thread to finish. We collect
the handles and join them all before checking the count. `unwrap()` turns a thread that panicked
into a failing test, which is what we want.

### Try to run the test

```text
error[E0373]: closure may outlive the current function, but it borrows `counter`, which is owned by the current function
  --> src/lib.rs:73:40
   |
73 |             handles.push(thread::spawn(|| counter.inc()));
   |                                        ^^ ------- `counter` is borrowed here
   |                                        |
   |                                        may outlive borrowed value `counter`
   |
help: to force the closure to take ownership of `counter` (and any other referenced variables), use the `move` keyword
```

As in the Concurrency chapter, a spawned thread mustn't borrow from the function that started it.
Following the advice and adding `move` gives:

```text
error[E0382]: borrow of moved value: `counter`
  --> src/lib.rs:80:24
   |
68 |         let counter = Counter::new();
   |             ------- move occurs because `counter` has type `Counter`, which does not implement the `Copy` trait
...
72 |         for _ in 0..wanted_count {
   |         ------------------------ inside of this loop
73 |             handles.push(thread::spawn(move || counter.inc()));
   |                                        ------- value moved into closure here, in previous iteration of loop
...
80 |         assert_counter(&counter, wanted_count);
   |                        ^^^^^^^^ value borrowed here after move
   |
note: if `Counter` implemented `Clone`, you could clone the value
```

This error is more interesting than it looks. Go has a well-known trap here: a struct with a mutex
inside gets *copied* without anyone noticing, for example when it's passed by value to a function,
and from then on two copies of the "same" counter each have their own lock. `go vet` warns about
it.

In Rust, that can't happen silently. Passing a `Counter` by value **moves** it, and the compiler
makes sure nobody uses the old place afterwards. A copy only happens if the type is `Copy` or you
call `.clone()` yourself, and `Counter` is neither. That's why the note says "*if* `Counter`
implemented `Clone`". And even cloning wouldn't help, because we'd get a thousand separate counters.
Moves are safe for a mutex, too: a value can only be moved while nothing borrows it, and a thread
holding the lock is borrowing it, so a locked mutex can never be moved away.

### Write enough code to make it pass

What we need is one counter with many owners. That's
[`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html), the *atomically reference-counted*
pointer you saw at the end of the Concurrency chapter:

```rust
#[test]
fn can_be_shared_with_threads_that_own_it() {
    // given
    let wanted_count = 1000;
    let counter = Arc::new(Counter::new());

    // when
    let mut handles = Vec::new();
    for _ in 0..wanted_count {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || counter.inc()));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    // then
    assert_counter(&counter, wanted_count);
}
```

- `Arc::new` puts the counter on the heap together with a count of how many `Arc`s point to it.
- `Arc::clone(&counter)` doesn't clone the counter. It makes another pointer to the same counter
  and bumps the count, which is cheap. Each thread moves its own `Arc` into its closure.
- When the last `Arc` is dropped, the counter is dropped too.
- An `Arc<Counter>` can be used like a `&Counter`. `counter.inc()` works through it, and
  `&counter` turns into a `&Counter` for `assert_counter` automatically.

`Arc` hands out shared access only: you get a `&Counter` from it, never a `&mut Counter`. So
this works only because `inc` takes `&self`. Sharing comes from `Arc` and safe mutation from `Mutex`, and you'll see the two
together a lot.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sync/v2).

## An alternative: atomics

A `Mutex` can guard any amount of data, but our counter is a single number. For single numbers and
flags, the processor has special instructions that read, change and write a value as **one
indivisible step**. Rust exposes them as the types in
[`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/):

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts how many times [`Counter::inc`] was called. Safe to share between threads.
#[derive(Debug, Default)]
pub struct Counter {
    value: AtomicUsize,
}

impl Counter {
    /// Creates a counter that starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the counter.
    pub fn inc(&self) {
        self.value.fetch_add(1, Ordering::Relaxed);
    }

    /// Returns the current count.
    pub fn value(&self) -> usize {
        self.value.load(Ordering::Relaxed)
    }
}
```

No lock, no guard, no poisoning. The tests didn't change at all, and they all pass. That's what
tests are for: we swapped the whole implementation and know straight away that the behaviour is
the same.

The `Ordering` argument controls how this operation is ordered relative to *other* memory
operations around it. A counter that nothing else depends on only needs each increment to be
atomic, which is exactly what `Relaxed` promises. When you use atomics to coordinate other data
between threads, you need stronger orderings, and a `Mutex` is usually the easier choice there.

Atomics have their own trap, and it's a good one to see once. Say you wrote `inc` as a load
followed by a store:

```rust
pub fn inc(&self) {
    let current = self.value.load(Ordering::Relaxed);
    self.value.store(current + 1, Ordering::Relaxed);
}
```

This compiles, since each operation on its own is perfectly safe. But run the tests a few times:

```text
thread 'tests::runs_safely_concurrently' panicked at src/lib.rs:62:9:
assertion `left == right` failed
  left: 997
 right: 1000
```

It's the read, add, write problem from before, back again. Rust guarantees that you can't have a
**data race**, two threads touching memory without synchronisation. It can't guarantee that your
*logic* has no **race condition**: two correct steps that need to happen together, done separately.
`fetch_add` does the read, the add and the write in one step, so nothing can get in between.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/sync/v3).

## Mutex, atomic or channel?

You now have three ways to coordinate threads. A rough guide:

- **Atomics** for a single number or flag that's shared: counters, "stop now" switches,
  statistics.
- **A `Mutex`** for shared state that's bigger than one value, or where several values must change
  together, such as a map, a list, or a balance and its transaction log. Keep the lock held for as
  short a time as possible.
- **A channel** when data *moves* from one thread to another: work handed to a pool of workers,
  results sent back, the stages of a pipeline. If you catch yourself sharing a value only so that
  one thread can pass something to another, a channel probably says it better.

Don't reach for threads and channels just because they're fun. A `Mutex` around some data is
often the simplest correct answer, and simple is good.

## Wrapping up

### Rust

- `&mut` means exclusive access, so the compiler won't let several threads call a `&mut self`
  method at once. Lost updates become compile errors instead of numbers that are wrong now and then.
- **Interior mutability** lets `&self` methods change data safely. `Mutex<T>` does it across
  threads: it owns the data, `lock()` hands out a guard, and dropping the guard unlocks.
- `thread::scope` waits for its threads, like a `WaitGroup`, and lets them borrow. When threads must
  own shared data, wrap it in `Arc`.
- Values are moved, never silently copied, so Go's "copied mutex" bug has no Rust equivalent.
- Atomics like `AtomicUsize` are the lightweight option for single values. Use one atomic operation
  such as `fetch_add`, not a load followed by a store.
- Rust prevents data races. Race conditions in your logic are still yours to avoid, and tests help
  catch them.

### TDD

- We wrote a test for the requirement, "safe to use concurrently", before changing any code, and
  this time the compiler failed it before it could even run.
- The same three tests checked three different implementations: plain field, `Mutex`, atomic.
  Good tests describe what the code does, not how it does it.
