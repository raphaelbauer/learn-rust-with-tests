# Why unit tests and how to make them work for you

This chapter has no code to type in. It's the argument behind the rest of the book: why we bother
with tests at all, and why some test suites make change easy while others make it miserable.

## Software is meant to change

The big promise of software is in its name. Hardware is fixed once it leaves the factory. Software
can be changed after it has shipped, again and again, as the business around it learns and moves.
A good engineering team should be able to keep a system useful for years by changing it.

Reality often looks different. Plenty of projects fail outright. Others work for a while, then slow
down until every change takes weeks and breaks something unexpected. Eventually someone calls the
system "legacy" and proposes a rewrite, and a good share of rewrites end up in the same place.

How can software fail, if it can always be changed? It fails when changing it becomes too slow, too
risky or too expensive. The code is still there, still running. It has just stopped being *soft*.

## Rust helps, but it can't do this for you

Rust gives you a lot that makes long-lived code easier to keep in shape:

- The compiler catches whole families of mistakes before anything runs: type mix-ups, missing error
  handling (a `Result` you ignore earns a warning), `match` expressions that forget a case, data
  races between threads, use of freed memory.
- Changing code with the compiler's help is a real thing. Change a function's signature and the
  compiler lists every place that needs updating.
- Testing, formatting, linting and documentation are built into the standard tools: `cargo test`,
  `cargo fmt`, `cargo clippy`, `cargo doc`.
- Rust's stability promise and editions mean code you write today keeps compiling on future
  compilers. You aren't forced into big upgrade projects.

That's all valuable, and none of it is enough. The compiler can prove that your program is
*consistent*. It can't prove that it does what the business needs. A perfectly typed program can
charge the wrong price, ship to the wrong address or round money the wrong way. You can build a
tangled, frightening system in any language, Rust included. So it's worth looking at lessons about
software that hold no matter which language you use.

## Two laws from the 1970s

In the 1970s the computer scientist Meir "Manny" Lehman studied how large programs develop over
their lifetime. He described what he saw as
[laws of software evolution](https://en.wikipedia.org/wiki/Lehman%27s_laws_of_software_evolution).
Two of them matter here.

### Continuing change

A program that's used in the real world has to keep being adapted, or it becomes less and less
useful.

That sounds obvious, yet many teams are organised as if it weren't true. A project is "delivered"
on a date, the team moves on, and someone else inherits code they didn't write. Frameworks get
picked for how fast they make the *first* release, with little thought about the tenth. And however
good you are, you can't know today what the system will need next year. Some of today's carefully
designed code will simply stop being relevant as the business changes.

### Increasing complexity

As a program changes, it gets more complex, unless someone puts work into keeping it simple.

Adding feature after feature and hoping the system copes doesn't work. Complexity piles up on its
own. Keeping it under control is a job, and it has to be done continually, as your understanding of
the problem improves.

## Refactoring

Many things help keep software changeable: teams that are trusted to make decisions, clear code,
good communication, sensible architecture, being able to see what the system does in production,
cheap deployments, automated tests and fast feedback. This chapter focuses on one of them:
**refactoring**.

The word gets used for almost any code change. Martin Fowler has
[pointed out](https://martinfowler.com/bliki/RefactoringMalapropism.html) that if someone says the
system will be broken for a few days because they're refactoring, whatever they're doing isn't
refactoring. So what is it?

### Factoring, the maths version

In school algebra you learned to factor expressions. Take

`6a + 9b`

Both terms share a factor of 3, so you can rewrite it as

`3(2a + 3b)`

The two expressions are equal for every possible `a` and `b`. Nothing about the *meaning* changed.
But the second form shows you something the first one hid: the result is always a multiple of 3. It's
easier to reason about.

Refactoring code is the same move. You rewrite code into a shape that's easier to understand and
that fits what you now know about the problem, **without changing what it does**.

### A small example

Here's a function that says how many days a delivery takes, per country:

```rust
pub fn delivery_days(country: &str) -> u32 {
    if country == "DE" {
        return 1;
    }
    if country == "FR" {
        return 2;
    }
    if country == "IT" {
        return 3;
    }
    // …imagine thirty more countries
    7
}
```

Thirty more `if`s would be hard to read and easy to get wrong. One way to restructure it is to keep
the data in a table:

```rust
const DELIVERY_DAYS: &[(&str, u32)] = &[("DE", 1), ("FR", 2), ("IT", 3)];
const ELSEWHERE: u32 = 7;

pub fn delivery_days(country: &str) -> u32 {
    DELIVERY_DAYS
        .iter()
        .find(|(code, _)| *code == country)
        .map_or(ELSEWHERE, |(_, days)| *days)
}
```

Whether a table, a `match` or a `HashMap` is the best shape doesn't matter here. What matters is
that every country still gets exactly the same answer as before. While refactoring you're free to
add functions, types, traits, modules, whatever helps. There's one rule: the behaviour stays the
same.

### Why behaviour must not change

If you change behaviour while you're restructuring, you're doing two jobs at once, and you can't
tell which one caused the test that just went red. We split programs into modules and functions
because a head can only hold so much. The same goes for changes. Many refactoring efforts fail
because someone tried to restructure and add features in one big move.

With the algebra, you checked your work by hand. How do you check that a change to a real system
didn't alter its behaviour? Clicking through the application after every change might work for a
tiny project. For anything bigger, it's slow, boring and unreliable, and so it doesn't happen.

**To refactor safely, you need unit tests.** They give you:

- confidence that reshaping code hasn't changed what it does,
- documentation of how the code is supposed to behave, which can't go out of date because it runs,
- feedback in seconds instead of the hours a manual check takes.

### What that looks like

A test for `delivery_days` might be:

```rust
#[test]
fn germany_gets_next_day_delivery() {
    assert_eq!(delivery_days("DE"), 1);
}
```

Run `cargo test` and you know at once whether your refactoring changed this behaviour. Better
still, learn your editor's shortcut for running tests (rust-analyzer adds a "Run Test" button above
each one), or run just the tests you're working on with a name filter: `cargo test delivery`.

Then get into a rhythm:

1. Make a small change.
2. Run the tests.
3. Repeat.

In Rust, compiling is part of that loop, so keep it short. Small crates and modules compile faster,
and `cargo test` only rebuilds what changed. When the important behaviour of a project is covered by
tests that finish in a second or two, you can make bold changes calmly. That's how you push back
against the growing complexity Lehman described.

The compiler and the tests make a good team here. The compiler checks that the pieces still fit
together. The tests check that they still do the right thing.

## Why do some teams dislike their tests?

So far, so good: tests make refactoring safe. Yet you'll also meet developers who say the opposite:
that their tests make refactoring *harder*.

Ask yourself how often you have to change tests when you refactor. Some teams have high coverage and
are still afraid to restructure anything, because every small change breaks dozens of tests that
then need fixing. That's the reverse of what tests are supposed to do.

### An example: a clock

Say we have a `Clock` that keeps the time of day, can move forward a number of minutes and displays
itself as `"14:30"`. The first version stores hours and minutes separately:

```rust
pub struct Clock {
    hours: u32,
    minutes: u32,
}
```

Rust lets a unit test see private fields, because the test module lives inside the module it tests.
So it's easy to write a test like this:

```rust
#[test]
fn adding_minutes_rolls_over_the_hour() {
    let clock = Clock::new(13, 50).add_minutes(40);

    assert_eq!(clock.hours, 14);
    assert_eq!(clock.minutes, 30);
}
```

It passes, and coverage looks great. A few months later, a colleague notices that wrapping around
midnight would be much simpler if the clock stored a single number, `minutes_since_midnight`. She
makes the change. The clock still shows `"14:30"` for that example, and every caller still works.
But the tests no longer compile:

```text
error[E0609]: no field `hours` on type `Clock`
  --> src/lib.rs:37:26
   |
37 |         assert_eq!(clock.hours, 14);
   |                          ^^^^^ unknown field
   |
   = note: available field is: `minutes_since_midnight`
```

Did she break anything? No. How the clock stores the time was never important. The tests treated
an implementation detail as if it were the behaviour, and now she has to work out which failures
matter (none) and rewrite tests that never protected anything a user cares about.

The same test written against the public API survives the change untouched:

```rust
assert_eq!(clock.to_string(), "14:30");
```

## Test behaviour, not implementation details

When people complain about unit tests, the tests are often at the wrong level. They check
internals, spy on every collaborator and mock everything in sight. Chasing a coverage number makes
this worse, because a test that pokes at a private helper raises coverage as much as one that checks
something useful.

Should we only test from the outside, then, with end-to-end tests of the running system? Those tests
are worth having for the most important user journeys. But they're slow to run and expensive to
write, and when one fails, it rarely tells you where the problem is. They're a poor fit for the
"change, run, repeat" loop that refactoring needs.

So what *is* the right level?

## Good unit tests are a design problem

Forget about tests for a moment. In a healthy system, you want self-contained pieces built around
concepts from the domain, each with a small, clear public API. Inside, a piece can be as
complicated as it needs to be: dozens of private functions and types working together. Outside, it
offers a handful of operations that are easy to understand and hard to misuse.

Picture a banking application with an `accounts` module. From the outside you can open an account,
deposit, withdraw and ask for the balance. How it stores transactions, applies fees or rounds
amounts is its own business. Rust supports this style directly: everything is private until you
write `pub`, so a module's public surface is a decision you make on purpose.

Aim your unit tests at that public surface. A `pub fn` exists because some other code calls it, so a
test that calls it the same way is checking a promise somebody depends on. The private helpers behind
it are yours to split, merge or delete. Tests that never mention them won't need to change when you do.

### Is that still a unit test?

**Yes.** A unit test tests a unit, and a unit was never defined as "one function" or "one struct".
It's a piece of behaviour with a clear boundary. It might be a single function, or a module with
ten types behind one public struct.

If you want the compiler to keep you honest, put such tests in the crate's `tests/` folder. Code
there can only use what the crate makes `pub`, so it can't reach into internals by accident. Tests
in `mod tests` can see private items, which is handy for genuinely tricky internal logic, but
reaching for private fields should be a decision, not a habit.

## How it all fits together

We've looked at three things: refactoring, unit tests and the design of units. They support each
other.

**Refactoring**

- tells you about your tests. If you have to check things by hand after a change, tests are
  missing. If tests fail although behaviour didn't change, they're testing at the wrong level, or
  they have no value and can be deleted.
- keeps the complexity inside and between units under control.

**Unit tests**

- are the safety net that makes refactoring possible.
- describe and verify how each unit behaves.

**Well-designed units**

- are easy to write meaningful tests for.
- are easy to refactor.

Is there a way of working that leads you there, step by step, instead of hoping for it?

## Why test-driven development

One reaction to "software must keep changing" is to try to design for every future need up front:
months of specifications, layers of abstraction for requirements nobody has yet, and a system that's
complicated long before it's useful. That approach has a long history of failure, and it hasn't
died out.

The alternative is to work iteratively: build something small, learn from it, and grow it, so you get
feedback early and often on both the design and on what users actually need. TDD builds that
feedback into every few minutes of work:

1. Write a small test for a small piece of behaviour.
2. Run it and watch it fail with a clear message (red).
3. Write the least code that makes it pass (green).
4. Improve the design while the tests protect you (refactor).
5. Go again.

With practice the loop becomes quick and natural. You get used to being green most of the time,
and a long stretch of red starts to feel wrong, which is a useful signal that you've taken too big a
bite. Tests written first are written against the API you *want* to use, so they test behaviour from
the start, and they push you towards units with clean boundaries. That's exactly the kind of test
suite that makes refactoring easy instead of painful.

## Wrapping up

- The value of software is that it can change. Most systems will need changes nobody can predict,
  so don't try to design for every future. Make change cheap instead.
- Keeping software changeable means refactoring all the time. Without it, complexity wins.
- Refactoring needs fast, trustworthy tests. In Rust, the compiler checks that the code is
  consistent, and the tests check that it still does the right thing.
- Tests that pin down implementation details get in the way of refactoring. Test the behaviour of
  well-designed units through their public APIs.
- TDD gets you there in small, safe steps, with your tests acting as the first user of every design
  decision.
