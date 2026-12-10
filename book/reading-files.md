# Reading files

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files)**

In this chapter we'll read some files, pull data out of them and turn it into something useful.

Imagine you and a friend are writing blog software. Authors write their posts as markdown files, with
a few lines of metadata at the top. When the web server starts, it reads a folder full of these files
and turns each one into a `Post`, which the rest of the site then displays.

Our job is the part in the middle: a library, let's call it `blogposts`, that turns a folder of post
files into a list of `Post`s.

An example file, `hello world.md`:

```markdown
Title: Hello, Rust
Description: The very first post
Tags: tdd, rust
---
Hello world!

Everything after the `---` line is the body of the post.
```

And the data we want to get out of it:

```rust
pub struct Post {
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub body: String,
}
```

## Thin slices, not layers

It's tempting to start with the parts you can already picture: a `BlogPostParser` here, a
`MetadataReader` there, maybe a `FileWalker`. You build them one by one from the bottom up, and only
at the very end do you plug them together and find out whether they solve the problem. Until then,
you're just guessing.

We'll go the other way. We aim for the thinnest slice of behaviour that does something useful from
start to finish, get it working, and then widen it. Each step stays small and safe, and each one
gives us feedback on whether we're heading the right way.

## The test we want to write

Start from the point of view of whoever uses the library. They want to point a function at a folder
and get posts back:

```rust
let posts = posts_from_fs(some_folder)?;
```

We could test this with a real folder full of example files. Nothing terrible would happen, but it
comes at a price:

- every behaviour we want to test needs its own set of files on disk
- some situations, like a file that can't be read, are awkward to set up for real
- touching the disk makes the tests slower

And the library would be tied to the operating system's file system, even though it doesn't really
care where the bytes come from. Someone might want to read posts from a zip file, or bake them into
the program itself.

So rather than a folder, our function will take *something that can list and read files*. In the
real program that will be the disk; in the tests, an in-memory fake. You already know this trick: it's
dependency injection again, the same idea as passing `impl Write` in the Dependency Injection chapter.

> **Coming from Go:** Go has the `io/fs.FS` interface in its standard library, plus `fstest.MapFS` as a
> ready-made fake. Rust's standard library has nothing like that. Crates exist, but our needs are tiny,
> so we'll write a small trait of our own.

## Counting posts

### Write the test first

The smallest useful step: for every file in the folder, we get one post. We won't even look inside
the files yet.

```sh
cargo new --lib blogposts
```

> This book's crates are named after the chapter and step (`reading-files-v1`, …), so the code says
> `use reading_files_v1::…`. In your own project you'd write `use blogposts::…`.

We put this test in `tests/blogposts.rs`. Tests in the `tests/` folder can only use the public API of
our crate, just like a real user of the library. That keeps us honest: we test what the library
*does*, not how it does it.

```rust
use std::collections::BTreeMap;
use std::io;

use reading_files_v1::{FileSystem, posts_from_fs};

/// An in-memory file system for tests: maps file names to their contents.
struct MapFileSystem(BTreeMap<&'static str, &'static str>);

impl FileSystem for MapFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Ok(self.0.keys().map(|name| name.to_string()).collect())
    }
}

#[test]
fn creates_a_post_for_each_file() {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", "hi"),
        ("hello-world2.md", "hola"),
    ]));

    let posts = posts_from_fs(&fs);

    assert_eq!(posts.len(), fs.0.len());
}
```

This is the test we'd like to be able to write, so it already uses a `FileSystem` trait that doesn't
exist yet. A few things to point out:

- `MapFileSystem` is a **tuple struct**: a struct whose single field has no name. We get at the field
  with `fs.0`.
- It's a test double that lives in the test file. A trait from our library can be implemented for a
  type in the test, so the tests can make up as many fake file systems as they like.
- It wraps a `BTreeMap` rather than a `HashMap`. Both map keys to values, but a `HashMap` hands its
  keys out in a random order that changes from run to run. A `BTreeMap` keeps its keys sorted. We're
  about to look at `posts[0]`, and we want that to be the same post every time.
- `read_dir` turns the map's keys into owned `String`s and gathers them into a `Vec`.
- `&'static str` keeps the fake simple: all the test data is string literals that live for the whole
  program.

### Try to run the test

```text
error[E0432]: unresolved imports `reading_files_v1::FileSystem`, `reading_files_v1::posts_from_fs`
 --> tests/blogposts.rs:4:24
  |
4 | use reading_files_v1::{FileSystem, posts_from_fs};
  |                        ^^^^^^^^^^  ^^^^^^^^^^^^^ no `posts_from_fs` in the root
  |                        |
  |                        no `FileSystem` in the root
```

### Make it compile, then watch it fail

In `src/lib.rs`:

```rust
use std::io;

/// Somewhere we can read files from.
pub trait FileSystem {
    /// The names of the files in the directory, in alphabetical order.
    fn read_dir(&self) -> io::Result<Vec<String>>;
}

/// A blog post.
pub struct Post {}

/// Creates a post for each file in `file_system`.
pub fn posts_from_fs(file_system: &impl FileSystem) -> Vec<Post> {
    Vec::new()
}
```

The trait has exactly one method, because the test needs exactly one. Listing a directory can fail,
so `read_dir` returns an `io::Result`. The doc comment promises alphabetical order, which every
implementation will have to keep.

```text
thread 'creates_a_post_for_each_file' panicked at tests/blogposts.rs:24:5:
assertion `left == right` failed
  left: 0
 right: 2
```

### Write enough code to make it pass

We could return two empty posts and call it a day. That would give us a skeleton, but we already have
one: the test pinned down the trait, the function and the `Post` type. Let's write the real thing. We
don't have to open any files yet, just create a post for each name:

```rust
pub fn posts_from_fs(file_system: &impl FileSystem) -> Vec<Post> {
    let names = file_system.read_dir().unwrap_or_default();

    let mut posts = Vec::new();
    for _ in names {
        posts.push(Post {});
    }
    posts
}
```

Here our neat plan meets reality: `read_dir` can fail. For now we only want the test to pass, so we
skip the error. `unwrap_or_default` says "if there's an error, carry on with an empty list". Notice
that Rust made us write that down. You can't ignore a `Result` by accident, only on purpose, and in a
way the next reader can see.

### Refactor

Nothing to tidy yet. `posts_from_fs` takes `&impl FileSystem`, so it already works with any
implementation, whether that's our fake, the real disk or something we haven't thought of.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v1).

## Handling errors

We skipped the error to get to green quickly. Before we go further, let's deal with it: reading files
fails all the time, and callers need to know when it does.

### Write the test first

We'll change the API through the tests, as always. The existing test now expects a `Result`, and a
new test checks that an error from the file system reaches the caller:

```rust
/// A file system that fails, whatever you ask of it.
struct StubFailingFileSystem;

impl FileSystem for StubFailingFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Err(io::Error::other("oh no, I always fail"))
    }
}

#[test]
fn creates_a_post_for_each_file() -> io::Result<()> {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", "hi"),
        ("hello-world2.md", "hola"),
    ]));

    let posts = posts_from_fs(&fs)?;

    assert_eq!(posts.len(), fs.0.len());
    Ok(())
}

#[test]
fn passes_on_file_system_errors() {
    let result = posts_from_fs(&StubFailingFileSystem);

    assert!(result.is_err());
}
```

- A test can return a `Result`. If it returns an `Err`, the test fails and prints the error. That
  lets us use `?` in tests instead of unwrapping everything.
- `StubFailingFileSystem` is a **unit struct**: it has no fields at all, so we write it without braces
  and create it just by naming it.
- `io::Error::other` creates an I/O error with our own message.

Because the trait is so small, a fake that always fails takes five lines. That's one of the nice
things about small traits.

### Try to run the test

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> tests/blogposts.rs:31:17
   |
31 |     let posts = posts_from_fs(&fs)?;
   |                 ^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `Vec<Post>`

error[E0599]: no method named `is_err` found for struct `Vec<Post>` in the current scope
  --> tests/blogposts.rs:41:20
   |
41 |     assert!(result.is_err());
   |                    ^^^^^^
```

### Make it compile, then watch it fail

Change the return type, wrap the list in `Ok`, and leave the error handling as it is:

```rust
pub fn posts_from_fs(file_system: &impl FileSystem) -> io::Result<Vec<Post>> {
    let names = file_system.read_dir().unwrap_or_default();

    let mut posts = Vec::new();
    for _ in names {
        posts.push(Post {});
    }
    Ok(posts)
}
```

```text
thread 'passes_on_file_system_errors' panicked at tests/blogposts.rs:41:5:
assertion failed: result.is_err()
```

Good: we've seen the new test fail for the right reason. It really does notice an error being
swallowed.

### Write enough code to make it pass

```rust
let names = file_system.read_dir()?;
```

The `?` passes the error straight to our caller. Both tests pass.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v2).

## Reading the title

On to the contents of the posts. We start with the first line, the title.

### Write the test first

The fake files now contain titles, and we check the first post:

```rust
#[test]
fn reads_the_title_of_each_post() -> io::Result<()> {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", "Title: Post 1"),
        ("hello-world2.md", "Title: Post 2"),
    ]));

    let posts = posts_from_fs(&fs)?;

    assert_eq!(posts.len(), fs.0.len());
    assert_eq!(
        posts[0],
        Post {
            title: "Post 1".to_string(),
        }
    );
    Ok(())
}
```

### Try to run the test

```text
error[E0560]: struct `Post` has no field named `title`
  --> tests/blogposts.rs:48:13
   |
48 |             title: "Post 1".to_string(),
   |             ^^^^^ `Post` does not have this field
   |
   = note: all struct fields are already assigned
```

### Make it compile, then watch it fail

```rust
/// A blog post.
#[derive(Debug, PartialEq)]
pub struct Post {
    pub title: String,
}
```

`assert_eq!` needs `PartialEq` to compare two posts and `Debug` to print them. In `posts_from_fs` we
push `Post { title: String::new() }` for now.

```text
thread 'reads_the_title_of_each_post' panicked at tests/blogposts.rs:45:5:
assertion `left == right` failed
  left: Post { title: "" }
 right: Post { title: "Post 1" }
```

### Write enough code to make it pass

To get at the title we have to read the file, and our `FileSystem` can't do that yet. Time to add a
second method:

```rust
pub trait FileSystem {
    /// The names of the files in the directory, in alphabetical order.
    fn read_dir(&self) -> io::Result<Vec<String>>;

    /// The contents of the file called `name`.
    fn read_file(&self, name: &str) -> io::Result<String>;
}
```

The compiler immediately points at our test doubles:

```text
error[E0046]: not all trait items implemented, missing: `read_file`
 --> tests/blogposts.rs:9:1
  |
9 | impl FileSystem for MapFileSystem {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `read_file` in implementation
  |
  = help: implement the missing item: `fn read_file(&self, _: &str) -> Result<String, std::io::Error> { todo!() }`
```

`MapFileSystem` looks the name up in its map. A name that isn't there is a "not found" error, just
like on a real disk. The failing stub simply fails again.

```rust
impl FileSystem for MapFileSystem {
    // ... read_dir as before ...

    fn read_file(&self, name: &str) -> io::Result<String> {
        match self.0.get(name) {
            Some(contents) => Ok(contents.to_string()),
            None => Err(io::Error::new(io::ErrorKind::NotFound, name)),
        }
    }
}

impl FileSystem for StubFailingFileSystem {
    // ... read_dir as before ...

    fn read_file(&self, _name: &str) -> io::Result<String> {
        Err(io::Error::other("oh no, I always fail"))
    }
}
```

Now `posts_from_fs` can read each file and cut the title out of it:

```rust
pub fn posts_from_fs(file_system: &impl FileSystem) -> io::Result<Vec<Post>> {
    let names = file_system.read_dir()?;

    let mut posts = Vec::new();
    for name in names {
        let contents = file_system.read_file(&name)?;
        posts.push(Post {
            title: contents[7..].to_string(),
        });
    }
    Ok(posts)
}
```

`contents[7..]` is everything from the 8th byte onwards, which skips the 7 bytes of `"Title: "`. It
isn't pretty, but it's green, and that's all we're after at this point.

Be careful with slicing strings like this, though. The numbers are *byte* positions, and Rust checks
them at runtime. If you forget to update the second file and it still contains `"hola"`, the test
doesn't just fail, it panics:

```text
thread 'reads_the_title_of_each_post' panicked at src/lib.rs:38:24:
start byte index 7 is out of bounds for string of length 4
```

Slicing also panics if the position falls in the middle of a character that takes up several bytes,
like `é`. We'll replace this with something sturdier shortly.

The first iteration of this step forced us to make a decision, by the way: if one file can't be read,
`?` gives up on all of them. Is that what the blog wants, or should broken files be skipped? That's
the kind of question to take to your team. Working in small steps brings questions like this up early,
while they're still cheap to answer.

### Refactor

`posts_from_fs` now does two jobs: it works with the file system, and it makes sense of a file's
contents. Let's separate them:

```rust
pub fn posts_from_fs(file_system: &impl FileSystem) -> io::Result<Vec<Post>> {
    let names = file_system.read_dir()?;

    let mut posts = Vec::new();
    for name in names {
        posts.push(get_post(file_system, &name)?);
    }
    Ok(posts)
}

fn get_post(file_system: &impl FileSystem, name: &str) -> io::Result<Post> {
    let contents = file_system.read_file(name)?;
    Ok(new_post(&contents))
}

fn new_post(contents: &str) -> Post {
    Post {
        title: contents[7..].to_string(),
    }
}
```

When you extract functions, think about what each one really needs. `new_post` doesn't need a file
system or a file name, only the text, so it takes a `&str`. It can't touch the disk, it can't fail
to open anything, and it's easy to understand on its own. `get_post` takes the file's name as a plain
`&str` too. From here on, almost all our work happens inside `new_post`.

The tests deserve the same care. We're going to compare a lot of posts, so let's give that a helper:

```rust
#[track_caller]
fn assert_post(got: &Post, want: &Post) {
    assert_eq!(got, want);
}
```

```rust
assert_post(
    &posts[0],
    &Post {
        title: "Post 1".to_string(),
    },
);
```

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v3).

## The description

### Write the test first

The second line holds the description. Multi-line test data reads best as constants:

```rust
const FIRST_POST: &str = "Title: Post 1
Description: Description 1";

const SECOND_POST: &str = "Title: Post 2
Description: Description 2";

#[test]
fn reads_posts_from_files() -> io::Result<()> {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", FIRST_POST),
        ("hello-world2.md", SECOND_POST),
    ]));

    let posts = posts_from_fs(&fs)?;

    assert_eq!(posts.len(), fs.0.len());
    assert_post(
        &posts[0],
        &Post {
            title: "Post 1".to_string(),
            description: "Description 1".to_string(),
        },
    );
    Ok(())
}
```

A string literal can span several lines. The line break becomes part of the string.

### Try to run the test

The compiler complains that `Post` has no field named `description`.

### Make it compile, then watch it fail

Add `pub description: String` to `Post`, and set it to `String::new()` in `new_post`:

```text
thread 'reads_posts_from_files' panicked at tests/blogposts.rs:51:5:
assertion `left == right` failed
  left: Post { title: "Post 1\nDescription: Description 1", description: "" }
 right: Post { title: "Post 1", description: "Description 1" }
```

The title has swallowed the whole rest of the file.

### Write enough code to make it pass

We need to work line by line. [`str::lines`](https://doc.rust-lang.org/std/primitive.str.html#method.lines)
gives us an iterator over the lines of a string, without the line endings:

```rust
fn new_post(contents: &str) -> Post {
    let mut lines = contents.lines();
    let title_line = lines.next().unwrap_or_default();
    let description_line = lines.next().unwrap_or_default();

    Post {
        title: title_line[7..].to_string(),
        description: description_line[13..].to_string(),
    }
}
```

Each call to `next()` hands us the next line as an `Option<&str>`: `Some(line)`, or `None` when
there are no more lines. For now, a missing line becomes an empty string.

### Refactor

Reading a line and cutting off its label happens twice already, and the tags will make it three
times. Let's give it a name. It needs the `lines` iterator, so we write it as a **closure**, a
function defined inline that can use the variables around it:

```rust
const TITLE_SEPARATOR: &str = "Title: ";
const DESCRIPTION_SEPARATOR: &str = "Description: ";

fn new_post(contents: &str) -> Post {
    let mut lines = contents.lines();

    let mut read_meta_line = |tag_name: &str| {
        let line = lines.next().unwrap_or_default();
        line.strip_prefix(tag_name).unwrap_or(line).to_string()
    };

    Post {
        title: read_meta_line(TITLE_SEPARATOR),
        description: read_meta_line(DESCRIPTION_SEPARATOR),
    }
}
```

- `|tag_name: &str| { … }` is a closure taking one argument. It uses `lines` from the enclosing
  function; we say it **captures** `lines`.
- Calling `next()` changes the iterator, so the closure captures `lines` mutably. That's why the
  closure itself has to be declared `let mut`.
- The magic numbers 7 and 13 have become named constants.
- Instead of slicing at a byte position, we use `strip_prefix`, which you met in the Roman numerals
  chapter. It returns `Some(rest)` if the line starts with the label, and `None` otherwise. No more
  panics. For now we keep the whole line when the label is missing (`unwrap_or(line)`). We'll come
  back to that decision.

Barely any shorter than before, but shortness isn't the point. `new_post` now says *what* it reads,
and the closure deals with *how*. Feel free to try other shapes while the tests are green. That's
what they're for.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v4).

## Tags

The third line holds the tags, separated by commas. You know the rhythm by now, so try this step on
your own before reading on. Here's the updated test data and expectation:

```rust
const FIRST_POST: &str = "Title: Post 1
Description: Description 1
Tags: tdd, rust";

const SECOND_POST: &str = "Title: Post 2
Description: Description 2
Tags: ownership, borrowing";

// ...
assert_post(
    &posts[0],
    &Post {
        title: "Post 1".to_string(),
        description: "Description 1".to_string(),
        tags: vec!["tdd".to_string(), "rust".to_string()],
    },
);
```

And here's how I made it pass, after adding `pub tags: Vec<String>` to `Post`:

```rust
const TAGS_SEPARATOR: &str = "Tags: ";

// in new_post:
Post {
    title: read_meta_line(TITLE_SEPARATOR),
    description: read_meta_line(DESCRIPTION_SEPARATOR),
    tags: read_meta_line(TAGS_SEPARATOR)
        .split(", ")
        .map(String::from)
        .collect(),
}
```

`split(", ")` gives an iterator over the pieces between the separators, `map(String::from)` turns
each `&str` piece into an owned `String`, and `collect()` gathers them up. `collect` can build many
kinds of collections; here Rust knows from the `tags` field that we want a `Vec<String>`.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v5).

## The body

The last part of a post is its body: everything after the `---` line.

### Write the test first

The test data gets a separator and a body. The body has several lines, so we'll know we kept all of
them:

```rust
const FIRST_POST: &str = "Title: Post 1
Description: Description 1
Tags: tdd, rust
---
Hello
World";

const SECOND_POST: &str = "Title: Post 2
Description: Description 2
Tags: ownership, borrowing
---
B
L
M";
```

```rust
assert_post(
    &posts[0],
    &Post {
        title: "Post 1".to_string(),
        description: "Description 1".to_string(),
        tags: vec!["tdd".to_string(), "rust".to_string()],
        body: "Hello\nWorld".to_string(),
    },
);
```

### Try to run the test

No field named `body` in `Post`, says the compiler.

### Make it compile, then watch it fail

Add `pub body: String` and fill it with `String::new()`:

```text
thread 'reads_posts_from_files' panicked at tests/blogposts.rs:60:5:
assertion `left == right` failed
  left: Post { title: "Post 1", description: "Description 1", tags: ["tdd", "rust"], body: "" }
 right: Post { title: "Post 1", description: "Description 1", tags: ["tdd", "rust"], body: "Hello\nWorld" }
```

### Write enough code to make it pass

We've read three lines. Now we skip the `---` line and glue everything that's left back together with
line breaks:

```rust
Post {
    // ... title, description and tags as before ...
    body: {
        lines.next(); // skip the `---` separator
        lines.collect::<Vec<_>>().join("\n")
    },
}
```

`collect::<Vec<_>>()` gathers the remaining lines into a vector (the `::<…>` part, nicknamed the
*turbofish*, tells `collect` what to build, and `_` lets Rust work out the element type). `join`
then puts them back together with a `"\n"` between each pair, so there's no stray line break at the
end.

Hang on: `read_meta_line` borrowed `lines` mutably, so how can we use `lines` again here? The borrow
checker tracks where a borrow is last *used*, not just where the variable goes out of scope. After
the last call to `read_meta_line`, the closure is done with `lines`, and we're free to use it again.

### Refactor

A block expression inside a struct literal is hard to read. Let's give it a name:

```rust
use std::str::Lines;

fn new_post(contents: &str) -> Post {
    let mut lines = contents.lines();

    let mut read_meta_line = |tag_name: &str| {
        let line = lines.next().unwrap_or_default();
        line.strip_prefix(tag_name).unwrap_or(line).to_string()
    };

    Post {
        title: read_meta_line(TITLE_SEPARATOR),
        description: read_meta_line(DESCRIPTION_SEPARATOR),
        tags: read_meta_line(TAGS_SEPARATOR)
            .split(", ")
            .map(String::from)
            .collect(),
        body: read_body(lines),
    }
}

fn read_body(mut lines: Lines<'_>) -> String {
    lines.next(); // skip the `---` separator
    lines.collect::<Vec<_>>().join("\n")
}
```

`read_body` takes the iterator by value, which is fine because `new_post` doesn't need it afterwards.
`Lines<'_>` is the type that `str::lines()` returns; the `'_` says it borrows from some string, and
the compiler works out which one.

That's our "happy path" done: a folder of well-formed posts turns into a list of `Post`s.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v6).

## Broken posts

What happens when a post *isn't* well-formed? Every time Rust handed us an `Option`, at `next()` and
at `strip_prefix`, it made us decide what to do about a missing value. And every time we chose to
carry on quietly with `unwrap_or_default` or `unwrap_or(line)`. Let's find out what that does to a
post without a description.

### Write the test first

```rust
#[test]
fn reports_a_post_without_a_description() {
    let fs = MapFileSystem(BTreeMap::from([("broken.md", "Title: Post 1\nTags: tdd")]));

    let result = posts_from_fs(&fs);

    assert!(
        matches!(result, Err(PostError::MissingMetadata("Description: "))),
        "got {result:?}"
    );
}
```

`io::Error` can no longer describe everything that can go wrong, so the test asks for an error type
of our own, `PostError`, with a variant that says which metadata line is missing. The
[`matches!`](https://doc.rust-lang.org/std/macro.matches.html) macro checks a value against a pattern
and gives back a `bool`. That's handy here: `io::Error` doesn't implement `PartialEq`, so we couldn't
compare errors with `assert_eq!` anyway.

While we're at it, the other tests switch to the new error type:

```rust
#[test]
fn reads_posts_from_files() -> Result<(), PostError> {
    // ... unchanged ...
}

#[test]
fn passes_on_file_system_errors() {
    let result = posts_from_fs(&StubFailingFileSystem);

    assert!(matches!(result, Err(PostError::Io(_))), "got {result:?}");
}
```

### Try to run the test

```text
error[E0432]: unresolved import `reading_files_v7::PostError`
 --> tests/blogposts.rs:4:42
  |
4 | use reading_files_v7::{FileSystem, Post, PostError, posts_from_fs};
  |                                          ^^^^^^^^^ no `PostError` in the root
```

### Make it compile, then watch it fail

An error type with one variant per kind of failure:

```rust
/// Everything that can go wrong while reading posts.
#[derive(Debug)]
pub enum PostError {
    /// The file system couldn't list the directory or read a file.
    Io(io::Error),
    /// A post is missing the metadata line that starts with this prefix.
    MissingMetadata(&'static str),
}

impl From<io::Error> for PostError {
    fn from(err: io::Error) -> Self {
        PostError::Io(err)
    }
}
```

`posts_from_fs` now returns `Result<Vec<Post>, PostError>`. Thanks to the `From` implementation, its
`?` still works on the `io::Result` from `read_dir`: when `?` meets an error of the wrong type, it
converts it with `From` before returning it. Run the tests:

```text
thread 'reports_a_post_without_a_description' panicked at tests/blogposts.rs:85:5:
got Ok([Post { title: "Post 1", description: "Tags: tdd", tags: [""], body: "" }])
```

Look at that "successful" result. The tags ended up in the description, the tags are a list with one
empty string, and nobody was told. A blog that publishes this would be confusing for everyone
involved. An error is much better.

### Write enough code to make it pass

`read_meta_line` now reports a missing label instead of papering over it:

```rust
fn get_post(file_system: &impl FileSystem, name: &str) -> Result<Post, PostError> {
    let contents = file_system.read_file(name)?;
    new_post(&contents)
}

fn new_post(contents: &str) -> Result<Post, PostError> {
    let mut lines = contents.lines();

    let mut read_meta_line = |tag_name: &'static str| {
        let line = lines.next().unwrap_or_default();
        line.strip_prefix(tag_name)
            .map(String::from)
            .ok_or(PostError::MissingMetadata(tag_name))
    };

    Ok(Post {
        title: read_meta_line(TITLE_SEPARATOR)?,
        description: read_meta_line(DESCRIPTION_SEPARATOR)?,
        tags: read_meta_line(TAGS_SEPARATOR)?
            .split(", ")
            .map(String::from)
            .collect(),
        body: read_body(lines),
    })
}
```

- `Option::map` converts the label-less rest of the line into a `String`, if there is one.
- `ok_or` turns the `Option` into a `Result`: `Some(value)` becomes `Ok(value)`, and `None` becomes
  the error we pass in.
- So the closure returns a `Result`, and the `?` after each call returns the error from `new_post`
  straight away.
- The closure's argument is now `&'static str`, because the error keeps hold of it. All our labels
  are constants, so that's no restriction.

All tests pass.

### Refactor

Error types are much nicer to use when they can describe themselves. Implementing `Display` says how
to print the error for a human, and implementing the standard
[`Error`](https://doc.rust-lang.org/std/error/trait.Error.html) trait lets it work with the rest of
the error-handling ecosystem, for example inside a `Box<dyn Error>`:

```rust
use std::error::Error;
use std::fmt;

impl fmt::Display for PostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PostError::Io(err) => write!(f, "could not read the posts: {err}"),
            PostError::MissingMetadata(prefix) => {
                write!(f, "a post has no line starting with {prefix:?}")
            }
        }
    }
}

impl Error for PostError {}
```

The code so far is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v7).

## Reading a real folder

Everything works against our fake. Let's give the library a real file system, so it can read posts
from disk.

### Write the test first

To test reading a real directory, we need a real directory. The [tempfile](https://docs.rs/tempfile)
crate creates a fresh one in your system's temporary folder and deletes it again when the test is
done. It goes into `[dev-dependencies]`:

```toml
[dev-dependencies]
tempfile = { workspace = true }
```

This test gets a file of its own, `tests/dir_file_system.rs`:

```rust
use std::error::Error;
use std::fs;

use reading_files_v8::{DirFileSystem, Post, posts_from_fs};

#[test]
fn reads_posts_from_a_real_directory() -> Result<(), Box<dyn Error>> {
    // given
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("hello world.md"),
        "Title: Hello, Rust
Description: The very first post
Tags: tdd, rust
---
Hello world!

Everything after the `---` line is the body of the post.",
    )?;
    fs::create_dir(dir.path().join("drafts"))?;

    // when
    let posts = posts_from_fs(&DirFileSystem::new(dir.path()))?;

    // then
    assert_eq!(
        posts,
        vec![Post {
            title: "Hello, Rust".to_string(),
            description: "The very first post".to_string(),
            tags: vec!["tdd".to_string(), "rust".to_string()],
            body: "Hello world!\n\nEverything after the `---` line is the body of the post."
                .to_string(),
        }]
    );
    Ok(())
}

#[test]
fn fails_when_the_directory_does_not_exist() {
    let result = posts_from_fs(&DirFileSystem::new("/this/directory/does/not/exist"));

    assert!(result.is_err());
}
```

- `Box<dyn Error>` is a box that can hold any error type. That lets one `?` deal with `io::Error`
  from the setup and `PostError` from our function. It only works because `PostError` implements
  `Error`, which we did a moment ago.
- The `drafts` folder checks that subdirectories are skipped rather than read as posts.
- `dir` deletes the temporary directory when it goes out of scope at the end of the test, even if the
  test fails.

These are slower tests than the others because they touch the disk. That's fine: there are only two
of them, and they check the one thing the fakes can't, which is that we talk to the real file system
correctly. Everything else is still tested quickly in memory.

### Write enough code to make it pass

I'll skip the compiler errors this time. You can guess them.

```rust
use std::path::PathBuf;
use std::{fmt, fs, io};

/// A [`FileSystem`] backed by a real directory on disk.
pub struct DirFileSystem {
    root: PathBuf,
}

impl DirFileSystem {
    /// Reads files from the directory at `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        DirFileSystem { root: root.into() }
    }
}

impl FileSystem for DirFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    fn read_file(&self, name: &str) -> io::Result<String> {
        fs::read_to_string(self.root.join(name))
    }
}
```

- [`PathBuf`](https://doc.rust-lang.org/std/path/struct.PathBuf.html) is an owned file system path.
  `impl Into<PathBuf>` lets callers pass a `&str`, a `String`, a `&Path` or a `PathBuf`, whatever
  they happen to have.
- [`fs::read_dir`](https://doc.rust-lang.org/std/fs/fn.read_dir.html) can fail as a whole, and so can
  reading each entry, hence the two `?`s.
- File names on disk don't have to be valid UTF-8, so `file_name()` returns an `OsString`.
  `to_string_lossy` converts it, replacing anything it can't decode.
- The operating system lists files in no particular order, so we sort the names. Our trait promised
  alphabetical order, and this keeps that promise.
- `fs::read_to_string` reads a whole file into a `String`, and fails if it isn't valid UTF-8.

### Trying it for real

A small program in `src/main.rs` puts the pieces together:

```rust
use std::env;

use reading_files_v8::{DirFileSystem, PostError, posts_from_fs};

fn main() -> Result<(), PostError> {
    let dir = env::args().nth(1).unwrap_or_else(|| "posts".to_string());

    let posts = posts_from_fs(&DirFileSystem::new(dir))?;

    println!("{posts:#?}");
    Ok(())
}
```

It reads the folder named on the command line, or `posts` if there isn't one, and pretty-prints the
result with `{:#?}`. The crate comes with a `posts` folder containing two example posts:

```sh
cargo run -- posts
```

```text
[
    Post {
        title: "Hello, Rust",
        description: "The very first post",
        tags: [
            "tdd",
            "rust",
        ],
        body: "Hello world!\n\nEverything after the `---` line is the body of the post.",
    },
    Post {
        title: "Reading files",
        description: "Turning a folder of markdown files into posts",
        tags: [
            "rust",
            "files",
        ],
        body: "Traits let us swap the real file system for a fake one in tests.",
    },
]
```

Look at how similar the program and the tests are:

```rust
let posts = posts_from_fs(&DirFileSystem::new(dir))?; // the program
let posts = posts_from_fs(&fs)?;                      // the tests
```

That's what writing the tests from the caller's point of view gets you: the tests use the library in
exactly the way a real program does. A new developer can read the tests and know how to use it.

The code so far is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/reading-files/v8).

## Iterating further

There's plenty more we could do:

- skip files that don't end in `.md`
- accept the metadata lines in any order, or let some of them be optional
- complain when the `---` separator is missing
- say *which file* is broken in `PostError`

None of these would change the design. They're more tests and more code inside `new_post`, behind an
API that already works. Getting a thin slice working early meant the big decisions were made first,
with real feedback, and everything left is detail.

## Wrapping up

### Rust

- The standard library has no file system abstraction. A tiny trait of our own, plus a fake that
  lives in the tests, gives us fast tests without touching the disk. It's dependency injection once
  more.
- Keep traits small: start with what the first test needs and add methods when a test asks for them.
  The compiler then lists every implementation that needs updating.
- A `BTreeMap` iterates in key order, while a `HashMap` iterates in a random order. Pick the
  `BTreeMap` when order matters.
- `str::lines`, `strip_prefix`, `split` and `collect` cover most simple text parsing. Byte slicing
  like `s[7..]` panics when you get the positions wrong.
- Closures can capture variables from their surroundings, mutably if needed.
- Every `Option` and `Result` makes you decide what a missing value or an error means. Choosing to
  ignore them is possible, but always visible.
- A custom error `enum` with a `From<io::Error>` implementation lets `?` convert errors for you.
  Implement `Display` and `Error` so callers can print it and box it.
- `matches!` checks a value against a pattern.
- Tests can return `Result` and use `?`.
- `tempfile` gives integration tests a throwaway directory.

### TDD

- Write the test you'd like to write, from the point of view of the code that will use your library.
  Tests in `tests/` can only use the public API, which keeps them focused on behaviour.
- Build a thin slice that works end to end, then widen it. Small steps bring open questions, like how
  to treat a broken file, to the surface early.
- Error handling deserves tests too. A five-line stub that always fails was enough to prove we pass
  errors on.

### What about writing files?

Our trait can only read. If your code needs to *write* data, the same thinking applies: accept an
`impl Write` rather than a file path, and your code works with files, network connections and plain
`Vec<u8>` buffers in tests alike.
