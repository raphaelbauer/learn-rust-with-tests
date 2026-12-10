# Anti-patterns

Every so often it's worth stepping back from the red-green-refactor loop and checking your habits.
This chapter collects common ways that TDD and testing go wrong, and what to do instead.

The steps of TDD are simple. Doing them well keeps testing your design skills, and that's where the
difficulty lies. A lot of what people call "TDD is hard" is really "designing software is hard",
showing up earlier than usual.

## Not doing TDD at all

You can write good software without TDD. But many of the design problems and poor test suites you
meet in real projects would have been hard to end up with if the code had been written test-first.

TDD gives you a repeatable way to break a problem down: state what you want (red), get it working
(green), then think about how to make it good (refactor). Without some process like that, work
tends to be ad hoc, and you end up holding more in your head than you need to.

## Misunderstanding the refactoring step

A scene that plays out in pairing sessions and workshops: the tests just went green, someone starts
to pull a bit of code out into a new struct, and someone else objects: "You can't add a struct
without writing a test for it first!"

That's a misunderstanding. **While the tests are green, you may change the code however you like.**
Extract functions, introduce types, split modules, rename things, add a trait. The one thing you may
not do in the refactoring step is **change or add behaviour**. If you want new behaviour, that's a
new test.

The whole point of having tests is that they give you this freedom: to try different shapes for the
code until it's easy to understand and easy to change.

## Tests that can't fail

You open a test to change it, look at it closely, and realise there's no way for it to fail. Or it
can fail, but not for the reason it claims to guard against. These "evergreen" tests are more common
than you'd think. Some Rust examples:

- a test that calls a function but asserts nothing,
- an assertion inside a closure or a loop that never runs because the collection is empty,
- an `#[tokio::test]` that spawns a task containing the assertion and never awaits it, so the test
  finishes before the task does and the assertion never runs.

Following the first step of TDD all but rules this out: **write the test and watch it fail**. If you
never saw it red, you don't know it can go red. Evergreen tests usually come from writing tests after
the code, or from writing tests to raise a coverage number rather than to protect behaviour.

## Useless assertions

You change some code, a test breaks, and this is all you get:

```text
assertion failed: got == want
```

Fine, they're different. But *how*? You have to open the test, add a `println!` and run it again.
That's what `assert!(got == want)` gives you. The same check written with `assert_eq!` shows both
values:

```text
assertion `left == right` failed
  left: "Hi Chris"
 right: "Hello, Chris"
```

The same goes for `Result`s. `assert!(result.is_ok())` throws away the one thing you need, the
error:

```text
assertion failed: result.is_ok()
```

Calling `unwrap()` in the test is shorter *and* more helpful, because the panic message includes the
error:

```text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

So `unwrap()` and `expect("…")` are perfectly fine in tests. That rule about avoiding them is for
library code. For booleans that have no better macro, add a message:
`assert!(list.is_empty(), "expected no items, got {list:?}")`.

All of this comes back to the TDD loop: when you watch the test fail, *read the message*, and if it
wouldn't help a colleague at 2am, improve it before you make the test pass.

## Asserting on irrelevant detail

```rust
// Couples the test to every field of the order, including ones it doesn't care about
assert_eq!(
    order,
    Order {
        id: 42,
        customer: "CJ".to_string(),
        lines: vec![line("socks", 2)],
        created_at: fixed_time(),
        total_cents: 1998,
    }
);

// Says what this test is actually about
assert_eq!(order.total_cents, 1998);
```

If the test is about the total, check the total. Comparing the whole struct adds noise for the reader
and ties the test to fields it has nothing to say about. Add a field to `Order` and this test stops
compiling. Change how `created_at` is set and it fails, even though totals are fine.

This usually happens when the existing design dictates the test, instead of the test describing the
behaviour you want, and when nobody looked hard at the failure message during the red step.

## Many assertions in one test

A test with many assertions is hard to read, and when it fails it stops at the first broken one,
hiding whether the others would have passed.

These tests often grow because the setup is painful: nobody wants to repeat thirty lines of setup to
check one more thing, so the new assertion gets squeezed into an existing test. The real fix is the
design problem that makes the setup painful.

A good rule of thumb is one behaviour per test. In Rust that means one `#[test]` function per
behaviour, and you can group related tests in nested modules:

```rust
#[cfg(test)]
mod tests {
    mod withdrawing {
        #[test]
        fn reduces_the_balance() { /* … */ }

        #[test]
        fn refuses_to_go_below_zero() { /* … */ }
    }
}
```

Several assertions that together describe *one* outcome are fine, like checking both the status
and the body of a response. And for slow tests, such as an acceptance test that drives a browser,
you may decide that a few extra assertions per test are worth the time saved. Make that trade
knowingly.

## Not listening to your tests

In his talk ["When TDD goes wrong"](https://www.youtube.com/watch?v=UWtEVKVPBQ0), Dave Farley
stresses that no other practice tells you about the quality of your design as quickly as TDD does.
Plenty of developers write their tests first and then ignore what those tests are telling them, and
they still end up with brittle code and a test suite they resent.

The short version: **code that's awkward to test is awkward to call.** Before anyone else calls your
code, your tests do. Notice when they're struggling.

### Huge setup, lots of test doubles

Have you seen tests with 50, 100, 200 lines of setup before anything interesting happens? That setup
is rarely the test's fault. It shows how much the code needs before it can do anything at all. Ask
why that is, and whether it has to be.

- Many test doubles in one test means the code under test has many dependencies. That's a design
  smell.
- Tests that script a long sequence of calls on their doubles mean the code talks to its
  dependencies a lot. Could that conversation be simpler?

### Leaky traits

A trait with many methods is often a sign of a leaky abstraction. Every implementer, including every
test double, has to provide all of them. See whether the collaboration could be expressed with fewer
methods. One is ideal.

### Trait pollution

The more methods a trait collects, the more it describes one particular implementation instead of
an idea. If your library makes its users program against a huge trait, every one of them has to write a stand-in with dozens of methods for their tests, many of them
`unimplemented!()` because the test never calls them.

Often it's better for a library to offer a plain struct with methods, and let its users define the
small trait *they* need. Rust allows you to implement your own trait for someone else's type, so this
costs one short `impl`:

```rust
// Your code. `kv::Client` comes from a library and has forty methods.
trait SessionStore {
    fn get(&self, key: &str) -> Option<String>;
}

impl SessionStore for kv::Client {
    fn get(&self, key: &str) -> Option<String> {
        kv::Client::get(self, key)
    }
}
```

Your code depends on `SessionStore`, your tests use a two-line fake, and the library didn't have to
guess what you'd need. As a library author, publish a trait only when it's small and focused, and
when there's a real need to swap implementations, for instance because users choose between several
backends.

### Think about which test doubles you use

- **Mocks** that verify exact calls are powerful and easy to overuse. Mocking crates such as
  [mockall](https://docs.rs/mockall) make it very easy to write
  "expect `save` to be called once with these arguments" for every collaborator. The result is a test
  that restates the implementation line by line and breaks on every refactor. Try restricting
  yourself to **stubs** (canned answers) and **fakes** (simple working implementations), written by
  hand like in the [Mocking](mocking.md) chapter. When that gets painful, it's usually telling you
  something about the design.
- **Spies** that record calls are sometimes the right tool, for example to check that an email
  really was sent. Use them for behaviour that matters, not for incidental steps.
- Martin Fowler's [Mocks Aren't Stubs](https://martinfowler.com/articles/mocksArentStubs.html)
  is a good guide if the names of the different test doubles are fuzzy.

### Consolidate dependencies

Here's the outline of a registration handler:

```rust
trait UserStore {
    fn email_exists(&self, email: &str) -> Result<bool, StoreError>;
    fn store(&self, user: &User) -> Result<(), StoreError>;
}

trait Emailer {
    fn send(&self, to: &User, subject: &str, body: &str) -> Result<(), EmailError>;
}

async fn register(
    State(deps): State<(Arc<dyn UserStore>, Arc<dyn Emailer>)>,
    Json(user): Json<User>,
) -> Response {
    // check whether the email is taken (handle errors)
    // store the user (handle errors)
    // write the confirmation email and send it (handle errors)
    // answer 201, or a suitable error
    todo!()
}
```

Only two dependencies, so it doesn't look too bad at first. Now list what the handler is responsible
for:

- decoding the request into a `User`: fine, that's an HTTP job,
- checking whether the email is taken: business logic,
- storing the user: business logic,
- writing the email: business logic,
- sending it: business logic,
- picking a status code for each outcome: fine, that's an HTTP job.

Testing this means many tests with different combinations of fake stores and fake emailers. And
think ahead: translated emails? An SMS as well? Each of those would mean editing an HTTP handler.
Why should the rule "new users get a confirmation" live in the HTTP layer at all, and why would you
build requests and parse responses just to test it?

Listen to that discomfort. Compare:

```rust
trait UserService {
    fn register(&self, user: User) -> Result<UserId, RegisterError>;
}
```

Now the handler decodes, calls `register` and maps the result to a response, and its tests need one
simple fake. The registration rules live in the service, where they can be tested without any HTTP.
The [Revisiting HTTP Handlers](http-handlers-revisited.md) chapter walks through this design.

### Waiting with `sleep`

```rust
#[test]
fn saves_the_document_in_the_background() {
    let store = Arc::new(InMemoryStore::default());

    save_in_background(store.clone(), "draft");
    thread::sleep(Duration::from_millis(100)); // hopefully done by now

    assert_eq!(store.saved(), vec!["draft"]);
}
```

This test passes on your laptop and fails now and then in CI, when the machine is busy and 100
milliseconds isn't enough. Raise the sleep and every run of the suite gets slower, and it can still
fail. A test that needs `sleep` is telling you the code offers no way to know when it's finished.

Give it one. Return the `JoinHandle` and `join` it, send a message on a channel when the work is
done, or `await` the task's handle in async code. If the code is about *time* itself (timeouts,
retries, tickers), don't wait for real time to pass: inject the clock, or use tokio's paused clock
with `#[tokio::test(start_paused = true)]` as in the
[Revisiting time with a paused clock](time-paused-clock.md) chapter.

## Breaking encapsulation for tests

Privacy matters. A small public API keeps coupling low and tells readers what they're meant to use.
So it's a bad sign when an item becomes `pub` only so a test can reach it:

```rust
/// Only public so the tests in tests/ can call it.
pub fn normalise_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}
```

Now it's part of your crate's API. Other code may start using it, and you can't change it freely any
more. Months later someone debugs a failing test and finds the function is called *only* by tests.
That's wasted time and a confusing message to every reader.

Rust gives you better options:

- Test the behaviour through the public function that uses `normalise_email`, for example
  "registering `' CJ@Example.com '` finds the existing user `cj@example.com`".
- If the helper really deserves its own tests, put them in a `#[cfg(test)] mod tests` in the same
  file. Unit tests there can see private items, so nothing has to become `pub`.
- If it's an important idea in its own right, give it a proper home: a module with a deliberate,
  documented API.

Black-box tests in `tests/` can only use the public API. That makes them a handy default for the
"how will my users call this?" view. The privilege of `mod tests` seeing private items is useful, but
don't let it lure you into testing internals that could change (the
[Why unit tests](why.md) chapter has an example of how that backfires).

## Complicated table tests

Table-driven tests are a neat way to run the same check over many inputs. Rust has no built-in
syntax for them, but a slice of structs and a loop work well. They get out of hand when every new
scenario adds another field to the struct:

```rust
struct Case {
    basket: Vec<Item>,
    discount_code: Option<&'static str>,
    is_weekend: bool,
    customer_is_vip: bool,
    stock_runs_out: bool,
    expect_error: bool,
    expected_total: u32,
}
```

By now each row needs a careful read to understand, most fields are irrelevant for most rows, and the
loop body is full of `if case.stock_runs_out { … }`. The table has become several different tests
squeezed into one.

**Don't be afraid to leave the table** and write a separate, plainly named `#[test]` for a scenario
that doesn't fit. Adding one more field takes a minute; untangling the table later takes much longer.
Rich Hickey's talk [Simple Made Easy](https://www.infoq.com/presentations/Simple-Made-Easy/) is a
good explanation of why the quick option and the simple option are often not the same.

## Summary

Most trouble with unit tests comes from two sources:

- not following the TDD steps, especially watching the test fail and reading the message, and
- poor design.

So keep learning about software design. The good news is that TDD helps you with exactly that. Its
main job is to give you **feedback on your design**, quickly and often. When a test is awkward to
write, slow, fragile or confusing, that's the design talking back. Be honest about what your tests
are telling you, and you'll keep getting better at this.
