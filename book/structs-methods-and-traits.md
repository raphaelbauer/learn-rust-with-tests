# Structs, methods & traits

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs)**

So far every value we've handled was a number, a string or a list of those. Real programs need their
own types. In this chapter we write a little geometry library and use it to learn how Rust builds
types: **structs** to group data, **methods** to attach behaviour to them, and **traits** to describe
what different types have in common. We'll finish with **table-driven tests**, a handy way to check
many cases with one test.

We start with the perimeter of a rectangle, given its width and height. Lengths aren't whole
numbers, so we'll use `f64`, a 64-bit floating-point number like `12.5`. (There's also `f32`, but
`f64` is the usual choice.)

## Write the test first

Create the crate with `cargo new --lib structs` and write:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perimeter_of_a_rectangle() {
        let got = perimeter(10.0, 10.0);
        let want = 40.0;

        assert_eq!(got, want);
    }
}
```

The `.0` matters: `10.0` is a floating-point literal, while `10` would be an integer.

## Try to run the test

```text
error[E0425]: cannot find function `perimeter` in this scope
 --> src/lib.rs:7:19
  |
7 |         let got = perimeter(10.0, 10.0);
  |                   ^^^^^^^^^ not found in this scope
```

## Make it compile, then watch it fail

```rust
pub fn perimeter(width: f64, height: f64) -> f64 {
    0.0
}
```

```text
---- tests::perimeter_of_a_rectangle stdout ----

thread 'tests::perimeter_of_a_rectangle' panicked at src/lib.rs:14:9:
assertion `left == right` failed
  left: 0.0
 right: 40.0
```

## Write enough code to make it pass

Twice the width plus twice the height:

```rust
pub fn perimeter(width: f64, height: f64) -> f64 {
    2 * (width + height)
}
```

```text
error[E0277]: cannot multiply `{integer}` by `f64`
 --> src/lib.rs:2:7
  |
2 |     2 * (width + height)
  |       ^ no implementation for `{integer} * f64`
  |
  = help: the trait `Mul<f64>` is not implemented for `{integer}`
```

Rust won't mix integers and floats, not even a harmless-looking `2`. Every number has one type, and
arithmetic only works between values of the same type. It feels fussy at first, but it means no
number is ever silently rounded or converted behind your back. Write the literal as a float:

```rust
pub fn perimeter(width: f64, height: f64) -> f64 {
    2.0 * (width + height)
}
```

The test passes. The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v1).

## Area

Now add an `area(width, height)` function for rectangles. This one's your turn: test, compile error,
failing test, passing test. When you're done, compare with this version:

```rust
pub fn perimeter(width: f64, height: f64) -> f64 {
    2.0 * (width + height)
}

pub fn area(width: f64, height: f64) -> f64 {
    width * height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perimeter_of_a_rectangle() {
        let got = perimeter(10.0, 10.0);
        let want = 40.0;

        assert_eq!(got, want);
    }

    #[test]
    fn area_of_a_rectangle() {
        let got = area(12.0, 6.0);
        let want = 72.0;

        assert_eq!(got, want);
    }
}
```

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v2).

### A word about comparing floats

We've been comparing floats with `assert_eq!`, which checks for exact equality. That deserves a
moment of suspicion. Try this throwaway test:

```rust
#[test]
fn floating_point_surprise() {
    assert_eq!(0.1 + 0.2, 0.3);
}
```

```text
thread 'tests::floating_point_surprise' panicked at src/lib.rs:31:9:
assertion `left == right` failed
  left: 0.30000000000000004
 right: 0.3
```

Floats are stored in binary, and most decimal fractions, including `0.1` and `0.2`, have no exact
binary form. Each one is stored as the nearest value that fits, and the tiny errors add up.

Our tests are safe for now. Whole numbers like `12.0`, `6.0` and `72.0` *are* stored exactly, and
adding or multiplying them gives exact results as long as they stay reasonably small. Once your
values or results are fractions, compare them with a tolerance instead:

```rust
assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
```

`assert!` checks that a condition is true, and `abs()` gives the distance between the two numbers
without the sign.

> **Coming from Go:** in Go, `0.1 + 0.2 == 0.3` written with constants is true, because Go works out
> constant expressions with extra precision. Rust does all float arithmetic in `f64`, so the
> surprise shows up even with literals.

Delete the throwaway test before you carry on.

## Refactor

Look at the signatures: `perimeter(f64, f64)` and `area(f64, f64)`. Which shape are they for? Their
names don't say, and two bare `f64`s carry no meaning of their own. Nothing stops a caller from
passing a circle's radius twice and trusting whatever comes back.

Let's make a type for it. A **struct** groups named values, called **fields**, into a new type:

```rust
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
```

Fields are private by default, like everything else in Rust. Marking them `pub` lets users of our
library create a `Rectangle` and read its fields.

Change the tests first, as usual:

```rust
#[test]
fn perimeter_of_a_rectangle() {
    let rectangle = Rectangle {
        width: 10.0,
        height: 10.0,
    };

    let got = perimeter(&rectangle);
    let want = 40.0;

    assert_eq!(got, want);
}

#[test]
fn area_of_a_rectangle() {
    let rectangle = Rectangle {
        width: 12.0,
        height: 6.0,
    };

    let got = area(&rectangle);
    let want = 72.0;

    assert_eq!(got, want);
}
```

You create a struct value by naming the type and giving every field a value. The field names are
required, so `Rectangle { width: 12.0, height: 6.0 }` can't be misread the way `(12.0, 6.0)` can.
As with the slices in the last chapter, the functions only need to look at the rectangle, so we lend
it to them with `&`.

Run the tests to see what the compiler thinks:

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> src/lib.rs:25:19
   |
25 |         let got = perimeter(&rectangle);
   |                   ^^^^^^^^^------------
   |                            ||
   |                            |expected `f64`, found `&Rectangle`
   |                            argument #2 of type `f64` is missing
   |
note: function defined here
  --> src/lib.rs:6:8
   |
 6 | pub fn perimeter(width: f64, height: f64) -> f64 {
   |        ^^^^^^^^^ ----------  -----------
```

Now update the functions. You read a field with a dot:

```rust
pub fn perimeter(rectangle: &Rectangle) -> f64 {
    2.0 * (rectangle.width + rectangle.height)
}

pub fn area(rectangle: &Rectangle) -> f64 {
    rectangle.width * rectangle.height
}
```

Green again. The signatures now say exactly what they work on. The code is in
[v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v3).

## Circles

Next requirement: the area of a circle.

### Write the test first

```rust
#[test]
fn area_of_a_circle() {
    let circle = Circle { radius: 10.0 };

    let got = area(&circle);
    let want = 314.1592653589793;

    assert_eq!(got, want);
}
```

### Try to run the test

```text
error[E0422]: cannot find struct, variant or union type `Circle` in this scope
  --> src/lib.rs:46:22
   |
46 |         let circle = Circle { radius: 10.0 };
   |                      ^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

Define the type:

```rust
pub struct Circle {
    pub radius: f64,
}
```

```text
error[E0308]: mismatched types
  --> src/lib.rs:52:24
   |
52 |         let got = area(&circle);
   |                   ---- ^^^^^^^ expected `&Rectangle`, found `&Circle`
   |                   |
   |                   arguments to this function are incorrect
```

`area` only knows rectangles. Some languages let you declare a second `area` that takes a `Circle`
and pick the right one by the argument's type. That's called **overloading**, and Rust doesn't have
it:

```rust
pub fn area(circle: &Circle) -> f64 {
    0.0
}
```

```text
error[E0428]: the name `area` is defined multiple times
  --> src/lib.rs:18:1
   |
14 | pub fn area(rectangle: &Rectangle) -> f64 {
   | ----------------------------------------- previous definition of the value `area` here
...
18 | pub fn area(circle: &Circle) -> f64 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `area` redefined here
```

We could pick different names, `rectangle_area` and `circle_area`, but that gets clumsy fast. The
better answer is a **method**.

### Methods

A method is a function that belongs to a type and is called on a value of that type with a dot.
You've used plenty already: `numbers.iter()`, `repeated.push('a')`, `numbers.is_empty()`. Each type
has its own set of methods, so `Rectangle` and `Circle` can both have one named `area` without
getting in each other's way.

Change the tests to call methods (delete the second `area` function too):

```rust
#[test]
fn area_of_a_rectangle() {
    let rectangle = Rectangle {
        width: 12.0,
        height: 6.0,
    };

    let got = rectangle.area();
    let want = 72.0;

    assert_eq!(got, want);
}

#[test]
fn area_of_a_circle() {
    let circle = Circle { radius: 10.0 };

    let got = circle.area();
    let want = 314.1592653589793;

    assert_eq!(got, want);
}
```

```text
error[E0599]: no method named `area` found for struct `Rectangle` in the current scope
  --> src/lib.rs:42:29
   |
 1 | pub struct Rectangle {
   | -------------------- method `area` not found for this struct
...
42 |         let got = rectangle.area();
   |                             ^^^^ method not found in `Rectangle`

error[E0599]: no method named `area` found for struct `Circle` in the current scope
  --> src/lib.rs:52:26
   |
 6 | pub struct Circle {
   | ----------------- method `area` not found for this struct
...
52 |         let got = circle.area();
   |                          ^^^^ method not found in `Circle`
```

The compiler is precise as always: neither type has a method called `area` yet. It even points at the
struct definitions, which is where methods get added.

### Make it compile, then watch it fail

Methods live in an `impl` block for their type. Replace the `area` function with one stub per type:

```rust
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn area(&self) -> f64 {
        0.0
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        0.0
    }
}
```

A method looks like a function whose first parameter is `self`, the value the method was called
on. `&self` means the method **borrows** that value: it can read the fields but not change them, and
the caller keeps the value. When you write `rectangle.area()`, Rust lends `rectangle` to the method
for you, so you don't need to write `(&rectangle).area()`.

> **Coming from Go:** Go puts the receiver before the method name, `func (r Rectangle) Area()`, and
> lets you name it. Rust methods go inside an `impl` block and the receiver is always called `self`.
> `&self` is the usual choice for reading. A method that changes the value takes `&mut self`, and
> you'll see that in a later chapter.

```text
running 3 tests
test tests::perimeter_of_a_rectangle ... ok
test tests::area_of_a_circle ... FAILED
test tests::area_of_a_rectangle ... FAILED

---- tests::area_of_a_circle stdout ----

thread 'tests::area_of_a_circle' panicked at src/lib.rs:63:9:
assertion `left == right` failed
  left: 0.0
 right: 314.1592653589793

---- tests::area_of_a_rectangle stdout ----

thread 'tests::area_of_a_rectangle' panicked at src/lib.rs:53:9:
assertion `left == right` failed
  left: 0.0
 right: 72.0
```

### Write enough code to make it pass

Inside a method, you reach the fields through `self`:

```rust
impl Rectangle {
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}
```

That fixes the rectangle. For the circle we need π, which the standard library provides as
[`std::f64::consts::PI`](https://doc.rust-lang.org/std/f64/consts/constant.PI.html). Bring it into
scope with `use` at the top of the file:

```rust
use std::f64::consts::PI;
```

```rust
impl Circle {
    pub fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}
```

All green. Notice how `assert_eq!` printed `314.1592653589793` earlier: Rust's Debug format shows a
float with as many digits as it takes to identify it exactly, so you never have to choose a
precision for your failure messages.

`perimeter` is still a plain function. That's fine for now. Turning it into a method is a good
exercise for later.

The code is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v4).

## Refactor

The two area tests do the same thing: take a shape, ask for its area, compare. A helper would make
that clearer:

```rust
#[track_caller]
fn check_area(shape: ???, want: f64) {
    let got = shape.area();

    assert_eq!(got, want);
}
```

But what type goes in place of `???`? We want "anything that has an area": rectangles and circles
should be accepted, and a `String` should be rejected by the compiler. That's exactly what a
**trait** expresses. A trait is a named set of methods that a type promises to provide. Let's write
the helper as if we already had a trait called `Shape`:

```rust
#[test]
fn area_of_a_rectangle() {
    let rectangle = Rectangle {
        width: 12.0,
        height: 6.0,
    };

    check_area(&rectangle, 72.0);
}

#[test]
fn area_of_a_circle() {
    let circle = Circle { radius: 10.0 };

    check_area(&circle, 314.1592653589793);
}

#[track_caller]
fn check_area(shape: &dyn Shape, want: f64) {
    let got = shape.area();

    assert_eq!(got, want);
}
```

`&dyn Shape` reads as "a reference to some type that implements `Shape`". More on the `dyn` in a
moment.

```text
error[E0405]: cannot find trait `Shape` in this scope
  --> src/lib.rs:63:31
   |
63 |     fn check_area(shape: &dyn Shape, want: f64) {
   |                               ^^^^^ not found in this scope
```

Declare the trait. It lists the method signatures, without bodies:

```rust
pub trait Shape {
    fn area(&self) -> f64;
}
```

```text
error[E0277]: the trait bound `Rectangle: Shape` is not satisfied
  --> src/lib.rs:56:20
   |
56 |         check_area(&rectangle, 72.0);
   |                    ^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `Shape` is not implemented for `Rectangle`
  --> src/lib.rs:7:1
   |
 7 | pub struct Rectangle {
   | ^^^^^^^^^^^^^^^^^^^^
help: this trait has no implementations, consider adding one
  --> src/lib.rs:3:1
   |
 3 | pub trait Shape {
   | ^^^^^^^^^^^^^^^
   = note: required for the cast from `&Rectangle` to `&dyn Shape`
```

Interesting! `Rectangle` has an `area(&self) -> f64` method, exactly what `Shape` asks for, and it's
*still* not a `Shape`. In Rust, a type implements a trait only when you say so, with an
`impl Trait for Type` block. Move the `area` methods into such blocks:

```rust
use std::f64::consts::PI;

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

pub fn perimeter(rectangle: &Rectangle) -> f64 {
    2.0 * (rectangle.width + rectangle.height)
}
```

The methods inside `impl Shape for …` don't need `pub`: they're as public as the trait. Code outside
the crate can call `rectangle.area()` once it imports the trait with `use structs::Shape;`, because a
trait's methods are only available where the trait is in scope.

The tests pass. The code is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v5).

### Saying it out loud

That explicit `impl Shape for Rectangle` is the big difference from interfaces in Go.

> **Coming from Go:** a Go type satisfies an interface automatically, just by having the right
> methods. A Rust type implements a trait only through an `impl` block. You lose a little
> convenience and gain clarity: the code states which types are shapes, a method that merely
> happens to be called `area` can't make a type a `Shape` by accident, and when an implementation is
> missing, the compiler says so right where the type is defined.

### Decoupling

`check_area` was written once and works for every shape, including ones that don't exist yet. It
asks for a single ability, an area, and nothing more. Depending on the least you need is the heart
of programming with traits, and it's what makes code easy to test: later in the book, the same trick
lets us hand a function a fake clock or an in-memory store instead of the real thing.

### `dyn Shape` or `impl Shape`?

There are two ways to write "any shape" as a parameter:

```rust
fn check_area(shape: &dyn Shape, want: f64)   // a trait object
fn check_area(shape: &impl Shape, want: f64)  // a generic function
```

- With `&impl Shape`, the compiler creates a separate copy of the function for every concrete type
  you call it with: one for `Rectangle`, one for `Circle`. Each copy knows exactly which `area` to
  call. This is called **static dispatch**.
- With `&dyn Shape`, there's one compiled function. The reference carries a small table that tells
  it, at runtime, which `area` belongs to the value it was given. This is **dynamic dispatch**.

For our helper, both work equally well. The difference matters when you want to put *different*
shapes in the same collection, and that's what we're about to do.

## Table-driven tests

When several tests share the same steps and differ only in their data, you can write the data as a
**table**: a list of cases, checked by one loop. Adding a case is then a single entry in the list.

Each case needs a shape and the area we expect. Rust has no anonymous structs, so we declare a small
struct for the cases. You can declare it right inside the test function, where it's visible to
nothing else.

A first attempt might give the struct a field of type `dyn Shape`:

```rust
struct AreaTest {
    shape: dyn Shape,
    want: f64,
}
```

```text
error[E0277]: the size for values of type `(dyn Shape + 'static)` cannot be known at compilation time
  --> src/lib.rs:52:20
   |
52 |             shape: dyn Shape,
   |                    ^^^^^^^^^ doesn't have a size known at compile-time
   |
   = help: the trait `Sized` is not implemented for `(dyn Shape + 'static)`
   = note: only the last field of a struct may have a dynamically sized type
   = help: change the field's type to have a statically known size
help: borrowed types always have a statically known size
   |
52 |             shape: &dyn Shape,
   |                    +
help: the `Box` type always has a statically known size and allocates its contents in the heap
   |
52 |             shape: Box<dyn Shape>,
   |                    ++++         +
```

A `Rectangle` takes up 16 bytes (two `f64`s) and a `Circle` takes 8. Rust has to know how big each
`AreaTest` is, and "some shape" could be any size. The compiler suggests two ways out, and both
store a **pointer** to the shape instead of the shape itself, since a pointer always has the same
size.

[`Box`](https://doc.rust-lang.org/std/boxed/struct.Box.html) is the simplest. `Box::new(value)` moves
a value onto the heap and gives you an owning pointer to it. A `Box<dyn Shape>` is "some shape on the
heap", and one array can hold boxes of rectangles and circles side by side:

```rust
#[test]
fn area_of_shapes() {
    struct AreaTest {
        shape: Box<dyn Shape>,
        want: f64,
    }

    let area_tests = [
        AreaTest {
            shape: Box::new(Rectangle {
                width: 12.0,
                height: 6.0,
            }),
            want: 72.0,
        },
        AreaTest {
            shape: Box::new(Circle { radius: 10.0 }),
            want: 314.1592653589793,
        },
    ];

    for test in area_tests {
        assert_eq!(test.shape.area(), test.want);
    }
}
```

This replaces both area tests and the helper. The `for` loop goes through the cases one by one, and
each case is a small, self-describing record. Because Rust insists on field names, it's always clear
which number is the width and which is the expected area.

A table pays off when many cases share one recipe, as our shapes do. When each check needs its own
setup or its own kind of assertion, a table only gets in the way, and separate tests read better.

The code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v6).

## Triangles

Time to put the table to work with a third shape: a triangle with a base of 12 and a height of 6,
whose area is 36.

### Write the test first

Add one entry to the table:

```rust
AreaTest {
    shape: Box::new(Triangle {
        base: 12.0,
        height: 6.0,
    }),
    want: 36.0,
},
```

### Try to run the test

```text
error[E0422]: cannot find struct, variant or union type `Triangle` in this scope
  --> src/lib.rs:69:33
   |
69 |                 shape: Box::new(Triangle {
   |                                 ^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

```rust
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}
```

```text
error[E0277]: the trait bound `Triangle: Shape` is not satisfied
  --> src/lib.rs:74:24
   |
74 |                   shape: Box::new(Triangle {
   |  ________________________^
75 | |                     base: 12.0,
76 | |                     height: 6.0,
77 | |                 }),
   | |__________________^ unsatisfied trait bound
   |
help: the trait `Shape` is not implemented for `Triangle`
  --> src/lib.rs:28:1
   |
28 | pub struct Triangle {
   | ^^^^^^^^^^^^^^^^^^^
help: the following other types implement trait `Shape`
  --> src/lib.rs:12:1
   |
12 | impl Shape for Rectangle {
   | ^^^^^^^^^^^^^^^^^^^^^^^^ `Rectangle`
...
22 | impl Shape for Circle {
   | ^^^^^^^^^^^^^^^^^^^^^ `Circle`
   = note: required for the cast from `Box<Triangle>` to `Box<(dyn Shape + 'static)>`
```

A triangle can't go into a box of shapes until it is one. The compiler even lists the types that do
implement `Shape`. Add a stub implementation:

```rust
impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.0
    }
}
```

```text
---- tests::area_of_shapes stdout ----

thread 'tests::area_of_shapes' panicked at src/lib.rs:89:13:
assertion `left == right` failed
  left: 0.0
 right: 36.0
```

### Write enough code to make it pass

Half the base times the height:

```rust
impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }
}
```

Green. The code is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v7).

## Refactor

The implementation is fine. The tests can be better.

### Make failures easy to diagnose

Look at the failure we just had. It points at line 89, the `assert_eq!` inside the loop, and that's
the same line for every case in the table. Today that's no problem, since the triangle is the only
thing that changed. Come back to a big table in a few months, though, and `left: 0.0, right: 36.0`
leaves you counting entries to find the culprit.

So let's give each case a **name** and put it in the failure message. While we're at it, we'll rename
`want` to `has_area`, so each entry reads like a statement: this rectangle *has area* 72.

It would also help to see the shape itself. `{:?}` prints a value with its Debug format, so let's try
that:

```rust
assert_eq!(got, test.has_area, "{}: {:?}", test.name, test.shape);
```

```text
error[E0277]: `dyn Shape` doesn't implement `Debug`
  --> src/lib.rs:95:67
   |
95 |             assert_eq!(got, test.has_area, "{}: {:?}", test.name, test.shape);
   |                                                 ----              ^^^^^^^^^^ `dyn Shape` cannot be formatted using `{:?}` because it doesn't implement `Debug`
   |                                                 |
   |                                                 required by this formatting parameter
```

Our shapes don't know how to print themselves, and through a `dyn Shape` the compiler can't assume
that any of them can. We can make Debug part of what it means to be a shape. Writing
`trait Shape: Debug` says "every `Shape` must also implement `Debug`". `Debug` is called a
**supertrait** of `Shape`:

```rust
use std::fmt::Debug;

pub trait Shape: Debug {
    fn area(&self) -> f64;
}
```

```text
error[E0277]: `Rectangle` doesn't implement `Debug`
  --> src/lib.rs:13:16
   |
13 | impl Shape for Rectangle {
   |                ^^^^^^^^^ the trait `Debug` is not implemented for `Rectangle`
   |
note: required by a bound in `Shape`
  --> src/lib.rs:4:18
   |
 4 | pub trait Shape: Debug {
   |                  ^^^^^ required by this bound in `Shape`
help: consider annotating `Rectangle` with `#[derive(Debug)]`
   |
 8 + #[derive(Debug)]
 9 | pub struct Rectangle {
   |
```

(The same error appears for `Circle` and `Triangle`.) The compiler suggests the fix. `#[derive(Debug)]`
asks the compiler to write the `Debug` implementation for us, printing the type name and every
field. You'll put `derive` on most of your structs. Other traits it can write for you include
`Clone`, `PartialEq` (so `==` and `assert_eq!` work on your type) and `Default`.

Add the attribute to each of the three structs:

```rust
#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
```

With `Circle` and `Triangle` done the same way, everything compiles again. Here's the finished table
test:

```rust
#[test]
fn area_of_shapes() {
    struct AreaTest {
        name: &'static str,
        shape: Box<dyn Shape>,
        has_area: f64,
    }

    let area_tests = [
        AreaTest {
            name: "Rectangle",
            shape: Box::new(Rectangle {
                width: 12.0,
                height: 6.0,
            }),
            has_area: 72.0,
        },
        AreaTest {
            name: "Circle",
            shape: Box::new(Circle { radius: 10.0 }),
            has_area: 314.1592653589793,
        },
        AreaTest {
            name: "Triangle",
            shape: Box::new(Triangle {
                base: 12.0,
                height: 6.0,
            }),
            has_area: 36.0,
        },
    ];

    for test in area_tests {
        let got = test.shape.area();

        assert_eq!(got, test.has_area, "{}: {:?}", test.name, test.shape);
    }
}
```

The `name` field has the type `&'static str`, a string literal that's always there, as you saw in
Hello World.

Check the new message by breaking a case on purpose. Change the rectangle's `has_area` to `72.1`:

```text
---- tests::area_of_shapes stdout ----

thread 'tests::area_of_shapes' panicked at src/lib.rs:99:13:
assertion `left == right` failed: Rectangle: Rectangle { width: 12.0, height: 6.0 }
  left: 72.0
 right: 72.1
```

Now the message tells you which case failed and what the input was, without opening the test file.
Put the `72.0` back.

> **Coming from Go:** there's no `t.Run`, so the whole table is a single test called
> `tests::area_of_shapes`. Two consequences: the case name has to go into the assertion message, as
> above, and the first failing case panics and ends the test, so later cases don't run until you fix
> it. You can still pick tests by name: `cargo test area` runs every test whose name contains
> `area`. If you need each case to be reported on its own, write a separate `#[test]` function per
> case.

The code is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/structs/v8).

## Wrapping up

A small geometry library, built one failing test at a time, gave us Rust's main tools for modelling
a domain.

### Rust

- **`f64`** is the everyday floating-point type. Rust never mixes integers and floats in arithmetic,
  and comparing computed floats needs a tolerance.
- **Structs** bundle named fields into a type: `pub struct Rectangle { pub width: f64, … }`. Values
  are built with the field names spelled out, and fields are private unless marked `pub`.
- **Methods** live in `impl` blocks and take `&self` to borrow the value they're called on.
- A **trait** names a set of methods. A type implements it **explicitly** with `impl Trait for Type`,
  and having a method with the right name isn't enough.
- `&dyn Trait` accepts any implementing type through **dynamic dispatch**, while `&impl Trait` makes a
  generic function with **static dispatch**. `Box<dyn Trait>` stores values of different types in one
  collection.
- **Supertraits** (`trait Shape: Debug`) require other traits, and `#[derive(Debug)]` writes common
  implementations for you.

### TDD

- **Table-driven tests** list cases as data and check them in one loop, which makes adding a case
  trivial. Use them when many cases go through the same steps.
- Give every case a name and print the name and the input on failure. A test is only as good as the
  message it gives you on a bad day.
- When the compiler rejects your code, it usually explains the fix. In this chapter it pointed us
  to `impl Shape for Triangle`, to `Box`, and to `#[derive(Debug)]`.

Traits are the backbone of Rust, and you've been relying on them all along: `assert_eq!` works on a
value because its type implements `PartialEq` and `Debug`, `for` loops work because of
`IntoIterator`, and `println!("{}")` works because of `Display`. Whenever something works for some
types but not for others, there's usually a trait behind it, and you can implement it for your own
types too.
