# Reflection

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection)**

Here's a puzzle: write a function `walk(x, f)` that takes some value `x` and calls `f` once for
every string it can find inside `x`, however deeply the strings are buried in structs, lists, maps
and so on.

In Go this is a classic exercise in **reflection**: the program looks at a value *while it runs*,
asks "are you a struct? how many fields do you have? is this field a string?", and acts on the
answers.

So let's be upfront: **Rust has no runtime reflection.** Once a Rust program is compiled, a struct is
just bytes in memory. There's no table of field names and field types that you could ask about at
runtime, and you can't loop over the fields of an arbitrary struct.

That's a deliberate trade. Everything about types is settled while compiling, so there's no runtime
cost and no "I didn't expect *that* type" surprise at 3 a.m. The Rust way to get the same result is
to do the work **at compile time**:

- A **trait** describes what a type can do, here "show me your strings". Each type implements it.
- **Generic implementations** cover whole families of types at once: every `Vec<T>`, every
  `Option<T>`, every `Box<T>`.
- **Macros** write the repetitive implementations for you. Real crates like serde go one step
  further with `#[derive(...)]`.

We'll keep the goal and the tests from the Go version, so you can see how the same test cases drive
a very different design. Along the way you'll meet trait objects, blanket implementations,
`?Sized`, const generics, and `macro_rules!`.

## Write the test first

We'll call `walk` with a struct that has one string field, and pass a closure that records every
string it's called with. To start, we only check that it was called once:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct Named {
        name: String,
    }

    #[test]
    fn walks_a_struct_with_one_string_field() {
        // given
        let expected = "Chris";
        let x = Named {
            name: expected.to_string(),
        };
        let mut got = Vec::new();

        // when
        walk(&x, &mut |input| got.push(input.to_string()));

        // then
        assert_eq!(got.len(), 1, "wrong number of function calls");
    }
}
```

The closure is our spy. It captures `got` and pushes a copy of each string into it, so it changes
what it captured, which makes it an `FnMut` closure. You saw closures as spies in the Mocking
chapter. Rust has no anonymous structs, so even this first test needs a named type, `Named`.

## Try to run the test

```text
error[E0425]: cannot find function `walk` in this scope
  --> src/lib.rs:19:9
   |
19 |         walk(&x, &mut |input| got.push(input.to_string()));
   |         ^^^^ not found in this scope
```

## Make it compile, then watch it fail

What type should `x` have? `walk` is supposed to accept *anything*. The obvious attempt is a
generic type parameter, and then we look for the field:

```rust
pub fn walk<T>(x: &T, f: &mut dyn FnMut(&str)) {
    f(&x.name);
}
```

```text
error[E0609]: no field `name` on type `&T`
 --> src/lib.rs:2:10
  |
1 | pub fn walk<T>(x: &T, f: &mut dyn FnMut(&str)) {
  |             - type parameter 'T' declared here
2 |     f(&x.name);
  |          ^^^^ unknown field
```

This is the heart of the matter. A generic `T` promises nothing, so inside `walk` the compiler
lets you do nothing with it: no fields, no methods. There's no way to ask a `T` what it looks like.
In Rust, what you can do with a value is decided by the **traits** it implements. So instead of
asking, we *require*: `x` must be something that knows how to walk itself.

```rust
/// A value whose strings can be visited one by one.
pub trait Walk {
    /// Calls `f` for every string inside `self`.
    fn walk(&self, f: &mut dyn FnMut(&str));
}

/// Calls `f` for every string inside `x`.
pub fn walk(x: &dyn Walk, f: &mut dyn FnMut(&str)) {
    x.walk(f);
}
```

Two types here need explaining:

- `&dyn Walk` is a **trait object**: a reference to *some* value whose type implements `Walk`,
  without saying which type. At runtime it carries a pointer to the value plus a small table of
  that type's `Walk` methods. It's the closest thing Rust has to Go's `interface{}`, except that it
  carries a promise: whatever it is, you can walk it.
- `&mut dyn FnMut(&str)` is the same idea for the callback: a mutable reference to any closure that
  takes a `&str`. It's `&mut` because calling an `FnMut` closure may change what it captured.

Why not a generic `F: FnMut(&str)` for the callback, as you may have seen elsewhere? A trait whose
methods are generic can't be used as a `dyn` trait object, and we'll need `dyn Walk` in a moment.

> **Coming from Go:** Go's `walk(x interface{}, fn func(string))` accepts any value and finds out
> at runtime what it got. Rust's `walk(x: &dyn Walk, …)` accepts any value *that implements
> `Walk`*, and the compiler checks that at every call site.

Run the test:

```text
error[E0277]: the trait bound `tests::Named: Walk` is not satisfied
  --> src/lib.rs:30:14
   |
30 |         walk(&x, &mut |input| got.push(input.to_string()));
   |              ^^ unsatisfied trait bound
   |
help: the trait `Walk` is not implemented for `tests::Named`
  --> src/lib.rs:16:5
   |
16 |     struct Named {
   |     ^^^^^^^^^^^^
help: this trait has no implementations, consider adding one
  --> src/lib.rs:2:1
   |
 2 | pub trait Walk {
   | ^^^^^^^^^^^^^^
   = note: required for the cast from `&tests::Named` to `&dyn Walk`
```

Right: `Named` doesn't implement `Walk`. Since `Named` is a type that only exists in our test, the
implementation lives in the test module too, next to the struct. That's how it'll work for real
users as well: the library defines the trait, and every type that wants to be walked implements it.

We want the smallest thing that passes, so any string will do:

```rust
impl Walk for Named {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f("not the name you were looking for");
    }
}
```

The test passes.

## Write the test first

Now check *what* the closure was called with. Add this to the end of the test:

```rust
assert_eq!(got[0], expected);
```

## Try to run the test

```text
thread 'tests::walks_a_struct_with_one_string_field' panicked at src/lib.rs:40:9:
assertion `left == right` failed
  left: "not the name you were looking for"
 right: "Chris"
```

## Write enough code to make it pass

```rust
impl Walk for Named {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(&self.name);
    }
}
```

`&self.name` borrows the `String` field, and Rust turns the `&String` into the `&str` the closure
expects.

## Refactor

We're going to try lots of different inputs and check the list of strings each time. That's a job
for a table of test cases. There's a catch, though: every case has a value of a *different type*,
and a `Vec` can only hold one type.

Trait objects solve that. `Box<dyn Walk>` is an owned box holding any value that implements
`Walk`, so `Box<Named>`, `Box<Person>` and so on all fit into the same field:

```rust
struct Case {
    name: &'static str,
    input: Box<dyn Walk>,
    expected_calls: Vec<&'static str>,
}

#[test]
fn walks_every_string() {
    let cases = vec![Case {
        name: "struct with one string field",
        input: Box::new(Named {
            name: "Chris".to_string(),
        }),
        expected_calls: vec!["Chris"],
    }];

    for case in cases {
        let mut got = Vec::new();

        walk(case.input.as_ref(), &mut |input| {
            got.push(input.to_string())
        });

        assert_eq!(got, case.expected_calls, "{}", case.name);
    }
}
```

- `case.input.as_ref()` borrows the value inside the box as a `&dyn Walk`.
- `assert_eq!` can compare a `Vec<String>` with a `Vec<&str>` directly.
- The extra arguments to `assert_eq!` form a custom message. When a case fails, its `name` tells
  you which one. Unlike Go's `t.Run`, the loop stops at the first failing case, so keep each case
  small.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v1).

## A struct with two string fields

### Write the test first

```rust
Case {
    name: "struct with two string fields",
    input: Box::new(NameAndCity {
        name: "Chris".to_string(),
        city: "London".to_string(),
    }),
    expected_calls: vec!["Chris", "London"],
},
```

with a new test type:

```rust
struct NameAndCity {
    name: String,
    city: String,
}
```

### Try to run the test

You know this one already: `the trait bound NameAndCity: Walk is not satisfied`. Every type we want
to walk needs an implementation.

### Write enough code to make it pass

```rust
impl Walk for NameAndCity {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(&self.name);
        f(&self.city);
    }
}
```

### Refactor

Look at what a struct's implementation decides: "this field is a string, so pass it to `f`". That
decision belongs to the *field's type*, not to every struct that happens to contain a string. So
let `String` walk itself:

```rust
impl Walk for String {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(self);
    }
}
```

and let every struct simply walk each of its fields:

```rust
impl Walk for NameAndCity {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.name.walk(f);
        self.city.walk(f);
    }
}
```

Change `Named` the same way. From now on, a struct's implementation follows one mechanical rule:
**walk every field, in order**, and let each field's type decide what walking means. Keep that rule
in mind, because it'll pay off at the end of the chapter.

## A field that isn't a string

### Write the test first

```rust
Case {
    name: "struct with non string field",
    input: Box::new(NameAndAge {
        name: "Chris".to_string(),
        age: 33,
    }),
    expected_calls: vec!["Chris"],
},
```

```rust
struct NameAndAge {
    name: String,
    age: u32,
}

impl Walk for NameAndAge {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.name.walk(f);
        self.age.walk(f);
    }
}
```

We follow our rule and walk *every* field, including `age`.

### Try to run the test

```text
error[E0599]: no method named `walk` found for type `u32` in the current scope
  --> src/lib.rs:52:22
   |
52 |             self.age.walk(f);
   |                      ^^^^ method not found in `u32`
   |
   = help: items from traits can only be used if the trait is implemented and in scope
note: `Walk` defines an item `walk`, perhaps you need to implement it
  --> src/lib.rs:2:1
   |
 2 | pub trait Walk {
   | ^^^^^^^^^^^^^^
```

### Write enough code to make it pass

Numbers contain no strings, so walking one does nothing:

```rust
impl Walk for u32 {
    fn walk(&self, _f: &mut dyn FnMut(&str)) {}
}
```

The tests pass. Yes, you can implement your own trait for a type from the standard library, as long
as the trait is yours.

> **Coming from Go:** the Go version checks each field's `Kind()` at runtime and skips anything
> that isn't a string. Here the same decision is made by the type system: `String` has an
> implementation that calls `f`, and `u32` has one that doesn't. If you pass a type nobody has
> thought about, you get a compile error rather than a silently skipped field.

We only implemented `u32`, because that's the only number type a test needs. `i64`, `f64` and
friends would each need the same empty implementation.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v2).

## Nested structs

### Write the test first

What if a struct contains another struct? Let's add two types to the test module:

```rust
struct Person {
    name: String,
    profile: Profile,
}

struct Profile {
    age: u32,
    city: String,
}
```

and a case:

```rust
Case {
    name: "nested fields",
    input: Box::new(Person {
        name: "Chris".to_string(),
        profile: Profile {
            age: 33,
            city: "London".to_string(),
        },
    }),
    expected_calls: vec!["Chris", "London"],
},
```

### Try to run the test

```text
error[E0277]: the trait bound `Person: Walk` is not satisfied
   --> src/lib.rs:104:24
    |
104 |                   input: Box::new(Person {
    |  ________________________^
...
110 | |                 }),
    | |__________________^ unsatisfied trait bound
    |
help: the trait `Walk` is not implemented for `Person`
   --> src/lib.rs:60:5
    |
 60 |     struct Person {
    |     ^^^^^^^^^^^^^
    = help: the following other types implement trait `Walk`:
              NameAndAge
              NameAndCity
              String
              tests::Named
              u32
    = note: required for the cast from `Box<Person>` to `Box<(dyn Walk + 'static)>`
```

### Write enough code to make it pass

Follow the rule, for both types:

```rust
impl Walk for Person {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.name.walk(f);
        self.profile.walk(f);
    }
}

impl Walk for Profile {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.age.walk(f);
        self.city.walk(f);
    }
}
```

That's it, and the test passes. `Person` walks its `profile` field, and `Profile` knows how to walk
itself. The recursion that the Go version had to write explicitly, with `walk` calling itself, is
spread across the implementations here. Each type only knows about its own fields.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v3).

## Pointers

Rust's references and boxes are never null, and which kind of pointer you use depends on the job:
a `Box<T>` owns a value on the heap, a reference `&T` borrows one, and `Option<T>` stands for
"maybe there's nothing here". Our `walk` should see through all of them.

### Write the test first

```rust
Case {
    name: "pointers to things",
    input: Box::new(Box::new(Person {
        name: "Chris".to_string(),
        profile: Profile {
            age: 33,
            city: "London".to_string(),
        },
    })),
    expected_calls: vec!["Chris", "London"],
},
```

The outer `Box` is the one every case needs for the table. The inner `Box<Person>` is the value
under test.

### Try to run the test

```text
error[E0277]: the trait bound `Box<Person>: Walk` is not satisfied
   --> src/lib.rs:135:24
    |
135 |                   input: Box::new(Box::new(Person {
    |  ________________________^
...
141 | |                 })),
    | |___________________^ the trait `Walk` is not implemented for `Box<Person>`
    |
    = help: the following other types implement trait `Walk`:
              NameAndAge
              NameAndCity
              Person
              Profile
              String
              tests::Named
              u32
    = note: required for the cast from `Box<Box<Person>>` to `Box<(dyn Walk + 'static)>`
```

### Write enough code to make it pass

We could write `impl Walk for Box<Person>`, and then another one for `Box<Profile>`, and so on
forever. Instead, we write **one generic implementation for all of them**:

```rust
impl<T: Walk> Walk for Box<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}
```

Read it as: *for any type `T` that implements `Walk`, `Box<T>` implements `Walk` too.* An
implementation like this, which covers a whole family of types, is often called a **blanket
implementation**, and it's one of the most useful tools in Rust. The standard library is full of
them.

Inside, `self` is a `&Box<T>`. One `*` gets to the `Box<T>`, the second one to the `T` inside it,
and we ask that `T` to walk itself.

### Write the test first

References are the other kind of pointer. A string literal is the simplest reference there is, a
`&'static str`:

```rust
Case {
    name: "references to things",
    input: Box::new("Chris"),
    expected_calls: vec!["Chris"],
},
```

### Try to run the test

```text
error[E0277]: the trait bound `&str: Walk` is not satisfied
   --> src/lib.rs:146:24
    |
146 |                 input: Box::new("Chris"),
    |                        ^^^^^^^^^^^^^^^^^ the trait `Walk` is not implemented for `&str`
    |
help: the trait `Walk` is implemented for `String`
   --> src/lib.rs:12:1
    |
 12 | impl Walk for String {
    | ^^^^^^^^^^^^^^^^^^^^
    = note: required for the cast from `Box<&str>` to `Box<(dyn Walk + 'static)>`
```

### Write enough code to make it pass

Two pieces: `str` itself should walk like a string, and a reference to anything walkable should
be walkable, the same blanket trick as for `Box`:

```rust
impl Walk for str {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(self);
    }
}

impl<T: Walk> Walk for &T {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}
```

```text
error[E0277]: the trait bound `&str: Walk` is not satisfied
   --> src/lib.rs:158:24
    |
158 |                 input: Box::new("Chris"),
    |                        ^^^^^^^^^^^^^^^^^ the trait `Sized` is not implemented for `str`
    |
help: the trait `Walk` is implemented for `str`
   --> src/lib.rs:34:1
    |
 34 | impl Walk for str {
    | ^^^^^^^^^^^^^^^^^
note: required for `&str` to implement `Walk`
   --> src/lib.rs:28:15
    |
 28 | impl<T: Walk> Walk for &T {
    |      -        ^^^^     ^^
    |      |
    |      unsatisfied trait bound implicitly introduced here
```

Close, but no. Most types have a size the compiler knows: a `u32` is 4 bytes, a `String` is
three machine words. `str` doesn't: it's "some number of bytes of text", and you only ever handle it
behind a pointer such as `&str` or `Box<str>`. Such types are called **dynamically sized**. Trait
objects like `dyn Walk` are dynamically sized too.

Every generic parameter silently comes with a `Sized` bound, which is what the note means by
"implicitly introduced". Our implementation doesn't need to know the size of `T`, because it only
works through a pointer to it, so we lift that bound with `?Sized`, which reads "may or may not be
sized". We do the same for `Box`, so that `Box<str>` and `Box<dyn Walk>` work as well:

```rust
impl<T: Walk + ?Sized> Walk for Box<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}

impl<T: Walk + ?Sized> Walk for &T {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}
```

The tests pass.

### Write the test first

A Go pointer can be `nil`. Rust says "there might be nothing here" with `Option`, so let's cover
both of its variants:

```rust
Case {
    name: "option with a value",
    input: Box::new(Some(Profile {
        age: 33,
        city: "London".to_string(),
    })),
    expected_calls: vec!["London"],
},
Case {
    name: "option without a value",
    input: Box::new(None::<Profile>),
    expected_calls: vec![],
},
```

`None` on its own doesn't say what it's a `None` *of*, so `None::<Profile>` spells it out.

### Try to run the test

By now the message should look familiar: ``the trait bound `Option<Profile>: Walk` is not
satisfied``.

### Write enough code to make it pass

```rust
impl<T: Walk> Walk for Option<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        if let Some(value) = self {
            value.walk(f);
        }
    }
}
```

`if let` runs its block only when the pattern matches. `None` contains nothing, so there's nothing
to walk.

> **Coming from Go:** the Go version has to check for a pointer and call `Elem()` to get at what it
> points to, and a `nil` pointer would make it panic. In Rust, "might be missing" is a different
> type, `Option`, and the compiler makes us handle the empty case.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v4).

## Slices and arrays

### Write the test first

```rust
Case {
    name: "slices",
    input: Box::new(vec![
        Profile {
            age: 33,
            city: "London".to_string(),
        },
        Profile {
            age: 34,
            city: "Reykjavík".to_string(),
        },
    ]),
    expected_calls: vec!["London", "Reykjavík"],
},
```

### Try to run the test

```text
error[E0277]: the trait bound `Vec<Profile>: Walk` is not satisfied
   --> src/lib.rs:184:24
    |
184 |                   input: Box::new(vec![
    |  ________________________^
...
193 | |                 ]),
    | |__________________^ the trait `Walk` is not implemented for `Vec<Profile>`
    |
    = help: the following other types implement trait `Walk`:
              &T
              Box<T>
              NameAndAge
              NameAndCity
              Option<T>
              Person
              Profile
              String
            and 3 others
```

### Write enough code to make it pass

The slice `[T]` is the type at the core of `Vec` and arrays: "some number of `T`s in a row". We
implement `Walk` for it once, and let `Vec` lend us its contents as a slice:

```rust
impl<T: Walk> Walk for [T] {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for item in self {
            item.walk(f);
        }
    }
}

impl<T: Walk> Walk for Vec<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.as_slice().walk(f);
    }
}
```

### Write the test first

Arrays next. The test is the same as the one for slices, with `[ … ]` instead of `vec![ … ]`:

```rust
Case {
    name: "arrays",
    input: Box::new([
        Profile {
            age: 33,
            city: "London".to_string(),
        },
        Profile {
            age: 34,
            city: "Reykjavík".to_string(),
        },
    ]),
    expected_calls: vec!["London", "Reykjavík"],
},
```

### Try to run the test

```text
error[E0277]: the trait bound `[Profile; 2]: Walk` is not satisfied
   --> src/lib.rs:212:24
    |
...
221 | |                 ]),
    | |__________________^ the trait `Walk` is not implemented for `[Profile; 2]`
    |
help: the trait `Walk` is implemented for `[T]`
   --> src/lib.rs:48:1
    |
 48 | impl<T: Walk> Walk for [T] {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An array's length is part of its type: `[Profile; 2]` and `[Profile; 3]` are different types, and
neither of them is the slice `[Profile]`.

### Write enough code to make it pass

So the implementation has to be generic over the length as well. That's what **const generics**
are for, a generic parameter that is a value rather than a type:

```rust
impl<T: Walk, const N: usize> Walk for [T; N] {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.as_slice().walk(f);
    }
}
```

One implementation, every array length. All three collection types share the single loop in the
slice implementation.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v5).

## Maps

### Write the test first

```rust
Case {
    name: "maps",
    input: Box::new(HashMap::from([("Cow", "Moo"), ("Sheep", "Baa")])),
    expected_calls: vec!["Moo", "Baa"],
},
```

### Try to run the test

```text
error[E0277]: the trait bound `std::collections::HashMap<&str, &str>: Walk` is not satisfied
   --> src/lib.rs:234:24
    |
234 |                 input: Box::new(HashMap::from([("Cow", "Moo"), ("Sheep", "Baa")])),
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Walk` is not implemented for `std::collections::HashMap<&str, &str>`
```

### Write enough code to make it pass

We walk the values of the map. The keys can be anything at all, so `K` gets no bound. (Add
`use std::collections::HashMap;` at the top of the file.)

```rust
impl<K, V: Walk> Walk for HashMap<K, V> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for value in self.values() {
            value.walk(f);
        }
    }
}
```

Run the tests. They pass. Run them again. And again. Sooner or later:

```text
thread 'tests::walks_every_string' panicked at src/lib.rs:254:13:
assertion `left == right` failed: maps
  left: ["Baa", "Moo"]
 right: ["Moo", "Baa"]
```

A `HashMap` doesn't keep its entries in any particular order. Rust's default hasher even picks a
random seed every time the program starts, which protects servers from attackers who craft keys
that all land in the same bucket. The order you get differs from one test run to the next.

A test that sometimes fails for no reason is worse than useless, so let's fix it right away.

### Refactor

The order isn't part of the behaviour we promise, so the test shouldn't check it. Take the map case
out of the table and give it a test of its own, which checks two things that *are* predictable: how
many strings came out, and that each expected one is among them.

```rust
#[test]
fn walks_every_value_of_a_map() {
    // given
    let a_map = HashMap::from([("Cow", "Moo"), ("Sheep", "Baa")]);

    // when
    let got = strings_in(&a_map);

    // then
    assert_length(&got, a_map.len());
    assert_contains(&got, "Moo");
    assert_contains(&got, "Baa");
}
```

The length check matters: a `walk` that visited every value twice would pass both `contains`
checks without complaint.

Building `got` is the same in every test, so it moves into a helper, together with the two new
assertions:

```rust
/// Walks `x` and returns every string it was called with, in order.
fn strings_in(x: &dyn Walk) -> Vec<String> {
    let mut got = Vec::new();
    walk(x, &mut |input| got.push(input.to_string()));
    got
}

#[track_caller]
fn assert_contains(haystack: &[String], needle: &str) {
    assert!(
        haystack.iter().any(|item| item == needle),
        "expected {haystack:?} to contain {needle:?} but it didn't"
    );
}

#[track_caller]
fn assert_length(got: &[String], want: usize) {
    assert_eq!(
        got.len(),
        want,
        "got {} values but expected {want}",
        got.len()
    );
}
```

The table loop uses `strings_in` too:

```rust
for case in cases {
    let got = strings_in(case.input.as_ref());

    assert_eq!(got, case.expected_calls, "{}", case.name);
}
```

We haven't seen the new assertion fail yet, so break the test on purpose. Change `"Baa"` to
`"Oink"`:

```text
thread 'tests::walks_every_value_of_a_map' panicked at src/lib.rs:260:9:
expected ["Moo", "Baa"] to contain "Oink" but it didn't
```

Clear enough. Put `"Baa"` back.

> **Tip:** another way to make the check order-independent is to sort `got` before comparing it
> with a sorted `want`. And if your program needs a predictable order, use a `BTreeMap`, which keeps
> its keys sorted.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v6).

## Channels

The standard library's channels from the Concurrency chapter can hold walkable values too. Walking
a channel's receiving end should walk every value that comes out of it.

### Write the test first

```rust
#[test]
fn walks_everything_sent_through_a_channel() {
    // given
    let (sender, receiver) = mpsc::channel();
    sender.send(profile(33, "Berlin")).unwrap();
    sender.send(profile(34, "Katowice")).unwrap();
    drop(sender);

    // when
    let got = strings_in(&receiver);

    // then
    assert_eq!(got, ["Berlin", "Katowice"]);
}

fn profile(age: u32, city: &str) -> Profile {
    Profile {
        age,
        city: city.to_string(),
    }
}
```

An `mpsc` channel has no size limit, so we can send both values before anyone receives them. No
thread is needed. Dropping the sender closes the channel. The test module needs
`use std::sync::mpsc;`, and the library needs `use std::sync::mpsc::Receiver;` for what comes next.

### Try to run the test

```text
error[E0277]: the trait bound `std::sync::mpsc::Receiver<Profile>: Walk` is not satisfied
   --> src/lib.rs:274:30
    |
274 |         let got = strings_in(&receiver);
    |                              ^^^^^^^^^ the trait `Walk` is not implemented for `std::sync::mpsc::Receiver<Profile>`
```

### Write enough code to make it pass

```rust
/// Walking a receiver takes every value out of the channel, until all senders are gone.
impl<T: Walk> Walk for Receiver<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for item in self.iter() {
            item.walk(f);
        }
    }
}
```

`iter()` hands out values until the channel is closed. Notice that walking a receiver *changes* it:
the values are taken out of the channel and are gone afterwards. That's the nature of a channel,
and worth a doc comment.

## Functions

The last thing the Go version walks is a function: call it, and walk what it returns.

### Write the test first

```rust
#[test]
fn walks_whatever_a_function_returns() {
    // given
    let a_function = || (profile(33, "Berlin"), profile(34, "Katowice"));

    // when
    let got = strings_in(&a_function);

    // then
    assert_eq!(got, ["Berlin", "Katowice"]);
}
```

A Rust function returns exactly one value, so a closure that wants to give back two profiles
returns a **tuple** of them.

### Try to run the test

```text
error[E0277]: the trait bound `{closure@src/lib.rs:283:26: 283:28}: Walk` is not satisfied
   --> src/lib.rs:286:30
    |
286 |         let got = strings_in(&a_function);
    |                              ^^^^^^^^^^^ the trait `Walk` is not implemented for closure `{closure@src/lib.rs:283:26: 283:28}`
```

### Make it compile, then watch it fail

Every closure has its own unique, unnameable type, so we need another blanket implementation: for
any `F` that can be called with no arguments and returns something walkable.

```rust
impl<F, R> Walk for F
where
    F: Fn() -> R,
    R: Walk,
{
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self().walk(f);
    }
}
```

```text
error[E0119]: conflicting implementations of trait `Walk` for type `Box<_>`
  --> src/lib.rs:95:1
   |
31 |   impl<T: Walk + ?Sized> Walk for Box<T> {
   |   -------------------------------------- first implementation here
...
95 | / impl<F, R> Walk for F
96 | | where
97 | |     F: Fn() -> R,
98 | |     R: Walk,
   | |____________^ conflicting implementation for `Box<_>`
```

This is a rule called **coherence**: for any type, there must be at most one implementation of a
trait, so the compiler never has to guess which one you meant. A `Box` holding a closure is itself
callable, so `Box<closure>` would match *both* blanket implementations. The same goes for `&T`.
Rust refuses to compile the ambiguity rather than picking one.

The usual way out is a small wrapper type, a **newtype**, that says explicitly "treat this as a
function to call":

```rust
/// Wraps a function so that walking it walks whatever the function returns.
pub struct Call<F>(pub F);

impl<F, R> Walk for Call<F>
where
    F: Fn() -> R,
    R: Walk,
{
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (self.0)().walk(f);
    }
}
```

`Call<F>` is a tuple struct with one field. `self.0` is that field, the function, and the
parentheses around it are needed so that Rust calls the field instead of looking for a method
named `0`. The test now wraps its closure: `strings_in(&Call(a_function))`.

```text
error[E0277]: the trait bound `(Profile, Profile): Walk` is not satisfied
   --> src/lib.rs:309:30
    |
309 |         let got = strings_in(&Call(a_function));
    |                              ^^^^^^^^^^^^^^^^^ the trait `Walk` is not implemented for `(Profile, Profile)`
    |
note: required for `Call<{closure@src/lib.rs:306:26: 306:28}>` to implement `Walk`
   --> src/lib.rs:91:12
    |
 91 | impl<F, R> Walk for Call<F>
    |            ^^^^     ^^^^^^^
...
 94 |     R: Walk,
    |        ---- unsatisfied trait bound introduced here
```

The compiler traces the problem through our generic implementation to the actual missing piece:
tuples.

### Write enough code to make it pass

```rust
impl<A: Walk, B: Walk> Walk for (A, B) {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.0.walk(f);
        self.1.walk(f);
    }
}
```

This covers pairs only. Tuples of three would need another implementation, and so on. The
standard library implements its own traits for tuples of up to twelve elements, using macros to
write all those implementations. Macros are where we're going next.

All tests pass.

The code so far is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v7).

## Cutting the boilerplate with a macro

Look at the five struct implementations in the test module. They're all the same: walk each field,
in order. Writing them by hand is boring, and boring code is where typos hide. Code that writes code
is what macros are for.

`macro_rules!` defines a macro by example: a pattern to match, and the code to produce:

```rust
/// Implements [`Walk`] for a struct by walking the listed fields, in order.
#[macro_export]
macro_rules! impl_walk_for_struct {
    ($type:ty { $($field:ident),* $(,)? }) => {
        impl $crate::Walk for $type {
            fn walk(&self, f: &mut dyn FnMut(&str)) {
                $( $crate::Walk::walk(&self.$field, f); )*
            }
        }
    };
}
```

- The pattern `$type:ty { $($field:ident),* $(,)? }` matches a type, then braces containing
  identifiers separated by commas, with an optional trailing comma. `$type` and `$field` are
  **metavariables**: `ty` means "a type", `ident` means "a name".
- `$( … ),*` repeats: it matches zero or more fields. In the output, `$( … )*` repeats the line
  once for each field that was matched.
- `$crate::Walk` always refers to the `Walk` of the crate that defines the macro, wherever the
  macro is used. Writing `$crate::Walk::walk(&self.name, f)` instead of `self.name.walk(f)` means
  the user doesn't even have to import the trait.
- `#[macro_export]` makes the macro usable from other crates. (The full version in the code also
  has a usage example in its doc comment. `cargo test` runs that example as a test, too.)

The struct implementations in the test module shrink to one line each:

```rust
struct Person {
    name: String,
    profile: Profile,
}

impl_walk_for_struct!(Person { name, profile });

struct Profile {
    age: u32,
    city: String,
}

impl_walk_for_struct!(Profile { age, city });
```

Do the same for `Named`, `NameAndCity` and `NameAndAge`, and run the tests. They're still green,
because the macro produces exactly the code we wrote by hand.

Our macro has a weakness: it walks the fields you *list*. Forget one, and it's silently skipped.
A misspelled field name does give you a compile error, but a missing one doesn't. A
**derive macro** wouldn't have that problem. Derive macros are the kind you use as
`#[derive(Debug)]`. They're *procedural* macros: small Rust programs that receive the struct's
definition as input at compile time, see every field, and generate the implementation. That's how
[serde](https://serde.rs) can turn any struct into JSON with a single `#[derive(Serialize)]`,
without any runtime reflection. Writing one needs its own crate of type `proc-macro`, usually with
the `syn` and `quote` crates, which is beyond this chapter. Now you know what's going on when you
use one.

The code so far is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reflection/v8).

## What about `Any`?

The standard library has a little bit of runtime type information in
[`std::any`](https://doc.rust-lang.org/std/any/). A `&dyn Any` can be asked "are you exactly this
type?", and [`type_name_of_val`](https://doc.rust-lang.org/std/any/fn.type_name_of_val.html)
gives you a type's name as a string, which is meant for debugging:

```rust
use std::any::{Any, type_name_of_val};

fn describe(x: &dyn Any) -> String {
    if let Some(text) = x.downcast_ref::<String>() {
        format!("a String: {text}")
    } else if let Some(number) = x.downcast_ref::<u32>() {
        format!("a u32: {number}")
    } else {
        "something I don't know".to_string()
    }
}

fn main() {
    println!("{}", describe(&"Chris".to_string()));
    println!("{}", describe(&33_u32));
    println!("{}", describe(&vec![1, 2, 3]));
    println!("{}", type_name_of_val(&vec![1, 2, 3]));
}
```

```text
a String: Chris
a u32: 33
something I don't know
alloc::vec::Vec<i32>
```

That's all, though. `Any` can only check against types you name in advance, and it can't list the
fields of a struct. It's occasionally handy, for example to inspect the payload of a panic, but it
can't do what Go's `reflect` package does.

## Wrapping up

### Rust

- There is **no runtime reflection**. Instead of inspecting values while the program runs, you
  describe behaviour with a trait and let each type implement it.
- **Blanket implementations** like `impl<T: Walk> Walk for Vec<T>` cover whole families of types
  at once, and they combine: a `Box<Vec<Option<Person>>>` is walkable without anyone writing code
  for that exact type.
- `?Sized` lets a generic parameter stand for types without a fixed size, such as `str` and
  `dyn Trait`. **Const generics** let you be generic over values, such as an array's length.
- **Coherence** means two implementations may never apply to the same type. A newtype like
  `Call<F>` is the standard way around a clash.
- **Trait objects** (`&dyn Walk`, `Box<dyn Walk>`) let one variable or one `Vec` hold values of
  different types that share a trait. That's what made our table test possible.
- `macro_rules!` generates repetitive code at compile time. Derive macros, like serde's, do the
  same from the struct definition itself.
- Our `walk` can't loop forever on a value that contains itself, the problem the Go version warns
  about. With the types we support, ownership doesn't allow such cycles at all. You'd need
  `Rc<RefCell<…>>`, which we didn't implement `Walk` for.

### TDD

- The tests are the same ones the Go version uses, but they led to a completely different design.
  Tests describe behaviour, not implementation.
- In Rust, "red" is often a compile error, and here each one named exactly the type that was missing
  an implementation.
- When something has no defined order, such as a `HashMap`, don't assert on the order. Assert on what
  is guaranteed: the length and the contents.
- A test that passes only sometimes needs fixing right away, before anybody learns to ignore it.
