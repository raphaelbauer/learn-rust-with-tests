# Generics

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/generics)**

You've been using generic types since the first chapters: `Vec<i32>`, `Option<String>`,
`Result<Post, PostError>`. This time you're on the other side, writing generic code yourself. Two
things come out of this chapter:

- a function that works with many types and still lets the compiler check every call
- a data structure that can hold any type, without losing track of which type it holds

We'll build some test helpers first, then a stack. The crates are called
`generics-v1`, `generics-v2` and so on. In a real project the helpers and the stack would probably
live in two small crates of their own, say `asserts` and `stack`.

## Assertion helpers of our own

Rust already has `assert_eq!` and `assert_ne!`. Writing our own versions is still a good way into
generics, because their job is obvious and their tests are tiny.

### Asserting on integers

We start with what we know: plain functions that work on `i32`. They go in `src/lib.rs`, together with
tests that use them:

```rust
#[track_caller]
pub fn assert_equal(got: i32, want: i32) {
    if got != want {
        panic!("got {got}, want {want}");
    }
}

#[track_caller]
pub fn assert_not_equal(got: i32, want: i32) {
    if got == want {
        panic!("didn't want {got}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asserting_on_integers() {
        assert_equal(1, 1);
        assert_not_equal(1, 2);
    }

    #[test]
    #[should_panic(expected = "got 1, want 2")]
    fn assert_equal_panics_when_the_values_differ() {
        assert_equal(1, 2);
    }

    #[test]
    #[should_panic(expected = "didn't want 1")]
    fn assert_not_equal_panics_when_the_values_are_the_same() {
        assert_not_equal(1, 1);
    }
}
```

A test fails when it panics, so an assertion helper is just a function that panics when something
is wrong. Two details are worth a closer look.

**`#[should_panic(expected = "...")]`** turns a test around: it passes only if the code panics, and
the panic message contains the expected text. That's how we test the helpers' failure path,
including the message, which is what someone reads when a test breaks.

**`#[track_caller]`** fixes the location the panic reports. To see it, change the first test to
`assert_equal(1, 2)` for a moment:

```text
thread 'tests::asserting_on_integers' panicked at src/lib.rs:21:9:
got 1, want 2
```

Line 21 is the call in the test, which is where you want to look. Remove `#[track_caller]` and the
same failure points somewhere useless:

```text
thread 'tests::asserting_on_integers' panicked at src/lib.rs:4:9:
got 1, want 2
```

Line 4 is the `panic!` inside the helper, the same for every failing test. Put the attribute on every
assertion helper you write.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/generics/v1).

### Asserting on strings

Comparing integers works. What about strings?

```rust
    #[test]
    fn asserting_on_strings() {
        assert_equal("hello", "hello");
        assert_not_equal("hello", "world");
    }
```

```text
error[E0308]: arguments to this function are incorrect
  --> src/lib.rs:27:9
   |
27 |         assert_equal("hello", "hello");
   |         ^^^^^^^^^^^^ -------  ------- expected `i32`, found `&str`
   |                      |
   |                      expected `i32`, found `&str`
   |
note: function defined here
  --> src/lib.rs:2:8
   |
 2 | pub fn assert_equal(got: i32, want: i32) {
   |        ^^^^^^^^^^^^ --------  ---------
```

(`assert_not_equal` gets the same error.) No surprise: we said `i32`, and the compiler holds us to
it.

That strictness is useful. A type in a signature is a constraint, and constraints work in your
favour:

- They limit what the function body can do. With an `i32` you can add, but you can't call
  `to_uppercase`. With a `&str` it's the other way round. Fewer possibilities mean fewer ways to get
  it wrong.
- They stop callers from passing in the wrong thing by accident.

What we'd like is a *single* `assert_equal` that accepts integers, strings and whatever comes next,
without giving up that checking.

## Accepting anything with `dyn Any`

Rust's closest match to Go's `interface{}` (or `any`) is the [`Any`](https://doc.rust-lang.org/std/any/trait.Any.html)
trait. Nearly every type implements it (types holding borrowed references are the exception), so a
function taking `&dyn Any` accepts a reference to almost anything. The catch is how little you can do
with such a value. You can't compare two of them, and you can't print what's inside. The only
real question you can ask is "are you an `i32`?", with `downcast_ref`, which gives back an `Option`.

So comparing two values means guessing their type:

```rust
use std::any::Any;

#[track_caller]
pub fn assert_equal(got: &dyn Any, want: &dyn Any) {
    if !equal(got, want) {
        panic!("got {got:?}, want {want:?}");
    }
}

#[track_caller]
pub fn assert_not_equal(got: &dyn Any, want: &dyn Any) {
    if equal(got, want) {
        panic!("didn't want {got:?}");
    }
}

/// Compares two values of the types we know about. Anything else counts as different.
fn equal(a: &dyn Any, b: &dyn Any) -> bool {
    if let (Some(a), Some(b)) = (a.downcast_ref::<i32>(), b.downcast_ref::<i32>()) {
        return a == b;
    }
    if let (Some(a), Some(b)) = (a.downcast_ref::<&str>(), b.downcast_ref::<&str>()) {
        return a == b;
    }
    false
}
```

`downcast_ref::<i32>()` uses the *turbofish* syntax, `::<Type>`, to say which type we're asking
about. `if let` with a tuple only matches when *both* downcasts succeed.

The tests pass references now:

```rust
    #[test]
    fn asserting_on_integers() {
        assert_equal(&1, &1);
        assert_not_equal(&1, &2);
    }

    #[test]
    fn asserting_on_strings() {
        assert_equal(&"hello", &"hello");
        assert_not_equal(&"hello", &"world");
    }
```

Green. Can anything go wrong? Compare an integer with a string:

```rust
    #[test]
    fn comparing_apples_and_oranges() {
        assert_equal(&1, &"1");
    }
```

It compiles. The mistake only shows up when the test runs:

```text
thread 'tests::comparing_apples_and_oranges' panicked at src/lib.rs:46:9:
got Any { .. }, want Any { .. }
```

That message is all `dyn Any` can say about itself. You get the same unhelpful text for
`assert_equal(&1, &2)`, a plain wrong number.

It gets worse. Try two strings that really are equal, but owned:

```rust
        assert_equal(&String::from("hello"), &String::from("hello"));
```

```text
got Any { .. }, want Any { .. }
```

`equal` only knows `i32` and `&str`. A `String` is neither, so the two equal strings count as
different. Nothing warned us, neither the compiler nor the function signature, because `&dyn Any`
promises to accept everything. Every new type means another branch in `equal`, and every type we
forget is a bug waiting for a test run.

The v2 crate keeps both cases as tests that *expect* the panic, so the flaws are written down:

```rust
    #[test]
    #[should_panic(expected = "got Any { .. }, want Any { .. }")]
    fn comparing_an_integer_with_a_string_compiles_but_fails_when_run() {
        assert_equal(&1, &"1");
    }

    #[test]
    #[should_panic(expected = "got Any { .. }, want Any { .. }")]
    fn equal_owned_strings_are_not_recognised() {
        assert_equal(&String::from("hello"), &String::from("hello"));
    }
```

> **Coming from Go:** a function taking `interface{}` can at least print its arguments with `%v`,
> and reflection can compare them. Rust has no runtime reflection, so `dyn Any` is even more
> limited. That's on purpose: for "works with many types", Rust wants you to use generics.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/generics/v2).

## Generic assertion helpers

A generic function has **type parameters**: placeholder types, written in angle brackets after the
name. The caller doesn't spell them out; the compiler works them out from the arguments. Let's try
the obvious version:

```rust
#[track_caller]
pub fn assert_equal<T>(got: T, want: T) {
    if got != want {
        panic!("got {got:?}, want {want:?}");
    }
}
```

```text
error[E0369]: binary operation `!=` cannot be applied to type `T`
 --> src/lib.rs:5:12
  |
5 |     if got != want {
  |        --- ^^ ---- T
  |        |
  |        T
  |
help: consider restricting type parameter `T` with trait `PartialEq`
  |
4 | pub fn assert_equal<T: std::cmp::PartialEq>(got: T, want: T) {
  |                      +++++++++++++++++++++

error[E0277]: `T` doesn't implement `Debug`
 --> src/lib.rs:6:21
  |
6 |         panic!("got {got:?}, want {want:?}");
  |                     ^^^^^^^ `T` cannot be formatted using `{:?}` because it doesn't implement `Debug`
  |
help: consider restricting type parameter `T` with trait `Debug`
  |
4 | pub fn assert_equal<T: std::fmt::Debug>(got: T, want: T) {
  |                      +++++++++++++++++
```

The compiler checks a generic function *once*, for every type `T` could possibly be, not separately
for each call. A bare `T` could be anything at all: a type with no `!=`, a type that can't be printed.
So the body may only do what *every* type can do, which is almost nothing.

To do more, we narrow down what `T` may be with **trait bounds**. We need two things:

- [`PartialEq`](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html), which provides `==` and `!=`
- [`Debug`](https://doc.rust-lang.org/std/fmt/trait.Debug.html), which provides `{:?}`

```rust
use std::fmt::Debug;

#[track_caller]
pub fn assert_equal<T: PartialEq + Debug>(got: T, want: T) {
    if got != want {
        panic!("got {got:?}, want {want:?}");
    }
}

#[track_caller]
pub fn assert_not_equal<T: PartialEq + Debug>(got: T, want: T) {
    if got == want {
        panic!("didn't want {got:?}");
    }
}
```

Read `T: PartialEq + Debug` as "any type, as long as it can be compared and printed for debugging".
Integers, strings, `Option`s, `Vec`s, and your own structs with `#[derive(PartialEq, Debug)]` all
qualify.

Why `PartialEq` and not `Eq`? `Eq` adds a promise that every value equals itself. Floats break that
promise (`f64::NAN != f64::NAN`), so they implement only `PartialEq`. Asking for the weaker trait means
the helpers work with floats too.

> **Coming from Go:** `T: PartialEq` plays the role of `[T comparable]`, and an unbounded `T` is
> Go's `[T any]`. One difference: Rust also makes you say that you want to *print* a `T`, because
> formatting is a trait (`Debug`) too.

The tests go back to passing plain values:

```rust
    #[test]
    fn asserting_on_integers() {
        assert_equal(1, 1);
        assert_not_equal(1, 2);
    }

    #[test]
    fn asserting_on_strings() {
        assert_equal("hello", "hello");
        assert_not_equal("hello", "world");
    }

    #[test]
    #[should_panic(expected = r#"got "hello", want "world""#)]
    fn assert_equal_shows_both_values_when_they_differ() {
        assert_equal("hello", "world");
    }
```

Everything passes, and a failure says something useful again:

```text
got "hello", want "world"
```

Now the case that `dyn Any` let through, `assert_equal(1, "1")`:

```text
error[E0308]: mismatched types
  --> src/lib.rs:35:25
   |
35 |         assert_equal(1, "1");
   |         ------------ -  ^^^ expected integer, found `&str`
   |         |            |
   |         |            expected all arguments to be this integer type because they need to match the type of this parameter
   |         arguments to this function are incorrect
   |
note: function defined here
  --> src/lib.rs:4:8
   |
 4 | pub fn assert_equal<T: PartialEq + Debug>(got: T, want: T) {
   |        ^^^^^^^^^^^^ -                     ------  ------- this parameter needs to match the integer type of `got`
   |                     |                     |
   |                     |                     `want` needs to match the integer type of this parameter
   |                     `got` and `want` both reference this parameter `T`
```

The compiler explains it well: `got` and `want` share one `T`, so each call picks one type and both
arguments must have it. `dyn Any` accepted *any mix* of types and checked them at run time. A generic
function accepts *any one type* per call, and the check happens before the program runs.

How does one function handle `i32` here and `&str` there? The compiler makes a separate copy of
`assert_equal` for every type it's used with: one comparing integers, one comparing string slices.
This is called **monomorphisation**. The generic version costs nothing at run time compared to the
hand-written `i32` one. The price is a little extra compile time and binary size.

We've just rebuilt what the standard library's `assert_eq!` already does: it needs `PartialEq` to
compare and `Debug` to print, exactly our two bounds. It's a little more relaxed than ours, though.
It allows two different types if one can be compared with the other, which is why
`assert_eq!(String::from("hi"), "hi")` compiles.

## Generic data structures

Functions can be generic, and so can types. Our example is a
[stack](https://en.wikipedia.org/wiki/Stack_(abstract_data_type)): you `push` values onto the top and
`pop` them off the top again, so the last value in is the first one out.

### A stack of integers, and one of strings

Let's start concrete, with one stack for `i32` and one for `String`. They're simple enough that I'll
skip the individual TDD steps. Try building them test-first yourself if you'd like the practice.

```rust
#[derive(Debug, Default)]
pub struct StackOfInts {
    values: Vec<i32>,
}

impl StackOfInts {
    pub fn push(&mut self, value: i32) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.values.pop()
    }
}

#[derive(Debug, Default)]
pub struct StackOfStrings {
    values: Vec<String>,
}

impl StackOfStrings {
    pub fn push(&mut self, value: String) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<String> {
        self.values.pop()
    }
}
```

A `Vec` already pushes and pops at its end, so our stacks just forward to it. The field stays private,
though: users get a stack, and can't reach in to sort it or take values from the middle.

`pop` returns an `Option`: `Some(value)` normally, `None` when the stack is empty. There's no made-up
"zero" value for the empty case.

> **Coming from Go:** a Go `Pop` would return `(value, ok)`, with the zero value when `ok` is
> false. `Option<T>` packs the same information into one value, and you can't use the value without
> first checking which case you've got.

Two more helpers make the tests read better:

```rust
#[track_caller]
pub fn assert_true(got: bool) {
    if !got {
        panic!("got {got}, want true");
    }
}

#[track_caller]
pub fn assert_false(got: bool) {
    if got {
        panic!("got {got}, want false");
    }
}
```

And the tests:

```rust
    #[test]
    fn a_stack_of_integers_is_last_in_first_out() {
        let mut stack = StackOfInts::default();
        assert_true(stack.is_empty());

        stack.push(123);
        assert_false(stack.is_empty());

        stack.push(456);
        assert_equal(stack.pop(), Some(456));
        assert_equal(stack.pop(), Some(123));
        assert_true(stack.is_empty());
        assert_equal(stack.pop(), None);
    }

    #[test]
    fn a_stack_of_strings_is_last_in_first_out() {
        let mut stack = StackOfStrings::default();
        assert_true(stack.is_empty());

        stack.push("123".to_string());
        assert_false(stack.is_empty());

        stack.push("456".to_string());
        assert_equal(stack.pop(), Some("456".to_string()));
        assert_equal(stack.pop(), Some("123".to_string()));
        assert_true(stack.is_empty());
        assert_equal(stack.pop(), None);
    }
```

Look at `assert_equal(stack.pop(), Some(456))`. The generic helper compares two `Option<i32>`s
without any extra work, because `Option<i32>` is `PartialEq` and `Debug` whenever `i32` is. The
generic helper is already paying off. In `assert_equal(stack.pop(), None)`, the compiler works out
from the first argument that this `None` is an `Option<i32>`.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/generics/v3).

### Spot the duplication

The two stacks are the same code with a different type pasted in, and the two tests are the same
test. A third stack, for floats, would mean a third copy. We'd like to describe *a stack* once, and
test it once.

This is a refactoring, so the behaviour must stay the same. What would we do without generics?

### A stack of `Box<dyn Any>`

The `dyn Any` approach would look like this:

```rust
pub type StackOfInts = Stack;
pub type StackOfStrings = Stack;

#[derive(Debug, Default)]
pub struct Stack {
    values: Vec<Box<dyn Any>>,
}

impl Stack {
    pub fn push(&mut self, value: Box<dyn Any>) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<Box<dyn Any>> {
        self.values.pop()
    }
}
```

A stack has to *own* its values, so it stores them as `Box<dyn Any>`, a value of any type on the
heap. The `type` aliases keep the old names working.

Our tests don't survive this, though. `push(123)` no longer compiles, because it now wants a `Box`.
`assert_equal(stack.pop(), Some(456))` fails too: `Box<dyn Any>` can't be compared, so it isn't
`PartialEq`. Every caller has to change. Here's how adding two numbers from the stack goes:

```rust
    #[test]
    fn adding_numbers_from_the_stack() {
        let mut stack = StackOfInts::default();
        stack.push(Box::new(1));
        stack.push(Box::new(2));

        let first = stack.pop().expect("stack should not be empty");
        let second = stack.pop().expect("stack should not be empty");

        assert_equal(first + second, 3);
    }
```

```text
error[E0369]: cannot add `Box<dyn Any>` to `Box<dyn Any>`
  --> src/lib.rs:46:28
   |
46 |         assert_equal(first + second, 3);
   |                      ----- ^ ------ Box<dyn Any>
   |                      |
   |                      Box<dyn Any>
   |
note: `Box<dyn Any>` does not implement `Add<Box<dyn Any>>`
```

We know they're numbers. The compiler doesn't, because the stack threw that knowledge away when the
values went in. To get it back, every caller has to downcast every value and decide what to do if
the guess is wrong:

```rust
        let first = first.downcast::<i32>().expect("should be an i32");
        let second = second.downcast::<i32>().expect("should be an i32");
        assert_equal(*first + *second, 3);
```

And nothing stops a string from joining the integers:

```rust
        let mut stack = StackOfInts::default();
        stack.push(Box::new(1));
        stack.push(Box::new("two"));
```

That compiles. You find out when someone pops it:

```text
thread 'tests::nothing_stops_a_string_from_joining_the_integers' panicked at src/lib.rs:58:41:
should be an i32: Any { .. }
```

Every user of the stack would carry this cost. Let's not.

### A generic stack

A type takes type parameters the same way a function does:

```rust
#[derive(Debug)]
pub struct Stack<T> {
    values: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { values: Vec::new() }
    }

    pub fn push(&mut self, value: T) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<T> {
        self.values.pop()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}
```

`impl<T> Stack<T>` reads as "for any type `T`, here are the methods of `Stack<T>`". The first `<T>`
introduces the parameter and the second one uses it. Inside, `T` is whatever type this particular
stack holds. A `Stack<i32>` has `push(&mut self, value: i32)` and `pop(&mut self) -> Option<i32>`,
just as if we'd written them by hand. That's monomorphisation again.

The stack doesn't need any bounds: it never compares, prints or adds its values. It only stores
them and hands them back.

Why write `Default` by hand instead of deriving it? `#[derive(Default)]` on a generic type quietly
adds a bound, `T: Default`, even though an empty `Vec<T>` doesn't need one. With the derive, a stack
of some type that has no default value couldn't be created with `Stack::default()`, and the
compiler's error says as much:

```text
    = help: consider manually implementing `Default` to avoid undesired bounds caused by "imperfect derives"
```

So we follow that advice. (`Debug` is derived with the same kind of bound, `T: Debug`, but there it
makes sense: you can only print a stack if you can print its contents.)

One generic test now covers what the two old tests did:

```rust
    #[test]
    fn a_stack_is_last_in_first_out() {
        let mut stack = Stack::new();
        assert_true(stack.is_empty());

        stack.push(123);
        assert_false(stack.is_empty());

        stack.push(456);
        assert_equal(stack.pop(), Some(456));
        assert_equal(stack.pop(), Some(123));
        assert_true(stack.is_empty());
        assert_equal(stack.pop(), None);
    }

    #[test]
    fn values_come_back_with_their_own_type() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);

        let first = stack.pop().expect("stack should not be empty");
        let second = stack.pop().expect("stack should not be empty");

        assert_equal(first + second, 3);
    }
```

The string version of the test can go. The stack's code no longer depends on the type, so a second
copy of the test would check the same lines again.

`first + second` works without any downcasting: a `Stack<i32>` gives back `i32`s. And the bug the
`Box<dyn Any>` version allowed is now a compile error:

```text
error[E0308]: mismatched types
   --> src/lib.rs:113:20
    |
112 |         stack.push(1);
    |         -----      - this argument has type `{integer}`...
    |         |
    |         ... which causes `stack` to have type `Stack<{integer}>`
113 |         stack.push("two");
    |               ---- ^^^^^ expected integer, found `&str`
    |               |
    |               arguments to this method are incorrect
```

Notice that we never wrote `Stack<i32>`. `Stack::new()` creates a `Stack<T>` for some `T` that isn't
known yet, and the first `push(123)` settles it. When nothing settles it, the compiler asks:

```rust
    #[test]
    fn a_new_stack_is_empty() {
        let stack = Stack::new();
        assert_true(stack.is_empty());
    }
```

```text
error[E0282]: type annotations needed for `Stack<_>`
   --> src/lib.rs:111:13
    |
111 |         let stack = Stack::new();
    |             ^^^^^   ------------ type must be known at this point
    |
help: consider giving `stack` an explicit type, where the type for type parameter `T` is specified
    |
111 |         let stack: Stack<T> = Stack::new();
    |                  ++++++++++
```

Give the type on the variable, `let stack: Stack<String> = Stack::new();`, or on the call with the
turbofish:

```rust
        let stack = Stack::<String>::new();
```

> **Coming from Go:** `Stack::<String>::new()` is the Rust spelling of `NewStack[string]()`. Both
> languages infer type parameters where they can, and both let you write them out when they can't.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/generics/v4).

## Wrapping up

### Rust

- Type parameters go in angle brackets: `fn assert_equal<T>(...)`, `struct Stack<T>`,
  `impl<T> Stack<T>`. The compiler usually infers them. When it can't, write the type on the variable
  or use the turbofish, `Stack::<String>::new()`.
- Trait bounds such as `T: PartialEq + Debug` say what a generic function needs from its types. The
  body can only use what the bounds promise, and every caller is checked against them. `PartialEq` is
  Rust's counterpart to Go's `comparable`.
- One type parameter means one type per use. `assert_equal(1, "1")` doesn't compile, and neither does
  pushing a `&str` onto a `Stack<i32>`.
- Generics are monomorphised: the compiler writes a specialised copy for each type you use, so they
  cost nothing at run time.
- `dyn Any` accepts anything, and you pay for that: no comparing, no printing, a downcast for every
  value, and mistakes that show up only at run time. Keep it for the rare case that really needs it.
- `#[derive(Default)]` on a generic type adds a `T: Default` bound. Implement `Default` by hand when
  that bound isn't needed.
- `#[should_panic(expected = "...")]` tests code that's supposed to panic, and `#[track_caller]`
  makes a helper's panic point at the caller's line.

### You've been using generics all along

`Vec<T>`, `Option<T>`, `Result<T, E>` and `HashMap<K, V>` are all generic types from the standard
library, and `assert_eq!` is our `assert_equal` with a few extras. It's because `Vec<T>` is generic
that a `Vec<String>` refuses an integer, and that `pop` hands back a `String` you can use straight
away.

### Generics or trait objects?

Rust gives you two ways to write code that works with many types:

- **Generics** (`T: Trait`): the type is fixed at compile time, each use gets its own specialised
  code, and a collection holds values of one type.
- **Trait objects** (`dyn Trait`): the type is only known at run time, there's one copy of the code
  that calls methods through a pointer, and a collection can mix types as long as they all implement
  the trait.

`dyn Any` is a trait object for a trait with almost nothing in it, which is why it was so awkward.
A `Vec<Box<dyn Shape>>` holding circles and rectangles, all with an `area` method, is a perfectly
good design. Pick the trait object when you really need different types side by side, and generics
otherwise.

### TDD

- We didn't start generic. We wrote `assert_equal` for `i32`, two concrete stacks, and tests for
  all of them. When the duplication was right in front of us, the shape of the generic version was
  obvious, and the tests made the refactoring safe.
- An abstraction you design before you have examples is a guess. One you extract from working,
  tested code fits the problem. Duplication is cheap to remove later; a wrong abstraction that
  everyone depends on is not.
- After generalising, delete the tests that check the same code twice. The generic stack needs one
  set of tests, not one per type.
- Helpers for tests deserve tests too, especially their failure messages: those are what you read
  when something breaks.
