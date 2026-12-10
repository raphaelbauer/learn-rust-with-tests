# Hello, World

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world)**

Every language tutorial starts by printing "Hello, world". We will too. Then we'll use that tiny program
to learn how tests work in Rust, and keep growing it one test at a time.

By the end of this chapter you will have seen:

- how to create a project with `cargo`
- how to write and run tests with `cargo test`
- functions, `&str` and `String`, constants, `if` and `match`
- the TDD cycle: **red**, **green**, **refactor**

## Creating the project

Cargo is Rust's build tool and package manager. Ask it for a new project:

```sh
cargo new hello-world
cd hello-world
```

You get this layout:

```text
hello-world
├── Cargo.toml
└── src
    └── main.rs
```

`Cargo.toml` describes the package: its name, its Rust edition and its dependencies. `src/main.rs`
is the entry point of a program. Open it and write:

```rust
fn main() {
    println!("Hello, world");
}
```

Run it:

```sh
cargo run
```

```text
     Running `target/debug/hello-world`
Hello, world
```

### How it works

- `fn main()` declares a function called `main`. Every Rust *binary* starts there.
- `println!` prints a line. The `!` means it is a **macro**, not a function. Macros generate code at
  compile time. You need to know only one thing about them for now: `println!` can check its format
  string while compiling, which a normal function couldn't do.
- Statements end with `;`.

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v1).

## Making it testable

There's nothing to assert on yet: `println!` writes straight to the terminal, and catching terminal output in a
test is awkward. It's good practice to keep your **domain code** (the logic you care about) away from
**side effects** (printing, writing files, talking to the network). Then the logic is easy to test.

So let's move the greeting into its own function:

```rust
fn hello() -> &'static str {
    "Hello, world"
}

fn main() {
    println!("{}", hello());
}
```

- `-> &'static str` declares the return type. `&str` is a borrowed string slice, a view of text owned
  by someone else. `'static` means the text lives for the whole run of the program. That's true of
  string literals: `"Hello, world"` is stored in the compiled binary. You'll see much more of `&` and
  lifetimes later. For now, read `&'static str` as "a piece of text that's always there".
- The last expression in a function, written **without** a semicolon, is its return value. You can
  write `return "Hello, world";`, but idiomatic Rust leaves it off when the value comes last.
- `"{}"` in `println!` is a placeholder that gets filled with `hello()`.

Now add a test to the bottom of the same file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello() {
        let got = hello();
        let want = "Hello, world";

        assert_eq!(got, want);
    }
}
```

Run it:

```sh
cargo test
```

```text
running 1 test
test tests::says_hello ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

There's no separate test framework to install. Testing is built into the language and into Cargo.

### Writing tests

A Rust test is a function with the `#[test]` attribute. A test **fails if it panics**, and
assertion macros such as `assert_eq!` panic when their check doesn't hold.

The parts of the test module:

- `mod tests { … }` creates a module, a named namespace, to hold the tests. Calling it `tests` is a
  convention.
- `#[cfg(test)]` means *compile this only when testing*. Your test code never ends up in the program
  you ship.
- `use super::*;` brings everything from the parent module, our `main.rs`, into scope, so the test
  can call `hello()`. Tests in this module can see private functions too, so you don't have to make
  anything `pub` just to test it.
- `let` declares a variable. Rust works out the type, and variables can't be changed unless you say
  so (more on that later).
- `assert_eq!(got, want)` compares two values and panics with a helpful message if they differ.

> **Coming from Go:** Go puts tests in a separate `_test.go` file in the same package. Rust's
> convention is a `tests` module at the bottom of the file under test. Tests that use the crate only
> from the outside go into a separate `tests/` folder, as you'll see in later chapters.

Make the test fail on purpose: change `want` to `"Hello, Rust"` and run `cargo test` again. Read the
message. It shows `left` (what we got) and `right` (what we wanted). Always make sure you have seen
a test fail. A test that can't fail is worse than no test, because it gives you false confidence.
Change it back before moving on.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v2).

## Greeting someone by name

With a test in place we can change the program without worrying. New requirement: greet a specific
person instead of the whole world.

From now on we follow the TDD cycle: write a failing test, make it pass, then refactor.

### Write the test first

```rust
#[test]
fn says_hello_to_people() {
    let got = hello("Chris");
    let want = "Hello, Chris";

    assert_eq!(got, want);
}
```

(Replace the old `says_hello` test with this one.)

### Try to run the test

```sh
cargo test
```

```text
error[E0061]: this function takes 0 arguments but 1 argument was supplied
  --> src/main.rs:15:19
   |
15 |         let got = hello("Chris");
   |                   ^^^^^ ------- unexpected argument of type `&'static str`
   |
note: function defined here
  --> src/main.rs:1:4
   |
 1 | fn hello() -> &'static str {
   |    ^^^^^
help: remove the extra argument
```

The program doesn't even compile. Rust is statically typed, so the compiler catches a whole class of
mistakes before any test runs. Its error messages are some of the best around: they point at the
exact spot, say what's wrong and often suggest a fix. **Read them carefully.** They're half the
teaching in this book.

The `help:` here suggests removing the argument. That would compile, but it isn't what we want. We
want `hello` to take a name.

### Make it compile, then watch it fail

Do just enough to get it compiling:

```rust
fn hello(name: &str) -> &'static str {
    "Hello, world"
}

fn main() {
    println!("{}", hello("world"));
}
```

A parameter is written as `name: Type`. We take a `&str` because the function only needs to
**read** the name. It doesn't need to own it. The compiler also makes us update `main`.

```text
warning: unused variable: `name`
 --> src/main.rs:1:10
  |
1 | fn hello(name: &str) -> &'static str {
  |          ^^^^ help: if this is intentional, prefix it with an underscore: `_name`

running 1 test
test tests::says_hello_to_people ... FAILED

---- tests::says_hello_to_people stdout ----

thread 'tests::says_hello_to_people' panicked at src/main.rs:18:9:
assertion `left == right` failed
  left: "Hello, world"
 right: "Hello, Chris"
```

It compiles, the compiler is already nudging us about the unused parameter, and the test fails with
a clear message. This is a good red.

### Write enough code to make it pass

`format!` works like `println!`, but it gives you back the resulting `String` instead of printing it.
Names in braces are filled in from the variables in scope:

```rust
fn hello(name: &str) -> &'static str {
    format!("Hello, {name}")
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:2:5
  |
1 | fn hello(name: &str) -> &'static str {
  |                         ------------ expected `&str` because of return type
2 |     format!("Hello, {name}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^ expected `&str`, found `String`
```

This is your first meeting with one of Rust's big ideas, **ownership**:

- `&str` is a *borrowed* view of text that someone else owns. `"Hello, world"` could be returned that
  way because the binary itself owns that text, forever.
- `String` is an *owned*, growable piece of text on the heap. `format!` builds a brand-new string at
  runtime, and somebody has to own it.

Our function creates the text, so it has to hand ownership to the caller by returning a `String`:

```rust
fn hello(name: &str) -> String {
    format!("Hello, {name}")
}
```

```text
running 1 test
test tests::says_hello_to_people ... ok
```

`assert_eq!` happily compares the `String` we got with the `&str` we wanted, because Rust knows how to
compare those two types.

> **Rule of thumb:** take `&str` in parameters when you only read the text. Return `String` when you
> create new text.

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v3).

### Refactor

There's not much to change yet, but the `"Hello, "` part is a magic string. Give it a name with a
constant:

```rust
const ENGLISH_HELLO_PREFIX: &str = "Hello, ";

fn hello(name: &str) -> String {
    format!("{ENGLISH_HELLO_PREFIX}{name}")
}
```

`const` values are fixed at compile time and must have their type written out. By convention they're
in `SCREAMING_SNAKE_CASE`. Run the tests after refactoring. They should still pass, because
refactoring never changes behaviour.

The code is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v4).

## When the name is empty

Next requirement: if `hello` is called with an empty string, it should say "Hello, World" instead of
"Hello, ".

### Write the test first

Each case gets its own `#[test]` function. The name of the function is the description you read when
it fails, so make it say what behaviour you expect.

```rust
#[test]
fn says_hello_to_people() {
    let got = hello("Chris");

    assert_correct_message(&got, "Hello, Chris");
}

#[test]
fn says_hello_world_when_an_empty_string_is_supplied() {
    let got = hello("");

    assert_correct_message(&got, "Hello, World");
}

fn assert_correct_message(got: &str, want: &str) {
    assert_eq!(got, want);
}
```

We pulled the assertion into a helper function. Tests are code too, and they deserve the same care
as production code. A helper like this keeps each test focused on *what* is being checked.

`&got` borrows the `String` as a `&str`, so the helper can read it without taking ownership.

> **Coming from Go:** there's no `t.Run` for subtests. Each `#[test]` function is its own test, and
> you can group related tests by putting them in nested modules (`mod hello { … }`).

### Try to run the test

```text
test tests::says_hello_to_people ... ok
test tests::says_hello_world_when_an_empty_string_is_supplied ... FAILED

---- tests::says_hello_world_when_an_empty_string_is_supplied stdout ----

thread 'tests::says_hello_world_when_an_empty_string_is_supplied' panicked at src/main.rs:30:9:
assertion `left == right` failed
  left: "Hello, "
 right: "Hello, World"
```

It fails, as expected. But look at the location: `src/main.rs:30:9` is the `assert_eq!` **inside the
helper**, not the test that failed. With several tests sharing a helper, that's not very useful.

Mark the helper with `#[track_caller]`:

```rust
#[track_caller]
fn assert_correct_message(got: &str, want: &str) {
    assert_eq!(got, want);
}
```

```text
thread 'tests::says_hello_world_when_an_empty_string_is_supplied' panicked at src/main.rs:26:9:
assertion `left == right` failed
  left: "Hello, "
 right: "Hello, World"
```

Now the reported line is the call inside the failing test. `#[track_caller]` tells Rust to blame the
caller when the function panics.

> **Coming from Go:** `#[track_caller]` does the job of `t.Helper()`.

### Write enough code to make it pass

```rust
fn hello(name: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    format!("{ENGLISH_HELLO_PREFIX}{name}")
}
```

Two new things:

- `if` is an **expression** in Rust: it produces a value, so you can assign its result. Both branches
  have to give back the same type, here `&str`. (This is why Rust has no ternary `?:` operator. It
  doesn't need one.)
- We declared `name` again with `let`. This is called **shadowing**: the new `name` hides the old one
  from here on. It's a common, idiomatic way to "replace" a value without making a variable mutable.

Run the tests. They should be green.

The code is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v5).

### The rhythm

Look back at the loop we keep repeating:

1. Describe the next small behaviour as a test.
2. Get it compiling, letting the compiler guide you.
3. Watch it fail, and check that the failure message would help a colleague.
4. Write the simplest code that turns it green.
5. Tidy up while the tests protect you.

Each lap takes a minute or two. That pace matters: when something breaks, you know it broke in the
last few lines you touched. Keep your tests small and quick so the loop stays fast.

## Speaking other languages

The next requirement adds a second argument: the language of the greeting. A language we don't know
falls back to English.

### Write the test first

A user greeting Elodie in Spanish should get "Hola, Elodie":

```rust
#[test]
fn says_hello_in_spanish() {
    let got = hello("Elodie", "Spanish");

    assert_correct_message(&got, "Hola, Elodie");
}
```

### Try to run the test

```text
error[E0061]: this function takes 1 argument but 2 arguments were supplied
  --> src/main.rs:33:19
   |
33 |         let got = hello("Elodie", "Spanish");
   |                   ^^^^^           --------- unexpected argument #2 of type `&'static str`
   |
note: function defined here
  --> src/main.rs:3:4
   |
 3 | fn hello(name: &str) -> String {
   |    ^^^^^
```

### Make it compile, then watch it fail

Add the parameter, then follow the compiler errors to fix the other call sites: the earlier tests
and `main` now need to pass a language too. An empty string will do.

```rust
fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    format!("{ENGLISH_HELLO_PREFIX}{name}")
}
```

```text
warning: unused variable: `language`

thread 'tests::says_hello_in_spanish' panicked at src/main.rs:35:9:
  left: "Hello, Elodie"
 right: "Hola, Elodie"
```

### Write enough code to make it pass

```rust
fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    if language == "Spanish" {
        return format!("Hola, {name}");
    }

    format!("{ENGLISH_HELLO_PREFIX}{name}")
}
```

Here we use `return` for the early exit. `==` compares the contents of the two strings.

### Refactor

Pull the magic strings into constants:

```rust
const SPANISH: &str = "Spanish";
const ENGLISH_HELLO_PREFIX: &str = "Hello, ";
const SPANISH_HELLO_PREFIX: &str = "Hola, ";

fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    if language == SPANISH {
        return format!("{SPANISH_HELLO_PREFIX}{name}");
    }

    format!("{ENGLISH_HELLO_PREFIX}{name}")
}
```

The code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v6).

### French

- Write a test asserting that `hello("Lauren", "French")` returns `"Bonjour, Lauren"`
- Run it, watch it go red, and make sure the failure tells you what went wrong
- Make the smallest reasonable change in the code

Your first attempt probably adds another `if`:

```rust
if language == FRENCH {
    return format!("{FRENCH_HELLO_PREFIX}{name}");
}
```

### `match`

When you have lots of `if`s checking one value, reach for `match`:

```rust
fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    let prefix = match language {
        SPANISH => SPANISH_HELLO_PREFIX,
        FRENCH => FRENCH_HELLO_PREFIX,
        _ => ENGLISH_HELLO_PREFIX,
    };

    format!("{prefix}{name}")
}
```

- `match` compares a value against a list of **patterns**, top to bottom, and runs the first arm
  that fits. Constants can be used as patterns.
- `_` matches anything. Rust insists that a `match` is **exhaustive**, covering every possible
  value. Strings can be anything, so without the `_` arm the code won't compile.
- Like `if`, `match` is an expression, so we assign the chosen prefix and use it once at the end.

Write a test for a greeting in a language of your choice. Notice how little you have to change now.

The code is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v7).

### Extracting the prefix

`hello` now does two jobs: it handles the empty name *and* chooses a prefix. Let's extract the second
job into its own function:

```rust
pub fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    format!("{}{name}", greeting_prefix(language))
}

fn greeting_prefix(language: &str) -> &'static str {
    match language {
        SPANISH => SPANISH_HELLO_PREFIX,
        FRENCH => FRENCH_HELLO_PREFIX,
        _ => ENGLISH_HELLO_PREFIX,
    }
}
```

A few things to notice:

- `greeting_prefix` returns `&'static str` again. Every prefix is a constant baked into the program,
  so there's no new text to own and we can hand out borrowed views of it.
- The `match` is the last expression of the function, so it *is* the return value.
- Items in Rust are **private** by default. Only code in the same module (and its child modules,
  such as `tests`) can call `greeting_prefix`. `pub` makes `hello` part of the public API. In a binary
  that makes no difference yet, but it will once we write libraries.
- `///` starts a **doc comment**. `cargo doc --open` turns doc comments into HTML documentation.
  It's a good habit to document public items.

> **Going further:** passing the language as a `&str` means a typo like `"Spansih"` silently falls back
> to English. Idiomatic Rust would use an `enum Language { English, Spanish, French }` so a typo
> can't compile, and `match` would make sure every language is handled. We'll meet enums properly
> soon. Try converting this code yourself!

The code is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v8).

## Wrapping up

A greeting program turned out to be a decent tour of the language. Here's what we covered.

### Rust

- Tests are plain functions marked `#[test]`, kept in a `#[cfg(test)] mod tests` next to the code
  and run with `cargo test`. A test fails when it panics, and `assert_eq!` panics with a readable diff.
- Functions declare their parameter and return types, and the last expression is the return value.
- `&str` borrows text and `String` owns it. Take `&str` when you only read, return `String` when you
  build something new. That's your first brush with ownership.
- `if` and `match` produce values. `match` must cover every case, `const` names fixed values and
  shadowing lets you rebind a name without `mut`.
- Everything is private unless marked `pub`.
- `#[track_caller]` makes helper assertions report the line in the test that called them.

### TDD

- Seeing a test fail first proves that it checks something, and shows you what its failure message
  will look like on a bad day.
- Making it pass with the smallest change keeps the program working at every step.
- Refactoring only on green lets you improve the design with a safety net under you.

We grew `hello()` into `hello("Chris")` and then `hello("Lauren", "French")`, one small, verified step
at a time. Real systems are bigger, but they're built the same way. Getting comfortable with this
loop takes practice, and the following chapters give you plenty of it.
