# Iteration

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/iteration)**

Programs spend most of their time doing things over and over. In this chapter we write a function
that repeats a character, which gives us a reason to learn Rust's `for` loop and mutable variables.
Then we'll measure how fast the function is with a **benchmark**, and make it a little faster.

## Write the test first

Make a new library crate with `cargo new --lib iteration`, clear out `src/lib.rs`, and write:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_a_character() {
        let repeated = repeat('a');
        let expected = "aaaaa";

        assert_eq!(repeated, expected);
    }
}
```

Look closely at the quotes. `'a'` in single quotes is a `char`, a single character. `"aaaaa"` in double
quotes is a string literal, a `&str`, like the ones you used in Hello World.

## Try to run the test

```text
error[E0425]: cannot find function `repeat` in this scope
 --> src/lib.rs:7:24
  |
7 |         let repeated = repeat('a');
  |                        ^^^^^^ not found in this scope
  |
help: consider importing one of these functions
  |
3 +     use std::array::repeat;
  |
3 +     use std::io::repeat;
  |
3 +     use std::iter::repeat;
  |
3 +     use core::array::repeat;
  |
  = and 1 other candidate
```

As expected, there's no `repeat` yet. The compiler noticed that the standard library has several
functions with that name and offers to import one. None of them is what we want, so we'll write our
own.

## Make it compile, then watch it fail

```rust
pub fn repeat(character: char) -> String {
    String::new()
}
```

`String::new()` creates an empty `String`. We return an owned `String` because the function builds new
text, the same rule of thumb as in Hello World.

Why does the parameter take a `char` and not a `&str`? The function's job is to repeat *one
character*, and a `char` says so in the type: nobody can pass `"hello"` by accident. A Rust `char` is
any single Unicode character, so `'é'` and `'🦀'` work just as well as `'a'`.

> **Coming from Go:** Go has no separate character type in everyday use, so the Go version of this
> function takes a `string`. Rust's `char` is closest to Go's `rune`: one Unicode code point.

```text
warning: unused variable: `character`
 --> src/lib.rs:1:15
  |
1 | pub fn repeat(character: char) -> String {
  |               ^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_character`

running 1 test
test tests::repeats_a_character ... FAILED

---- tests::repeats_a_character stdout ----

thread 'tests::repeats_a_character' panicked at src/lib.rs:14:9:
assertion `left == right` failed
  left: ""
 right: "aaaaa"
```

A clean failure, and a target to aim for.

## Write enough code to make it pass

Here's a first go: start with an empty string and add the character to it five times.

```rust
pub fn repeat(character: char) -> String {
    let repeated = String::new();
    for _ in 0..5 {
        repeated.push(character);
    }
    repeated
}
```

```text
error[E0596]: cannot borrow `repeated` as mutable, as it is not declared as mutable
 --> src/lib.rs:4:9
  |
4 |         repeated.push(character);
  |         ^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut repeated = String::new();
  |         +++
```

In Rust, **variables are immutable by default**. Once `repeated` has a value, nobody may change it,
unless you said up front that you intend to. `push` changes the string, so the compiler stops us.
The fix is exactly what the `help:` shows: add `mut`.

```rust
pub fn repeat(character: char) -> String {
    let mut repeated = String::new();
    for _ in 0..5 {
        repeated.push(character);
    }
    repeated
}
```

```text
running 1 test
test tests::repeats_a_character ... ok
```

Immutable-by-default may feel strict at first, but it pays off. When you read `let x = …`, you know
`x` keeps that value for the rest of the function. When you read `let mut`, you know to watch out for
changes. Only reach for `mut` when you need it.

Now the loop itself:

- `0..5` is a **range**: the numbers 0, 1, 2, 3 and 4. The start is included and the end is not.
  If you want the end included too, write `0..=5`.
- `for x in something` runs the body once for each item that `something` produces. We don't care
  about the number itself, so instead of naming it we write `_`, which means "I'm ignoring this".
  (Name it `i` and you'll get an "unused variable" warning.)
- There are no parentheses around the loop header, and the braces are required.
- `push` appends a single `char` to a `String`. Its sibling `push_str` appends a whole `&str`, and
  `repeated += "abc"` is a shorthand for `push_str`.

Rust also has `while condition { … }` and `loop { … }` (which runs until you `break`), but `for` is
the one you'll use most. In the next chapter it will walk through collections too.

> **Coming from Go:** where Go uses one keyword, `for`, in several shapes, Rust has `for`, `while` and
> `loop`. There's no C-style `for i := 0; i < 5; i++`. A range does that job.

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/iteration/v1).

## Refactor

The `5` is a magic number. Give it a name:

```rust
const REPEAT_COUNT: usize = 5;

pub fn repeat(character: char) -> String {
    let mut repeated = String::new();
    for _ in 0..REPEAT_COUNT {
        repeated.push(character);
    }
    repeated
}
```

The type is `usize`, the integer type Rust uses for counts and sizes. You'll see why it's the natural
choice in a moment.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/iteration/v2).

## Benchmarking

How fast is `repeat`? Instead of guessing, let's measure it with a **benchmark**: a piece of code that
runs a function many times and reports how long each run takes.

Rust has a built-in `#[bench]` attribute, but it's still unstable, and on the stable compiler you get
this:

```text
error[E0658]: use of unstable library feature `test`: `bench` is a part of custom test frameworks which are unstable
  --> src/lib.rs:29:7
   |
29 |     #[bench]
   |       ^^^^^
```

You'd need the nightly toolchain to use it. Instead, the Rust community uses
[criterion](https://docs.rs/criterion), a benchmarking library that works on stable Rust and does
careful statistics for you. It's our first external crate.

### Setting up criterion

Benchmarks only matter during development, so criterion is a **dev-dependency**: it's used for
tests, examples and benchmarks, but it never ends up in your library. Add it to `Cargo.toml` along with
a `[[bench]]` section:

```toml
[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "repeat"
harness = false
```

> In this book's repository, every crate takes its versions from the workspace, so the
> line reads `criterion = { workspace = true }`. In your own project, write the version as shown.

`[[bench]]` declares a benchmark target called `repeat`, which Cargo looks for in `benches/repeat.rs`.
Normally Cargo wraps tests and benchmarks in the built-in **test harness**, the code that finds your
`#[test]` functions and prints the `running 1 test` summary. `harness = false` switches that off,
because criterion brings its own.

Now create `benches/repeat.rs`:

```rust
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use iteration::repeat;

fn bench_repeat(c: &mut Criterion) {
    c.bench_function("repeat", |b| b.iter(|| repeat(black_box('a'))));
}

criterion_group!(benches, bench_repeat);
criterion_main!(benches);
```

There's a lot packed into a few lines:

- Files in `benches/` are compiled as separate crates that use your library from the outside, just
  like doc tests. That's why we import `iteration::repeat` (`iteration_v2::repeat` in the repository)
  and why `repeat` has to be `pub`.
- `|b| …` is a **closure**, an anonymous function written inline. `bench_function` gives our closure
  a `Bencher` called `b`, and `b.iter` takes another closure, `|| repeat(…)`, holding the code to
  measure. Criterion decides how many times to call it, so you don't have to.
- `black_box` hides a value from the optimizer. Without it, the compiler could notice that
  `repeat('a')` always gives the same result and work it out once, ahead of time. Then you'd be
  timing nothing at all.
- `criterion_group!` and `criterion_main!` are macros that write the `main` function for us, the one
  the test harness would normally provide.

Run it:

```sh
cargo bench
```

```text
     Running unittests src/lib.rs

running 1 test
test tests::repeats_a_character ... ignored

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running benches/repeat.rs
Benchmarking repeat
Benchmarking repeat: Warming up for 3.0000 s
Benchmarking repeat: Collecting 100 samples in estimated 5.0000 s (310M iterations)
Benchmarking repeat: Analyzing
repeat                  time:   [15.907 ns 15.985 ns 16.074 ns]
Found 4 outliers among 100 measurements (4.00%)
  3 (3.00%) high mild
  1 (1.00%) high severe
```

How to read this:

- `cargo bench` builds with optimizations on (the `bench` profile), because timing a debug build
  tells you little about the real thing. Your unit tests are listed as `ignored`, since a benchmark
  run doesn't run them.
- Criterion warms up for three seconds, then collects 100 samples, calling `repeat` 310 million times
  in total.
- `time: [15.907 ns 15.985 ns 16.074 ns]` is the result: each call takes about **16 nanoseconds** on
  my machine. The middle number is the best estimate, and the outer two give the range it's very
  likely to fall in.
- Outliers are samples that took unusually long, usually because something else on the computer
  needed the CPU for a moment. A few are normal.

Your numbers will differ, since they depend on your hardware. Criterion also writes an HTML report
with charts to `target/criterion/report/index.html`.

> **Coming from Go:** a criterion benchmark plays the role of `func BenchmarkX(b *testing.B)`, and
> `b.iter(|| …)` the role of the `for b.Loop()` loop. Criterion doesn't count memory allocations the way
> `-benchmem` does, so for that you'd need a separate tool.

## Making it faster

A `String` keeps its text in a buffer on the heap, and `String::new()` starts without one. So the
first `push` takes a slow path: work out a size, ask the allocator for memory, then write. Each time
the buffer fills up, `push` allocates a bigger one and copies the text over. With five ASCII
characters that only happens once, but a long string grows again and again.

We know the final size before the loop starts, so we can reserve it up front with
`String::with_capacity`. Then every `push` just writes into memory that's already there:

```rust
const REPEAT_COUNT: usize = 5;

pub fn repeat(character: char) -> String {
    let mut repeated = String::with_capacity(REPEAT_COUNT * character.len_utf8());
    for _ in 0..REPEAT_COUNT {
        repeated.push(character);
    }
    repeated
}
```

The capacity is counted in **bytes**, not characters. Rust strings are UTF-8, where `'a'` takes one
byte, `'é'` two and `'🦀'` four. `len_utf8` tells us how many bytes our character needs. This is also
where `usize` pays off: `with_capacity` expects a `usize`, and `len_utf8` returns one, so
`REPEAT_COUNT` fits in without any conversion.

Capacity only affects speed, never the result. If we reserved too little, the `String` would simply
grow as before. The test still passes, so let's see whether we gained anything:

```text
     Running benches/repeat.rs
Benchmarking repeat
Benchmarking repeat: Warming up for 3.0000 s
Benchmarking repeat: Collecting 100 samples in estimated 5.0000 s (349M iterations)
Benchmarking repeat: Analyzing
repeat                  time:   [14.447 ns 14.535 ns 14.620 ns]
                        change: [−12.420% −11.609% −10.815%] (p = 0.00 < 0.05)
                        Performance has improved.
```

Criterion compares each run with the previous one. The new version is about 11% faster, and
`p = 0.00 < 0.05` says the difference is very unlikely to be noise. It reports regressions the same
way, so a benchmark also guards against slowing your code down by accident.

Shaving under two nanoseconds off a call won't change anyone's life, and that's a lesson too:
**measure before you optimize**, and keep an optimization only if the numbers justify the extra code.
Here it's one line, so it stays.

> **Coming from Go:** Go strings can't be changed, so adding to one copies the whole thing, and you reach
> for `strings.Builder` to avoid that. A Rust `String` is already a growable buffer that you own,
> so `push` appends in place. `String::with_capacity` corresponds to calling `Grow` on a builder.

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/iteration/v3).

## Practice exercises

- Five is a strange thing to hard-code. Let callers choose the count: drive out a
  `repeat('a', 7)` signature with a failing test first, then update the code, capacity included.
- Write a doc test for `repeat`, as you did for `add` in the previous chapter.
- Browse the docs for [`str`](https://doc.rust-lang.org/std/primitive.str.html),
  [`String`](https://doc.rust-lang.org/std/string/struct.String.html) and
  [`char`](https://doc.rust-lang.org/std/primitive.char.html). You'll find
  [`str::repeat`](https://doc.rust-lang.org/std/primitive.str.html#method.repeat), which does our whole
  job: `"a".repeat(5)`. Rewrite `repeat` with it (`character.to_string().repeat(count)`) and
  benchmark it against your loop. Then pick a few more functions, such as `contains`, `replace`,
  `to_uppercase` or `split_whitespace`, and write tests to learn how they behave. Every function you
  know from the standard library is one you won't have to write yourself.

## Wrapping up

### Rust

- Variables are **immutable by default**. `let mut` marks the ones you intend to change.
- `for _ in 0..5` loops over a **range**. `0..5` leaves out the end, and `0..=5` includes it.
  `_` ignores a value you don't need.
- `char` is one Unicode character in single quotes. `String::push` adds a `char`, and `push_str` adds
  a `&str`.
- `String::with_capacity` reserves room up front. Capacity is counted in bytes, because strings are UTF-8.
- `usize` is the type for counts and sizes.
- **Benchmarks** use the criterion crate: a dev-dependency, a file in `benches/`, a `[[bench]]`
  section with `harness = false`, and `cargo bench` to run it. `black_box` keeps the optimizer from
  skipping the work.

### TDD

- More practice: the compiler and the test tell you what to do next, one small step at a time.
- Tests tell you the code is *right*, and benchmarks tell you whether it's *fast*. With both in place
  you can try an optimization, check it still works, and see whether it was worth it.
