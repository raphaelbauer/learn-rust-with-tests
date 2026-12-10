# Maps

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps)**

Arrays, slices and vectors keep values in order, and you find a value by its position. Often you
want to find a value by a **key** instead: a user by their name, a price by its product code, a
definition by its word. That's what a map is for. Rust's standard map is
[`HashMap<K, V>`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) from
`std::collections`, and we'll explore it by building a small dictionary.

By the end of this chapter you will have seen:

- how to create a `HashMap` and search, add, change and remove entries
- why a method that changes a map needs `&mut self`
- **lifetimes**: how the compiler keeps track of what a returned reference points into
- an `enum` as a family of errors, and how `match` makes sure you handle all of them

## Write the test first

For a start, assume the dictionary already has some words in it. Looking up a word should give us
its definition.

```rust
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_word() {
        let dictionary =
            HashMap::from([(String::from("test"), String::from("this is just a test"))]);

        let got = search(&dictionary, "test");

        assert_eq!(got, "this is just a test");
    }
}
```

`HashMap::from` builds a map from an array of `(key, value)` pairs. This one has `String` keys and
`String` values, so its type is `HashMap<String, String>`.

Keys can be of almost any type, as long as the map can hash them and compare them for equality. In
Rust terms, the key type must implement the `Hash` and `Eq` traits. Strings, integers, `char` and
your own types with `#[derive(Hash, PartialEq, Eq)]` all qualify. Values can be anything at all,
including another map.

Why `String` and not `&str`? A dictionary should **own** its words. If it only held references,
it would depend on whoever owns the text to keep it alive for as long as the dictionary exists.
With owned `String`s, the dictionary is self-contained.

### Try to run the test

```text
error[E0425]: cannot find function `search` in this scope
  --> src/lib.rs:12:19
   |
12 |         let got = search(&dictionary, "test");
   |                   ^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

The function only needs to read the map, so it borrows it. It returns a definition, and since the
definition already lives inside the map, it would be wasteful to copy it. Let's hand back a
borrowed `&str`:

```rust
pub fn search(dictionary: &HashMap<String, String>, word: &str) -> &str {
    ""
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/lib.rs:3:68
  |
3 | pub fn search(dictionary: &HashMap<String, String>, word: &str) -> &str {
  |                           ------------------------        ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `dictionary` or `word`
help: consider introducing a named lifetime parameter
  |
3 | pub fn search<'a>(dictionary: &'a HashMap<String, String>, word: &'a str) -> &'a str {
  |              ++++              ++                                 ++          ++
```

This is your first proper meeting with **lifetimes**. The compiler has to make sure the reference
we return never outlives the thing it points into: that's the "no dangling references" rule from
the [Ownership chapter](ownership-borrowing-and-errors.md). To check that, it needs to know *what*
the returned `&str` points into. It could be the map, or it could be the word we were given. Both
are references, so the compiler can't tell from the signature alone, and it won't guess.

A **lifetime parameter** answers the question. `'a` is a name (any name after an apostrophe works,
but short ones are the convention) for "however long this borrow lasts". Putting the same name on
an input and on the output links them: "the result is borrowed from this input, and stays valid for
as long as it does".

The compiler's suggestion puts `'a` on both inputs. That would compile, but it would claim the
result might point into `word` as well, which isn't true and would needlessly tie the caller's
`word` to the result. The definition comes from the map, so we link only those two:

```rust
pub fn search<'a>(dictionary: &'a HashMap<String, String>, word: &str) -> &'a str {
    ""
}
```

Lifetimes don't change how long anything lives. They are labels that let the compiler check your
borrows. Here it now knows: as long as a caller holds on to the result, the map has to stay alive
and unchanged.

```text
thread 'tests::finds_a_word' panicked at src/lib.rs:18:9:
assertion `left == right` failed
  left: ""
 right: "this is just a test"
```

### Write enough code to make it pass

```rust
pub fn search<'a>(dictionary: &'a HashMap<String, String>, word: &str) -> &'a str {
    &dictionary[word]
}
```

You can index a map with a key, much like a vector with a position. `dictionary[word]` is the
`String` stored in the map. We don't want to take it out, we want to lend it, hence the `&`. Rust
turns the `&String` into the `&str` we promised to return automatically.

You may wonder why the key can be a `&str` when the map's keys are `String`s. `HashMap` lets you
look up with any type that its key type can be *borrowed as*, and a `String` can always be borrowed
as a `&str`. So you never have to build a `String` just to search.

### Refactor

A free function that takes the map as an argument works, but it would be nicer if the dictionary
were a type of its own with `search` as a method. A newtype around the map does it:

```rust
#[derive(Debug)]
pub struct Dictionary(HashMap<String, String>);

impl Dictionary {
    pub fn search(&self, word: &str) -> &str {
        &self.0[word]
    }
}
```

And the test:

```rust
#[test]
fn finds_a_word() {
    let dictionary = dictionary_with("test", "this is just a test");

    let got = dictionary.search("test");

    assert_eq!(got, "this is just a test");
}

fn dictionary_with(word: &str, definition: &str) -> Dictionary {
    Dictionary(HashMap::from([(word.to_string(), definition.to_string())]))
}
```

The map inside `Dictionary` is private, but the tests can still reach it because they live in the
same module. Building a one-word dictionary is noisy, and many of our tests will need one, so
`dictionary_with` does it for us. `to_string()` turns a `&str` into an owned `String`.

Look at the signature of `search` now. The lifetime is gone, and it still compiles. Why?

Writing lifetimes everywhere would be tedious, so the compiler fills them in when there's only one
sensible answer. This is called **lifetime elision**. It follows three rules:

1. Every reference parameter gets its own lifetime.
2. If there's exactly one reference parameter, the output borrows from it.
3. If one of the parameters is `&self` or `&mut self`, the output borrows from `self`.

Our free function had two reference parameters and no `self`, so none of the rules gave an answer
and the compiler asked us. The method has `&self`, so rule 3 applies: the compiler reads the
signature as

```rust
pub fn search<'a, 'b>(&'a self, word: &'b str) -> &'a str
```

which is exactly what we wrote by hand before. That's the right guess most of the time, because a
method that returns a reference usually returns something from inside its own struct.

> **Coming from Go:** a Go function can return a string from a map, and the garbage collector keeps
> the data alive for as long as anyone uses it. In Rust, `search` lends you a view into the
> dictionary's own memory. The lifetime is how the compiler proves that the view is still valid
> whenever you use it.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v1).

## Searching for a word that isn't there

What happens if we look up a word the dictionary doesn't know? Let's write the test and find out.

The caller should be told clearly that the word is missing. We'll make `search` return a `Result`:
`Ok` with the definition, or an error saying that nothing was found.

### Write the test first

```rust
#[test]
fn finds_a_known_word() {
    let dictionary = dictionary_with("test", "this is just a test");

    let got = dictionary.search("test");

    assert_eq!(got, Ok("this is just a test"));
}

#[test]
fn reports_an_unknown_word() {
    let dictionary = dictionary_with("test", "this is just a test");

    let got = dictionary.search("unknown");

    assert_eq!(got, Err(DictionaryError::NotFound));
}
```

`Result` implements `PartialEq` whenever the types inside it do, so a test can compare the whole
result in one `assert_eq!`. That covers both "is it an error?" and "is it the right error?" in one
go.

The error is a variant of an `enum`. We'll add more kinds of dictionary error as the chapter goes
on, and an enum holds them all in one type.

### Try to run the test

```text
error[E0277]: can't compare `&str` with `Result<&str, _>`
  --> src/lib.rs:22:9
   |
22 |         assert_eq!(got, Ok("this is just a test"));
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no implementation for `&str == Result<&str, _>`

error[E0433]: cannot find type `DictionaryError` in this scope
  --> src/lib.rs:31:29
   |
31 |         assert_eq!(got, Err(DictionaryError::NotFound));
   |                             ^^^^^^^^^^^^^^^ use of undeclared type `DictionaryError`
```

### Make it compile, then watch it fail

```rust
#[derive(Debug, PartialEq)]
pub enum DictionaryError {
    NotFound,
}

impl Dictionary {
    pub fn search(&self, word: &str) -> Result<&str, DictionaryError> {
        Ok(&self.0[word])
    }
}
```

The enum derives `Debug` and `PartialEq` so that `assert_eq!` can compare and print it.

```text
running 2 tests
test tests::finds_a_known_word ... ok
test tests::reports_an_unknown_word ... FAILED

---- tests::reports_an_unknown_word stdout ----

thread 'tests::reports_an_unknown_word' panicked at src/lib.rs:13:19:
no entry found for key
```

Our assertion never ran. Indexing a map with a key it doesn't contain **panics**, just as indexing
a vector past its end does. Indexing is meant for when you're certain the key is there. When you
aren't, you need a method that can say "not here".

### Write enough code to make it pass

That method is `get`. It returns an `Option`: `Some` with a reference to the value, or `None` if
the key is missing.

```rust
pub fn search(&self, word: &str) -> Result<&str, DictionaryError> {
    match self.0.get(word) {
        Some(definition) => Ok(definition),
        None => Err(DictionaryError::NotFound),
    }
}
```

The `match` turns the `Option` from the map into the `Result` that our dictionary promises. Both
tests pass.

Why not just return the `Option`? For a plain lookup, that would be perfectly idiomatic Rust, and
it's what `HashMap::get` itself does. We use `Result` because the dictionary will grow more
operations that can fail in different ways, and it's convenient for all of them to report problems
with the same error type.

> **Coming from Go:** looking up a missing key in a Go map gives you the zero value, and you ask for
> a second `ok` result to tell "missing" apart from "empty". Rust has no zero-value fallback: you
> either index and panic, or use `get` and handle `None`.

### Refactor

Errors should be readable by people too. As in the previous chapter, we implement `Display` and
`std::error::Error`, and test the message:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryError {
    NotFound,
}

impl fmt::Display for DictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            DictionaryError::NotFound => "the word is not in the dictionary",
        };
        f.write_str(message)
    }
}

impl Error for DictionaryError {}
```

```rust
#[test]
fn errors_explain_what_went_wrong() {
    assert_eq!(
        DictionaryError::NotFound.to_string(),
        "the word is not in the dictionary"
    );
}
```

`match self` picks the message for each variant, and `f.write_str` writes a plain string to the
formatter. We also derive `Clone`, `Copy` and `Eq`: a variant without data is as cheap to copy as
a number.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v2).

## Adding words

We can search, but there's no way to put new words into the dictionary.

### Write the test first

```rust
#[test]
fn adds_a_word() {
    // given
    let mut dictionary = Dictionary::default();

    // when
    dictionary.add("test", "this is just a test");

    // then
    assert_eq!(dictionary.search("test"), Ok("this is just a test"));
}
```

We start from an empty dictionary, and we use `search` to check that the word arrived.

### Try to run the test

```text
error[E0599]: no associated function or constant named `default` found for struct `Dictionary` in the current scope
  --> src/lib.rs:58:42
   |
 6 | pub struct Dictionary(HashMap<String, String>);
   | --------------------- associated function or constant `default` not found for this struct
...
58 |         let mut dictionary = Dictionary::default();
   |                                          ^^^^^^^ associated function or constant not found in `Dictionary`
```

An empty `HashMap` is its default value, so deriving `Default` gives us an empty dictionary:

```rust
#[derive(Debug, Default)]
pub struct Dictionary(HashMap<String, String>);
```

The next error is the one we expected:

```text
error[E0599]: no method named `add` found for struct `Dictionary` in the current scope
  --> src/lib.rs:61:20
   |
 6 | pub struct Dictionary(HashMap<String, String>);
   | --------------------- method `add` not found for this struct
...
61 |         dictionary.add("test", "this is just a test");
   |                    ^^^ method not found in `Dictionary`
```

### Make it compile, then watch it fail

```rust
pub fn add(&mut self, word: &str, definition: &str) {}
```

```text
thread 'tests::adds_a_word' panicked at src/lib.rs:66:9:
assertion `left == right` failed
  left: Err(NotFound)
 right: Ok("this is just a test")
```

### Write enough code to make it pass

```rust
pub fn add(&mut self, word: &str, definition: &str) {
    self.0.insert(word.to_string(), definition.to_string());
}
```

`insert` puts a key and a value into the map. The map has to own both, so we turn the borrowed
`&str`s into `String`s on the way in.

Taking `&str` and converting inside is the friendliest signature for callers, because they can
pass a literal or a borrowed `String` alike. If a caller already has a `String` they no longer
need, the conversion copies the text once more than strictly necessary. For a dictionary that's
nothing to worry about.

### Who can change a map?

`add` takes `&mut self`. It changes the dictionary, so that's no surprise after the Wallet. If you
write `&self` here by mistake, you get an error you've seen before:

```text
error[E0596]: cannot borrow `self.0` as mutable, as it is behind a `&` reference
  --> src/lib.rs:33:9
   |
33 |         self.0.insert(word.to_string(), definition.to_string());
   |         ^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
```

This is a real difference from some other languages. A Rust `HashMap` is an ordinary value that
**owns** its entries. Our `Dictionary` owns the map, and the map owns every key and value in it.
There's no hidden sharing, so changing the map means changing the dictionary, and the borrow rules
apply as usual: while anyone holds a definition returned by `search`, nobody can call `add`.

> **Coming from Go:** a Go map value is really a pointer to the map's data. You can change a map
> through a copy of it, and a `nil` map panics when you write to it. Neither happens in Rust. A
> `HashMap` is never shared by accident, there's no `nil` map, and `HashMap::new()` or
> `Dictionary::default()` gives you an empty map that doesn't even allocate memory until you
> insert something.

### Refactor

The test can say more clearly what it checks. Give the word and its definition names, and move the
"is this word defined like that?" check into a helper:

```rust
#[test]
fn adds_a_word() {
    // given
    let mut dictionary = Dictionary::default();
    let word = "test";
    let definition = "this is just a test";

    // when
    dictionary.add(word, definition);

    // then
    assert_definition(&dictionary, word, definition);
}

#[track_caller]
fn assert_definition(dictionary: &Dictionary, word: &str, definition: &str) {
    assert_eq!(dictionary.search(word), Ok(definition));
}
```

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v3).

## Adding a word twice

What if the word is already there? `insert` replaces the old value without complaint (it hands the
old one back as an `Option`, which we ignore). That's handy in general, but it makes `add` a
misleading name. Adding should never destroy an existing definition.

### Write the test first

```rust
#[test]
fn adds_a_new_word() {
    // given
    let mut dictionary = Dictionary::default();
    let word = "test";
    let definition = "this is just a test";

    // when
    let result = dictionary.add(word, definition);

    // then
    assert_eq!(result, Ok(()));
    assert_definition(&dictionary, word, definition);
}

#[test]
fn does_not_overwrite_an_existing_word() {
    // given
    let word = "test";
    let definition = "this is just a test";
    let mut dictionary = dictionary_with(word, definition);

    // when
    let result = dictionary.add(word, "new test");

    // then
    assert_eq!(result, Err(DictionaryError::WordExists));
    assert_definition(&dictionary, word, definition);
}
```

`add` now reports whether it worked. The first test expects `Ok(())`, the second a new error
variant, and in both cases we check which definition ends up in the dictionary.

### Try to run the test

```text
error[E0308]: mismatched types
  --> src/lib.rs:70:28
   |
70 |         assert_eq!(result, Ok(()));
   |                            ^^^^^^ expected `()`, found `Result<(), _>`
   |
   = note: expected unit type `()`
                   found enum `Result<(), _>`

error[E0599]: no variant, associated function, or constant named `WordExists` found for enum `DictionaryError` in the current scope
  --> src/lib.rs:85:49
   |
 9 | pub enum DictionaryError {
   | ------------------------ variant, associated function, or constant `WordExists` not found for this enum
...
85 |         assert_eq!(result, Err(DictionaryError::WordExists));
   |                                                 ^^^^^^^^^^ variant, associated function, or constant not found in `DictionaryError`
```

### Make it compile, then watch it fail

Add the variant and give `add` a `Result`:

```rust
pub enum DictionaryError {
    NotFound,
    WordExists,
}
```

```rust
pub fn add(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
    self.0.insert(word.to_string(), definition.to_string());
    Ok(())
}
```

```text
error[E0004]: non-exhaustive patterns: `&DictionaryError::WordExists` not covered
  --> src/lib.rs:16:29
   |
16 |         let message = match self {
   |                             ^^^^ pattern `&DictionaryError::WordExists` not covered
   |
note: `DictionaryError` defined here
  --> src/lib.rs:9:10
   |
 9 | pub enum DictionaryError {
   |          ^^^^^^^^^^^^^^^
10 |     NotFound,
11 |     WordExists,
   |     ---------- not covered
```

This error is a feature. A `match` must handle every possible value, so adding a variant makes the
compiler point at every `match` that doesn't know about it yet. In a big code base, that's how you
find all the places a new kind of error has to be dealt with. The `Display` implementation needs
a message for the new variant, and its test gets a new line:

```rust
DictionaryError::WordExists => "the word is already in the dictionary",
```

```rust
assert_eq!(
    DictionaryError::WordExists.to_string(),
    "the word is already in the dictionary"
);
```

Now the test fails the way we wanted:

```text
thread 'tests::does_not_overwrite_an_existing_word' panicked at src/lib.rs:88:9:
assertion `left == right` failed
  left: Ok(())
 right: Err(WordExists)
```

### Write enough code to make it pass

```rust
pub fn add(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
    if self.0.contains_key(word) {
        return Err(DictionaryError::WordExists);
    }

    self.0.insert(word.to_string(), definition.to_string());
    Ok(())
}
```

`contains_key` answers "is this word in the map?" without fetching the value.

### Refactor

There isn't much to tidy, but two things are worth knowing.

**Enum variants are constant errors.** `DictionaryError::WordExists` is a fixed value. Nobody can
reassign it or create a slightly different one by accident, it compares with `==`, and every
`match` on it is checked for completeness. In some languages you build that kind of safety by
hand. In Rust, it's simply what an enum is.

**The entry API.** Our `add` looks the word up twice: once in `contains_key`, once in `insert`.
`HashMap` also offers [`entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html),
which looks a key up once and then lets you decide what to do with the slot:

```rust
use std::collections::hash_map::Entry;

pub fn add(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
    match self.0.entry(word.to_string()) {
        Entry::Occupied(_) => Err(DictionaryError::WordExists),
        Entry::Vacant(entry) => {
            entry.insert(definition.to_string());
            Ok(())
        }
    }
}
```

It passes the same tests. You'll see `entry` a lot in Rust code, especially in the form
`map.entry(key).or_insert(0)` for counting things. For our dictionary, the `contains_key` version
reads more plainly, so we keep it.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v4).

## Updating definitions

Words change their meaning over time. We need a way to update a definition.

### Write the test first

```rust
#[test]
fn updates_a_definition() {
    // given
    let word = "test";
    let mut dictionary = dictionary_with(word, "this is just a test");
    let new_definition = "new definition";

    // when
    dictionary.update(word, new_definition);

    // then
    assert_definition(&dictionary, word, new_definition);
}
```

### Try to run the test

```text
error[E0599]: no method named `update` found for struct `Dictionary` in the current scope
   --> src/lib.rs:104:20
    |
  6 | pub struct Dictionary(HashMap<String, String>);
    | --------------------- method `update` not found for this struct
...
104 |         dictionary.update(word, new_definition);
    |                    ^^^^^^ method not found in `Dictionary`
```

### Make it compile, then watch it fail

```rust
pub fn update(&mut self, word: &str, definition: &str) {}
```

```text
thread 'tests::updates_a_definition' panicked at src/lib.rs:109:9:
assertion `left == right` failed
  left: Ok("this is just a test")
 right: Ok("new definition")
```

### Write enough code to make it pass

`insert` overwrites, which is exactly what we want this time:

```rust
pub fn update(&mut self, word: &str, definition: &str) {
    self.0.insert(word.to_string(), definition.to_string());
}
```

That was easy, but `update` now has the mirror image of the problem `add` had: give it a word
that isn't in the dictionary and it quietly adds it.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v5).

## Updating a word that isn't there

### Write the test first

```rust
#[test]
fn updates_an_existing_word() {
    // given
    let word = "test";
    let mut dictionary = dictionary_with(word, "this is just a test");
    let new_definition = "new definition";

    // when
    let result = dictionary.update(word, new_definition);

    // then
    assert_eq!(result, Ok(()));
    assert_definition(&dictionary, word, new_definition);
}

#[test]
fn refuses_to_update_an_unknown_word() {
    // given
    let mut dictionary = Dictionary::default();

    // when
    let result = dictionary.update("test", "this is just a test");

    // then
    assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
}
```

### Try to run the test

```text
error[E0308]: mismatched types
   --> src/lib.rs:111:28
    |
111 |         assert_eq!(result, Ok(()));
    |                            ^^^^^^ expected `()`, found `Result<(), _>`

error[E0599]: no variant, associated function, or constant named `WordDoesNotExist` found for enum `DictionaryError` in the current scope
   --> src/lib.rs:124:49
    |
124 |         assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
    |                                                 ^^^^^^^^^^^^^^^^ variant, associated function, or constant not found in `DictionaryError`
```

### Make it compile, then watch it fail

Add the variant, its message (the compiler will remind you if you forget) and the `Result`:

```rust
pub enum DictionaryError {
    NotFound,
    WordExists,
    WordDoesNotExist,
}
```

```rust
DictionaryError::WordDoesNotExist => {
    "cannot change a word that is not in the dictionary"
}
```

```rust
pub fn update(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
    self.0.insert(word.to_string(), definition.to_string());
    Ok(())
}
```

```text
thread 'tests::refuses_to_update_an_unknown_word' panicked at src/lib.rs:129:9:
assertion `left == right` failed
  left: Ok(())
 right: Err(WordDoesNotExist)
```

### Write enough code to make it pass

```rust
pub fn update(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
    match self.0.get_mut(word) {
        Some(existing) => {
            *existing = definition.to_string();
            Ok(())
        }
        None => Err(DictionaryError::WordDoesNotExist),
    }
}
```

`get_mut` is the changing cousin of `get`. It returns `Some` with a `&mut String` pointing at the
definition inside the map, or `None`. The `*` in `*existing = …` means "the value this reference
points at": we replace the definition in place rather than making `existing` point somewhere else.
The key stays as it is, so there's no need to build a new `String` for it.

### Why another error?

`update` could have returned `NotFound`. But "your search found nothing" and "you tried to change
something that doesn't exist" are different situations, and a caller may want to react to them
differently. A web app might show an empty search page for the first and a validation message for
the second. Precise errors cost one line each in an enum, and they save callers from guessing.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v6).

## Deleting words

The last operation is removing a word.

### Write the test first

```rust
#[test]
fn deletes_a_word() {
    // given
    let word = "test";
    let mut dictionary = dictionary_with(word, "test definition");

    // when
    dictionary.delete(word);

    // then
    assert_eq!(dictionary.search(word), Err(DictionaryError::NotFound));
}
```

### Try to run the test

```text
error[E0599]: no method named `delete` found for struct `Dictionary` in the current scope
   --> src/lib.rs:144:20
    |
  6 | pub struct Dictionary(HashMap<String, String>);
    | --------------------- method `delete` not found for this struct
...
144 |         dictionary.delete(word);
    |                    ^^^^^^ method not found in `Dictionary`
```

### Make it compile, then watch it fail

```rust
pub fn delete(&mut self, word: &str) {}
```

```text
thread 'tests::deletes_a_word' panicked at src/lib.rs:149:9:
assertion `left == right` failed
  left: Ok("test definition")
 right: Err(NotFound)
```

### Write enough code to make it pass

```rust
pub fn delete(&mut self, word: &str) {
    self.0.remove(word);
}
```

`remove` takes the entry out of the map and gives you the value back as an `Option`. The removed
`String` is dropped right there, because nobody takes ownership of it.

### Refactor

Deleting a word that isn't there should be reported as well, like updating one. Both cases are "you
asked me to act on a word I don't have", so they share `WordDoesNotExist`.

```rust
#[test]
fn deletes_an_existing_word() {
    // given
    let word = "test";
    let mut dictionary = dictionary_with(word, "test definition");

    // when
    let result = dictionary.delete(word);

    // then
    assert_eq!(result, Ok(()));
    assert_eq!(dictionary.search(word), Err(DictionaryError::NotFound));
}

#[test]
fn refuses_to_delete_an_unknown_word() {
    // given
    let mut dictionary = Dictionary::default();

    // when
    let result = dictionary.delete("test");

    // then
    assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
}
```

```text
error[E0308]: mismatched types
   --> src/lib.rs:151:28
    |
151 |         assert_eq!(result, Ok(()));
    |                            ^^^^^^ expected `()`, found `Result<(), _>`

error[E0308]: mismatched types
   --> src/lib.rs:164:28
    |
164 |         assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `()`, found `Result<_, DictionaryError>`
```

The `Option` that `remove` returns tells us whether there was anything to remove:

```rust
pub fn delete(&mut self, word: &str) -> Result<(), DictionaryError> {
    match self.0.remove(word) {
        Some(_) => Ok(()),
        None => Err(DictionaryError::WordDoesNotExist),
    }
}
```

`Some(_)` matches any `Some` and ignores what's inside, since we don't need the old definition.

The final code is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/maps/v7).

## Wrapping up

We built a dictionary that can create, read, update and delete words, with a test for every
behaviour, including the ways each operation can fail.

### Rust

- `HashMap<K, V>` stores values by key. Keys need `Hash` and `Eq`.
- `get` and `get_mut` return an `Option`, indexing with `map[key]` panics on a missing key,
  `insert` adds or overwrites, `contains_key` checks, `remove` takes out, and `entry` looks a key up
  once for "insert unless present" logic.
- A `HashMap` owns its keys and values. Changing it needs `&mut self`, and there's no `nil` map to
  trip over.
- Returning a reference into your data involves a **lifetime**: a label that tells the compiler
  what the reference borrows from. In methods, **elision** usually fills it in for you, because the
  answer is `self`.
- An `enum` collects related errors into one type. Its variants are constant values, tests compare
  them with `==`, and `match` makes sure every variant is handled.

### TDD

- Writing the test for an unknown word showed us that indexing panics. The test drove us to `get`.
- Each new failure mode started as a test, and each test asked for a new enum variant. The compiler
  then pointed out the other places, such as `Display`, that needed to learn about it.
- Small test helpers like `dictionary_with` and `assert_definition` kept every test down to the few
  lines that matter for it.
