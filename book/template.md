# Chapter Template

Use this skeleton when you write a new chapter. Copy it into `book/<chapter>.md`, replace the
placeholders in angle brackets, and repeat the iteration block as often as the chapter needs. The
[Contributing](contributing.md) page explains the conventions behind it, and
[Hello, World](hello-world.md) shows a finished chapter that follows it.

````markdown
# <Chapter title>

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/<chapter>)**

<Two or three short paragraphs: what we're going to build, which Rust feature or library it
introduces, and why the reader should care.>

## <First requirement>

### Write the test first

<The smallest test that describes the next bit of behaviour.>

```rust
#[test]
fn <describes_the_behaviour>() {
    // given
    // when
    // then
}
```

### Try to run the test

<The real compiler or test output, trimmed to the interesting part.>

```text
error[E…]: …
```

<What the message is telling us.>

### Make it compile, then watch it fail

<Just enough code to compile. Then show the failing test and check that its message is helpful.>

### Write enough code to make it pass

<The simplest code that turns the test green, and a short explanation of anything new in it.>

### Refactor

<Improve names, remove duplication, extract helpers, in the code and in the tests. The behaviour
stays the same, and the tests stay green.>

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/<chapter>/v1).

## <Next requirement>

<Repeat: write the test first, try to run it, minimal code, make it pass, refactor. Link to the
next crate at the end of each iteration.>

## Wrapping up

### Rust

- <the language features, standard library items and crates the chapter introduced>

### TDD

- <what this chapter showed about the process: a lesson from a failing test, a refactoring the tests
  made safe, a design the tests pushed us towards>
````

A few reminders:

- Every step that you link to needs a matching crate in `code/<chapter>/vN/` with the passing code
  for that point in the chapter.
- Output in ```` ```text ```` blocks must come from a real run. Write the failing state in a scratch
  crate and copy what `cargo test` prints.
- Add a `> **Coming from Go:**` callout only where the Rust way differs in a way that matters.
- Keep iterations small. If a step needs a page of explanation, it's probably two steps.
