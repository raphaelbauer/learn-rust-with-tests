# Templating

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer)**

A web page doesn't have to be a JavaScript application. Blogs, documentation, shop listings and admin
screens are mostly *documents*: some data poured into HTML. A program that reads the data, fills in
some HTML and sends it to the browser is one of the oldest web stacks around, and still one of the
simplest. Rust is good at it: you get a single binary with no runtime to install, and it's fast.

You *could* build HTML with `format!` and `write!`. We'll start that way, notice it hurting, and then
move to a template engine. On the way we'll pick up a new kind of test that is well suited to big
blobs of output like HTML.

## The plan

In [Reading files](reading-files.md) we turned a folder of markdown files into a list of posts:

```rust
pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}
```

Now we want to show those posts to readers. The blog needs two kinds of page:

1. **A post page** shows one post. The body is markdown, so it has to become HTML along the way.
2. **An index page** lists every post, each with a link to its own page.

Both pages should share the usual frame: `<html>`, a `<head>`, some navigation and a footer, so the
site looks the same everywhere.

Our functions will write to anything that implements [`std::io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html).
Whoever calls us decides where the HTML goes:

- a `File`, to generate a static site
- the body of an HTTP response
- standard output, while you're poking around
- a `Vec<u8>`, which is exactly what a test wants

The library gets its own crate. A real project would call it `blogrenderer`; ours are called
`blogrenderer-v1`, `blogrenderer-v2` and so on, one for each step. To keep every step self-contained,
the crate has its own copy of `Post`. In a real code base it would come from the `blogposts` crate of
the last chapter.

## The title

The whole job sounds big: layout, markdown, tags, an index. What is the smallest piece that does
something useful? A post page that shows only the title. We don't care about the exact markup yet;
an `<h1>` will do.

### Write the test first

The test goes in `tests/renderer.rs`, so it uses the crate the way a caller would:

```rust
use blogrenderer_v1::{Post, render};

#[test]
fn converts_a_single_post_into_html() {
    // given
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };
    let mut buffer = Vec::new();

    // when
    render(&mut buffer, &post).expect("rendering should not fail");

    // then
    let got = String::from_utf8(buffer).expect("output should be UTF-8");
    assert_eq!(got, "<h1>hello world</h1>");
}
```

`Vec<u8>` implements `Write`, so it can stand in for a file or a network connection. Once `render`
is done, we turn the bytes into a `String` and compare.

Writing to something can fail (the disk is full, the client went away), so `render` will return a
`Result`. In a test, `expect` is fine: if it fails, the test fails with our message.

### Try to run the test

```text
error[E0432]: unresolved imports `blogrenderer_v1::Post`, `blogrenderer_v1::render`
 --> tests/renderer.rs:1:23
  |
1 | use blogrenderer_v1::{Post, render};
  |                       ^^^^  ^^^^^^ no `render` in the root
  |                       |
  |                       no `Post` in the root
```

### Make it compile, then watch it fail

Add the struct and a `render` that writes nothing to `src/lib.rs`:

```rust
use std::io::{self, Write};

pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}

pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    Ok(())
}
```

The compiler points out that `w` and `post` are unused. That's fair, and it'll be fixed in a minute.
The test now runs and fails:

```text
assertion `left == right` failed
  left: ""
 right: "<h1>hello world</h1>"
```

`&mut impl Write` reads as "a mutable borrow of some type that implements `Write`". We need `mut`
because writing changes the writer. `&Post` is a shared borrow: we only read the post, and the caller
keeps it.

### Write enough code to make it pass

```rust
pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    write!(w, "<h1>{}</h1>", post.title)
}
```

The [`write!`](https://doc.rust-lang.org/std/macro.write.html) macro works like `format!`, but sends
the text to a writer and returns an `io::Result<()>`. That's exactly what `render` returns, so we hand
it straight back.

No template engine yet, and that's on purpose. We've proved the shape of the API (a writer and a
post go in, a `Result` comes out) with one line of code. The template engine can come once the tests
tell us we need it.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v1).

## Description and tags

### Write the test first

Ask for more of the post in the expected output:

```rust
    // then
    let got = String::from_utf8(buffer).expect("output should be UTF-8");
    let want = "<h1>hello world</h1>
<p>This is a description</p>
Tags: <ul><li>rust</li><li>tdd</li></ul>";
    assert_eq!(got, want);
```

A normal Rust string literal can span several lines, and the line breaks become part of the string.

Typing markup into a test string already feels clumsy, and there's no `<head>` or body yet. Let's
put up with it for one more step.

### Try to run the test

```text
assertion `left == right` failed
  left: "<h1>hello world</h1>"
 right: "<h1>hello world</h1>\n<p>This is a description</p>\nTags: <ul><li>rust</li><li>tdd</li></ul>"
```

### Write enough code to make it pass

My first attempt:

```rust
pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    write!(w, "<h1>{}</h1>", post.title)?;
    write!(w, "<p>{}</p>", post.description)?;
    write!(w, "Tags: <ul>")?;
    for tag in &post.tags {
        write!(w, "<li>{tag}</li>")?;
    }
    write!(w, "</ul>")
}
```

```text
assertion `left == right` failed
  left: "<h1>hello world</h1><p>This is a description</p>Tags: <ul><li>rust</li><li>tdd</li></ul>"
 right: "<h1>hello world</h1>\n<p>This is a description</p>\nTags: <ul><li>rust</li><li>tdd</li></ul>"
```

The line breaks are missing. A browser wouldn't care, but our test compares strings exactly, so it
does. Swap the first two `write!` calls for `writeln!`, which adds a newline:

```rust
pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    writeln!(w, "<h1>{}</h1>", post.title)?;
    writeln!(w, "<p>{}</p>", post.description)?;
    write!(w, "Tags: <ul>")?;
    for tag in &post.tags {
        write!(w, "<li>{tag}</li>")?;
    }
    write!(w, "</ul>")
}
```

The test passes. Every `?` hands a write error back to the caller straight away, so error handling
takes one character per line. The real problems are elsewhere:

- The page is scattered over format strings. Picture it with a `<head>`, navigation and a footer.
- Nothing is escaped. A post titled `<script>…</script>` would end up in the page as a real script.

Still, the test passes and the code works. That's the moment to change the design.

> **Coming from Go:** each `fmt.Fprintf` in Go returns an error you check by hand, so the Go version
> of this function is mostly `if err != nil`. In Rust, `?` takes care of that part.

### Refactor

#### Templates with askama

Rust's standard library has no template engine, but the [askama](https://docs.rs/askama) crate is a
popular one. Its syntax comes from Jinja (if you've used Django, Twig or Jinja, you know it already):
`{{ ... }}` prints a value, `{% ... %}` runs control flow such as loops and conditions.

What makes askama unusual is *when* it does its work. A derive macro reads the template **at compile
time** and turns it into ordinary Rust code that writes the output. You describe the data with a
struct, and askama implements its `Template` trait for you.

Add the dependency to the crate's `Cargo.toml`:

```toml
[dependencies]
askama = { workspace = true }
```

Then replace the body of `render`:

```rust
use std::io::{self, Write};

use askama::Template;

pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}

#[derive(Template)]
#[template(
    source = "<h1>{{ post.title }}</h1>\n<p>{{ post.description }}</p>\nTags: <ul>{% for tag in post.tags %}<li>{{ tag }}</li>{% endfor %}</ul>",
    ext = "html"
)]
struct PostPage<'a> {
    post: &'a Post,
}

pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    PostPage { post }.write_into(w)
}
```

Step by step:

- `PostPage` holds the data the template can see: a borrowed `Post`, no copying. The lifetime `'a`
  says a `PostPage` can't outlive the post it borrows. It only lives for one call, so that's easy.
- `source` is the template itself. `ext = "html"` tells askama we're producing HTML, which turns on
  escaping. More on that later.
- Inside the template, `post.title` is plain field access, and `{% for tag in post.tags %}` loops
  over the `Vec`.
- `write_into` comes from the `Template` trait. It renders straight into any `io::Write`. That's why
  `use askama::Template;` has to be there: a trait's methods can only be called when the trait is in
  scope.

The test passes without changes, which is what a refactor should look like.

Now see what happens when we get the template wrong. Misspell a field, `{{ post.titel }}`:

```text
error[E0609]: no field `titel` on type `&'a Post`
  --> src/lib.rs:12:10
   |
12 | #[derive(Template)]
   |          ^^^^^^^^ unknown field
```

Or forget `{% endfor %}`:

```text
error: expected `endfor` to terminate `for` node, found nothing
         --> <source attribute>:3:13
       "for tag in post.tags %}<li>{{ tag }}</li></ul>"
  --> src/lib.rs:14:14
```

Both are compile errors. A broken template never makes it into a running program, so `render` has
nothing left to report except write errors.

> **Coming from Go:** `html/template` parses templates at run time. `Parse` can return an error, and
> a misspelt field only shows up when `Execute` runs. With askama, `cargo build` does both checks.

#### Moving the template into a file

HTML inside a Rust string attribute is no fun to edit: no highlighting, no formatting, escaped
newlines. askama can read the template from a file instead. By default it looks in a `templates`
folder next to `Cargo.toml`. Create `templates/blog.html`:

```html
<h1>{{ post.title }}</h1>
<p>{{ post.description }}</p>
Tags: <ul>{% for tag in post.tags %}<li>{{ tag }}</li>{% endfor %}</ul>
```

and point the struct at it with `path`:

```rust
#[derive(Template)]
#[template(path = "blog.html")]
struct PostPage<'a> {
    post: &'a Post,
}
```

The file extension now tells askama it's HTML, so `ext` can go. The test still passes. The file
ends with a newline, as files do, but askama drops one trailing newline, so the output doesn't
change.

The template is read when the crate *compiles*, and its content becomes part of the binary. There's
no `templates` folder to ship next to your program and no path that's only correct on your laptop.
Cargo also notices when the file changes and rebuilds.

> **Coming from Go:** in Go you'd reach for `//go:embed` to bake templates into the binary. askama
> does that for you as a side effect of compiling them.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v2).

## Snapshot tests

The template is still squashed together. Let's give it some room:

```html
<h1>{{ post.title }}</h1>

<p>{{ post.description }}</p>

Tags: <ul>{% for tag in post.tags %}<li>{{ tag }}</li>{% endfor %}</ul>
```

The page means exactly the same, but the test disagrees:

```text
assertion `left == right` failed
  left: "<h1>hello world</h1>\n\n<p>This is a description</p>\n\nTags: <ul><li>rust</li><li>tdd</li></ul>"
 right: "<h1>hello world</h1>\n<p>This is a description</p>\nTags: <ul><li>rust</li><li>tdd</li></ul>"
```

We could paste the new blank lines into the test. But the page will grow to dozens of lines, and
every tweak of the markup would mean hand-editing a long string inside a Rust file. Those edits are
dull, easy to get wrong, and they make tests a nuisance.

### Approving output instead of typing it

A **snapshot test** (also called an approval test or a golden-file test) flips this around. You don't
write down the expected output. The test saves whatever the code produces to a file, you read it, and
if it's right, you *approve* it. From then on the test compares each new run with the approved file
and shows you a diff when they differ.

The [insta](https://insta.rs) crate does this for Rust. It's only needed by the tests, so it's a
dev-dependency:

```toml
[dev-dependencies]
insta = { workspace = true }
```

First put the template back the way it was, so we start from green. Then swap the assertion for a
snapshot:

```rust
    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    insta::assert_snapshot!(html);
}
```

Run `cargo test`. Nothing has been approved yet, so the test fails:

```text
stored new snapshot .../tests/snapshots/renderer__converts_a_single_post_into_html.snap.new
test converts_a_single_post_into_html ... FAILED

failures:

---- converts_a_single_post_into_html stdout ----
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ Snapshot Summary ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Snapshot file: tests/snapshots/renderer__converts_a_single_post_into_html.snap
Snapshot: converts_a_single_post_into_html
Source: tests/renderer.rs:19
────────────────────────────────────────────────────────────────────────────────
Expression: html
────────────────────────────────────────────────────────────────────────────────
+new results
────────────┬───────────────────────────────────────────────────────────────────
          1 │+<h1>hello world</h1>
          2 │+<p>This is a description</p>
          3 │+Tags: <ul><li>rust</li><li>tdd</li></ul>
────────────┴───────────────────────────────────────────────────────────────────
To update snapshots run `cargo insta review` or set `INSTA_UPDATE=always`
Stopped on the first failure. Run `cargo insta test` to run all snapshots.
```

insta wrote what it saw to a file ending in `.snap.new`, in `tests/snapshots/` next to the test. The
name is the test file plus the test function. The diff in the output shows only new lines, because
there's nothing to compare against yet.

Read the output. It's what we expect, so approve it. There are three ways:

1. Rename the file: drop the `.new`, so it ends in `.snap`.
2. Run the tests once with `INSTA_UPDATE=always`. Every snapshot that doesn't match gets overwritten
   with the new output, so only do this once you've read the diffs.
   ```sh
   INSTA_UPDATE=always cargo test
   ```
3. Install the companion tool with `cargo install cargo-insta`, then run `cargo insta review`. It
   goes through the pending snapshots one at a time and lets you accept or reject each one.

The approved file is plain text with a small header:

```text
---
source: tests/renderer.rs
expression: html
---
<h1>hello world</h1>
<p>This is a description</p>
Tags: <ul><li>rust</li><li>tdd</li></ul>
```

Run `cargo test` again: green. **Commit the `.snap` files.** They're the expected output of your
tests, and without them the tests fail on every other machine. Don't commit `.snap.new` files. On a
CI server (insta checks the `CI` environment variable), insta writes nothing at all: an unapproved
or changed snapshot just fails the build. That's what you want there.

Now space out the template again and run the tests:

```text
-old snapshot
+new results
────────────┬───────────────────────────────────────────────────────────────────
    1     1 │ <h1>hello world</h1>
          2 │+
    2     3 │ <p>This is a description</p>
          4 │+
    3     5 │ Tags: <ul><li>rust</li><li>tdd</li></ul>
────────────┴───────────────────────────────────────────────────────────────────
```

The diff tells you exactly what changed: two blank lines. That's what we meant to do, so approve it
and move on. Changing the markup now takes seconds, and you still see every change before it's
locked in.

Snapshot tests are useful well beyond HTML. Any large output (a report, a serialised config, an
error message with lots of detail) is easier to check by eye once than to spell out in an assertion.
insta can also snapshot any value that implements `Debug` with `assert_debug_snapshot!`.

### Is this still test-driven?

Not really, and that's fine. A snapshot is recorded *after* the code runs, so it can't drive the
design. You could write the `.snap` file by hand first and then change the template until it matches,
but that's ceremony for its own sake.

TDD did its job earlier: it gave us the API (`render`, its arguments and its return type) in small,
checked steps. For pure markup changes the loop is now:

1. change the template a little
2. run the tests
3. read the diff
4. approve it, or fix the template

Keep the changes small, so each diff is easy to read. When a change touches *code* rather than
markup, like a new function, a new argument or new behaviour, go back to writing a failing test
first.

## A layout for every page

A real page needs a `<head>`, navigation and a footer, and every page of the site should share them.
askama supports Jinja's *template inheritance*: a base template defines the frame and leaves named
**blocks** open, and other templates fill them in.

Create `templates/base.html`:

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>{% block title %}Test-first notes{% endblock %}</title>
</head>
<body>
<nav>
    <a href="/">home</a>
    <a href="/about">about</a>
    <a href="/archive">archive</a>
</nav>
<main>
{% block content %}{% endblock %}
</main>
<footer>
    <p>Every post on this site was written test-first.</p>
</footer>
</body>
</html>
```

And make `templates/blog.html` extend it:

```html
{% extends "base.html" %}

{% block title %}{{ post.title }}{% endblock %}

{% block content %}
<h1>{{ post.title }}</h1>

<p>{{ post.description }}</p>

Tags: <ul>{% for tag in post.tags %}<li>{{ tag }}</li>{% endfor %}</ul>
{% endblock %}
```

`{% extends %}` goes at the top. Each `{% block %}` in the child replaces the block of the same name
in the base. Blocks the child leaves out keep the base's default content: a page that doesn't
override `title` gets "Test-first notes". The Rust code doesn't change at all, because the
`PostPage` struct still points at `blog.html`.

For smaller shared pieces there's also `{% include "nav.html" %}`, which pastes one template into
another.

> **Coming from Go:** Go templates share markup by defining named templates ("top", "bottom") and
> calling them from each page. askama can include templates too, but inheritance means the
> `<html>`…`</html>` frame lives in one file, with both ends of every tag together.

Run the tests. The diff is long this time, a column of `+` lines around the old content. Read it,
approve it, and the snapshot now holds the whole page:

```text
---
source: code/blogrenderer/v3/tests/renderer.rs
expression: html
---
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>hello world</title>
</head>
<body>
<nav>
    <a href="/">home</a>
    <a href="/about">about</a>
    <a href="/archive">archive</a>
</nav>
<main>

<h1>hello world</h1>

<p>This is a description</p>

Tags: <ul><li>rust</li><li>tdd</li></ul>

</main>
<footer>
    <p>Every post on this site was written test-first.</p>
</footer>
</body>
</html>
```

(Inside a Cargo workspace the `source` path is relative to the workspace root, so yours may look
different. That doesn't matter: insta compares the content below the second `---`, not the header.)

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v3).

## How fast is it?

Template engines that parse at run time push you to parse once, when the program starts, and keep
the result around, rather than parsing again for every page. Does that apply here? A benchmark
answers that better than guessing.

Rust's built-in benchmark support is still unstable, so we use the
[criterion](https://docs.rs/criterion) crate. Benchmarks live in `benches/` and need an entry in
`Cargo.toml`:

```toml
[dev-dependencies]
insta = { workspace = true }
criterion = { workspace = true }

[[bench]]
name = "render"
harness = false
```

`harness = false` switches off the default benchmark runner, because criterion brings its own
`main`. Here's `benches/render.rs`:

```rust
use std::hint::black_box;
use std::io;

use blogrenderer_v4::{Post, render};
use criterion::{Criterion, criterion_group, criterion_main};

fn render_a_post(c: &mut Criterion) {
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };

    c.bench_function("render a post", |b| {
        b.iter(|| render(&mut io::sink(), black_box(&post)))
    });
}

criterion_group!(benches, render_a_post);
criterion_main!(benches);
```

- [`io::sink()`](https://doc.rust-lang.org/std/io/fn.sink.html) is a writer that throws everything
  away, so we measure rendering and not disk speed.
- [`black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html) stops the optimiser from
  noticing that the post never changes and skipping work.
- `b.iter` runs the closure many times. criterion picks the number of runs and does the statistics.

Run it with `cargo bench -p blogrenderer-v4`:

```text
render a post           time:   [33.729 ns 33.918 ns 34.116 ns]
```

About 34 nanoseconds per page. The three numbers are the lower bound, the best estimate and the upper
bound. There's nothing to save here: askama finished all its parsing before the program existed. What
runs is a handful of writes and the escaping of each value. Parsing once comes for free.

### A renderer value anyway

Even so, it's worth giving callers a value to hold on to, a `PostRenderer`. It groups the
rendering functions (an index page is next), and later it can carry settings, so callers won't have
to change. This changes the API, so the test changes first:

```rust
use blogrenderer_v4::{Post, PostRenderer};

#[test]
fn converts_a_single_post_into_html() {
    // given
    let renderer = PostRenderer::new();
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };
    let mut buffer = Vec::new();

    // when
    renderer
        .render(&mut buffer, &post)
        .expect("rendering should not fail");

    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    insta::assert_snapshot!(html);
}
```

The compiler complains that `PostRenderer` doesn't exist. Here it is:

```rust
/// Turns posts into HTML pages.
#[derive(Debug, Default)]
pub struct PostRenderer;

impl PostRenderer {
    pub fn new() -> Self {
        PostRenderer
    }

    pub fn render(&self, w: &mut impl Write, post: &Post) -> io::Result<()> {
        PostPage { post }.write_into(w)
    }
}
```

`pub struct PostRenderer;` is a *unit struct*, a type with no fields. Note that `new` returns a
plain `Self`, not a `Result`: making a renderer can't fail, because there's nothing to parse. The
`Default` derive keeps clippy happy. It expects any type with an argument-less `new` to implement
`Default` as well.

> **Coming from Go:** a Go renderer like this would parse the templates in its constructor, so the
> constructor returns `(*PostRenderer, error)` and every caller handles a failure that, in practice,
> only a typo in a template can cause. Here that typo is a compile error.

Update the benchmark the same way:

```rust
    let renderer = PostRenderer::new();

    c.bench_function("render a post", |b| {
        b.iter(|| renderer.render(&mut io::sink(), black_box(&post)))
    });
```

and run it again. criterion remembers the last run and compares:

```text
render a post           time:   [36.403 ns 36.787 ns 37.162 ns]
                        change: [+5.7915% +7.4010% +9.1168%] (p = 0.00 < 0.05)
                        Performance has regressed.
```

Seven percent slower? The code that runs is the same as before. I ran the benchmark once more
without changing anything, and criterion reported a 5% *improvement*. At a few dozen nanoseconds,
whatever else the laptop is doing (the browser, the fan, other builds) makes that much difference. Use
benchmarks to spot big changes: a factor of two, or a jump from nanoseconds to microseconds. Don't
chase single-digit percentages on a busy machine.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v4).

## An index page

The post page still doesn't render the body, the markdown part. We'll get there. First, the
second kind of page: a list of all posts, each title linking to the post's own page. This adds to
the API, so we're back to writing the test first.

### Write the test first

```rust
#[test]
fn renders_an_index_of_posts() {
    // given
    let renderer = PostRenderer::new();
    let posts = vec![
        Post {
            title: "Hello World".to_string(),
            ..Default::default()
        },
        Post {
            title: "Hello World 2".to_string(),
            ..Default::default()
        },
    ];
    let mut buffer = Vec::new();

    // when
    renderer
        .render_index(&mut buffer, &posts)
        .expect("rendering should not fail");

    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    let want = r#"<ol><li><a href="/post/hello-world">Hello World</a></li><li><a href="/post/hello-world-2">Hello World 2</a></li></ol>"#;
    assert_eq!(html, want);
}
```

Writing this test meant making some decisions:

- The index only needs titles. `..Default::default()` is *struct update syntax*: set the fields you
  name, and take the rest from `Post::default()`. That saves inventing descriptions and bodies the
  test doesn't care about.
- Links go to `/post/<something>`, and that something is the title in lower case with hyphens
  instead of spaces, a *slug*. Spaces in URLs are trouble.
- `render_index` takes a slice, `&[Post]`. Callers can pass a `Vec`, an array or part of either.
- We assert on an exact string rather than a snapshot. This is new behaviour, so we decide the
  answer up front and let the test hold us to it.

### Try to run the test

```text
error[E0277]: the trait bound `Post: Default` is not satisfied
  --> tests/renderer.rs:32:15
   |
32 |             ..Default::default()
   |               ^^^^^^^^^^^^^^^^^^ the trait `Default` is not implemented for `Post`

error[E0599]: no method named `render_index` found for struct `PostRenderer` in the current scope
  --> tests/renderer.rs:43:10
   |
42 |     renderer
43 |         .render_index(&mut buffer, &posts)
   |          ^^^^^^^^^^^^
   |
help: there is a method `render` with a similar name
```

(The `Default` error appears twice, once for each post.)

### Make it compile, then watch it fail

`Post` can derive `Default`: empty strings and an empty `Vec`. Add `Debug` while we're there, since
it's handy whenever a test prints a post:

```rust
#[derive(Debug, Default)]
pub struct Post {
```

And a `render_index` that writes nothing:

```rust
    pub fn render_index(&self, _w: &mut impl Write, _posts: &[Post]) -> io::Result<()> {
        Ok(())
    }
```

The underscores tell the compiler the unused parameters are deliberate.

```text
assertion `left == right` failed
  left: ""
 right: "<ol><li><a href=\"/post/hello-world\">Hello World</a></li><li><a href=\"/post/hello-world-2\">Hello World 2</a></li></ol>"
```

### Write enough code to make it pass

A second template struct, with an inline template for now. Moving it to a file can wait until the
test is green:

```rust
#[derive(Template)]
#[template(
    source = r#"<ol>{% for post in posts %}<li><a href="/post/{{ post.title }}">{{ post.title }}</a></li>{% endfor %}</ol>"#,
    ext = "html"
)]
struct IndexPage<'a> {
    posts: &'a [Post],
}
```

```rust
    pub fn render_index(&self, w: &mut impl Write, posts: &[Post]) -> io::Result<()> {
        IndexPage { posts }.write_into(w)
    }
```

The `r#"..."#` raw string lets the template contain double quotes without escaping them. Close, but
not there yet:

```text
assertion `left == right` failed
  left: "<ol><li><a href=\"/post/Hello World\">Hello World</a></li><li><a href=\"/post/Hello World 2\">Hello World 2</a></li></ol>"
 right: "<ol><li><a href=\"/post/hello-world\">Hello World</a></li><li><a href=\"/post/hello-world-2\">Hello World 2</a></li></ol>"
```

The title goes into the link unchanged. We can't change the titles in the posts themselves, because
the link *text* should still read "Hello World". We need the same value in two forms.

> **Coming from Go:** Go's `html/template` knows it's writing inside an `href` and percent-encodes
> the space as `%20`. askama's escaping doesn't depend on where the value ends up: it always replaces
> `<`, `>`, `&`, `"` and `'`, and leaves spaces alone. Neither gives us a slug, though.

#### Option one: a filter

askama lets you write your own *filters*, functions that a template applies with `|`. They live in a
module called `filters` next to the template struct:

```rust
mod filters {
    use std::fmt::Display;

    #[askama::filter_fn]
    pub fn slug(title: impl Display, _: &dyn askama::Values) -> askama::Result<String> {
        Ok(title.to_string().to_lowercase().replace(' ', "-"))
    }
}
```

and the template uses it like a built-in filter:

```html
<a href="/post/{{ post.title|slug }}">{{ post.title }}</a>
```

The test passes. The second parameter gives filters access to extra runtime values. We don't need
it, but the signature has to include it.

#### Should templates contain logic?

It works, but think about where the slug rule now lives: in a function that only a template can
call. How would you test it? You would have to render a page and search the markup. That's fine
for "does the page look right?" but a poor way to pin down rules with edge cases. What happens to
apostrophes, double spaces, umlauts? Each question would mean another full page in a snapshot.

Logic belongs in plain Rust functions that you can test with plain unit tests. Templates should only
*show* data that has already been prepared for them. That's the idea behind "logic-less" templates,
and askama, unlike some engines, won't stop you from breaking it. You have to choose to follow it.

Two ways to keep the logic out:

1. **A method on `Post`**, say `sanitised_title()`. It's easy to unit test, and askama templates can
   call methods because they compile to Rust. The downside: the domain type now carries a detail of
   the web page. Do that often enough and `Post` collects every view's helper methods.
2. **A view model**: a separate struct holding exactly what one page shows, already formatted, built
   from the `Post` before rendering. The cleanest separation, but more code to write and map.

For one small method, the first option is fine. If the gap between what `Post` holds and what pages
need grows, switch to view models. (Spoiler: the body of a post will push us there, and askama makes
it easy.)

So the filter goes, and `Post` gets a method:

```rust
impl Post {
    /// The title in a form that can be used in a URL: lower case, with hyphens instead of spaces.
    pub fn sanitised_title(&self) -> String {
        self.title.to_lowercase().replace(' ', "-")
    }
}
```

with a unit test of its own in `src/lib.rs`, fast and free of HTML:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitised_title_is_lower_case_with_hyphens_instead_of_spaces() {
        let post = Post {
            title: "Hello World 2".to_string(),
            ..Default::default()
        };

        assert_eq!(post.sanitised_title(), "hello-world-2");
    }
}
```

The template calls the method:

```html
<a href="/post/{{ post.sanitised_title() }}">{{ post.title }}</a>
```

Both tests pass.

### Refactor

Move the index template into `templates/index.html` and give it the shared layout:

```html
{% extends "base.html" %}

{% block content %}
<ol>{% for post in posts %}<li><a href="/post/{{ post.sanitised_title() }}">{{ post.title }}</a></li>{% endfor %}</ol>
{% endblock %}
```

```rust
#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage<'a> {
    posts: &'a [Post],
}
```

The exact-string test has done its job: it made us decide on the URL format and the API. From here
on the index markup will change the way the post page does, so switch its assertion to a snapshot
too:

```rust
    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    insta::assert_snapshot!(html);
```

Run the tests, read the new snapshot and approve it. The interesting part:

```text
<main>

<ol><li><a href="/post/hello-world">Hello World</a></li><li><a href="/post/hello-world-2">Hello World 2</a></li></ol>

</main>
```

The index doesn't override the `title` block, so its `<title>` is the base's default.

Each template is checked against its struct at compile time. If someone renames `index.html`, or a
field it uses, the build fails before any test runs.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v5).

## Rendering the markdown body

The body of a post is markdown, and it should reach the reader as HTML. Writing a markdown parser
would be a project in itself, so we'll use the [pulldown-cmark](https://docs.rs/pulldown-cmark) crate.

### On testing other people's code

There's no point testing that pulldown-cmark turns `**bold**` into `<strong>bold</strong>`. Its
authors have tests for that, and if we copied their job into our tests we'd also have to maintain
it. Converting markdown is an implementation detail of rendering a post. The snapshot of the post page
will show the result, and that's enough confidence for us.

### A body worth rendering

First, give the test post a body with some actual markdown:

```rust
        body: "This is a post about **testing**.\n\n## Why bother?\n\n- fast feedback\n- safe refactoring".to_string(),
```

Run the tests. They pass! The template never prints the body, so a snapshot can't tell that
something is missing. A snapshot checks what's *there*, not what *should* be there. Reading new
snapshots carefully, with what the page ought to contain in mind, is part of the job.

### Markdown to HTML

Add the dependency:

```toml
[dependencies]
askama = { workspace = true }
pulldown-cmark = { workspace = true }
```

Converting takes three steps: build a `Parser` over the text, then let `push_html` walk the parser's
events and append HTML to a `String`. Markdown has optional extensions such as tables and
strikethrough, picked with `Options`. That's a setting, and our `PostRenderer` is a good place for it:

```rust
use pulldown_cmark::{Options, Parser, html};
```

```rust
/// Turns posts into HTML pages.
#[derive(Debug)]
pub struct PostRenderer {
    markdown_options: Options,
}

impl PostRenderer {
    pub fn new() -> Self {
        PostRenderer {
            markdown_options: Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
        }
    }

    pub fn render(&self, w: &mut impl Write, post: &Post) -> io::Result<()> {
        let page = PostPage {
            post,
            html_body: self.markdown_to_html(&post.body),
        };
        page.write_into(w)
    }

    pub fn render_index(&self, w: &mut impl Write, posts: &[Post]) -> io::Result<()> {
        IndexPage { posts }.write_into(w)
    }

    fn markdown_to_html(&self, markdown: &str) -> String {
        let parser = Parser::new_ext(markdown, self.markdown_options);
        let mut html_body = String::new();
        html::push_html(&mut html_body, parser);
        html_body
    }
}
```

A `Parser` is an iterator over a single piece of text, and `push_html` consumes it. So we make a
new one for each post. That's cheap, and you couldn't reuse one anyway. `Options` is a small set of
flags that we copy into each parser.

The derived `Default` no longer fits: it would create a renderer with *no* options, unlike `new`.
Remove it, and clippy speaks up:

```text
warning: you should consider adding a `Default` implementation for `PostRenderer`
  --> src/lib.rs:41:5
   |
41 | /     pub fn new() -> Self {
42 | |         PostRenderer {
43 | |             markdown_options: Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
44 | |         }
45 | |     }
   | |_____^
   |
   = note: `#[warn(clippy::new_without_default)]` on by default
help: try adding this
   |
67 + impl Default for PostRenderer {
68 +     fn default() -> Self {
69 +         Self::new()
70 +     }
71 + }
```

We follow its suggestion, so both ways of making a renderer agree.

The template struct gets a field for the converted body:

```rust
#[derive(Template)]
#[template(path = "blog.html")]
struct PostPage<'a> {
    post: &'a Post,
    html_body: String,
}
```

Look at what `PostPage` has become: a private struct holding exactly what the post page shows, some
of it borrowed straight from the `Post`, some of it prepared for display. That's the view model from
the index section, and we didn't have to invent a new type for it. In askama, the struct you derive
`Template` on *is* the view model. It's private, so the rest of the crate and its callers never see
it.

### Escaping, and when to switch it off

Print the body in `blog.html`, below the tags:

```html
Tags: <ul>{% for tag in post.tags %}<li>{{ tag }}</li>{% endfor %}</ul>

{{ html_body }}
{% endblock %}
```

and look at the snapshot diff:

```text
   19    19 │ Tags: <ul><li>rust</li><li>tdd</li></ul>
   20    20 │ 
         21 │+&#60;p&#62;This is a post about &#60;strong&#62;testing&#60;/strong&#62;.&#60;/p&#62;
         22 │+&#60;h2&#62;Why bother?&#60;/h2&#62;
         23 │+&#60;ul&#62;
         24 │+&#60;li&#62;fast feedback&#60;/li&#62;
         25 │+&#60;li&#62;safe refactoring&#60;/li&#62;
         26 │+&#60;/ul&#62;
```

askama did what it's there for. Because the template is HTML, every `{{ ... }}` value gets escaped:
`<` becomes `&#60;`, `>` becomes `&#62;`, and so on. The browser would show the tags as text instead
of running them. That's the right default. A title or a comment field that a stranger fills in should
never be able to add a `<script>` to your page.

Our body is different: it *is* HTML, and we made it on purpose. The `safe` filter tells askama to
print a value as it is:

```html
{{ html_body|safe }}
```

```text
   19    19 │ Tags: <ul><li>rust</li><li>tdd</li></ul>
   20    20 │ 
         21 │+<p>This is a post about <strong>testing</strong>.</p>
         22 │+<h2>Why bother?</h2>
         23 │+<ul>
         24 │+<li>fast feedback</li>
         25 │+<li>safe refactoring</li>
         26 │+</ul>
```

That's what we want. Approve it.

`|safe` is a promise you make to the template, so be sure it's true. pulldown-cmark passes any raw
HTML inside the markdown straight through: a post containing `<script>` keeps its script. On our blog
the authors are us, so we trust them. If strangers could submit markdown, you'd drop the HTML events
from the parser (`Event::Html` and `Event::InlineHtml`) or run the result through an HTML sanitiser
before marking it safe.

> **Coming from Go:** `|safe` plays the part of Go's `template.HTML` type. In Go you mark trust by
> converting a string's type in your code. In askama you mark it where the value is printed, in the
> template.

### A test for escaping

Escaping protects users, so it's worth a test of its own, written about *our* page rather than
about askama:

```rust
#[test]
fn escapes_html_in_the_title() {
    // given
    let renderer = PostRenderer::new();
    let post = Post {
        title: "<script>alert('gotcha')</script>".to_string(),
        ..Default::default()
    };
    let mut buffer = Vec::new();

    // when
    renderer
        .render(&mut buffer, &post)
        .expect("rendering should not fail");

    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    assert!(
        !html.contains("<script>"),
        "the title was not escaped:\n{html}"
    );
}
```

The second argument of `assert!` is a message, formatted like `format!`, so a failure prints the
whole page.

It passes the first time we run it, which should make you suspicious: a test you've never seen fail
might not test anything. So break the code on purpose. Put `|safe` on the title in `blog.html`:

```html
<h1>{{ post.title|safe }}</h1>
```

```text
thread 'escapes_html_in_the_title' panicked at tests/renderer.rs:68:5:
the title was not escaped:
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>&#60;script&#62;alert(&#39;gotcha&#39;)&#60;/script&#62;</title>
</head>
...
<main>

<h1><script>alert('gotcha')</script></h1>
```

The `<title>` is still escaped, but the `<h1>` carries a live script, and the test catches it. Undo
the change. If someone adds a careless `|safe` later, this test will catch it.

### The price of markdown

The benchmark still runs. criterion compares with the last run, from before the markdown:

```text
render a post           time:   [290.47 ns 305.95 ns 324.33 ns]
                        change: [+725.99% +765.89% +805.27%] (p = 0.00 < 0.05)
                        Performance has regressed.
```

This is the kind of change worth noticing: about nine times slower, because parsing markdown is
real work and filling in the template barely was. It's also nothing to worry about. At 300 ns a
post, one core renders over three million posts a second. If it ever matters, you know where the time
goes: you could convert each body once, when the posts are loaded, rather than on every request.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/blogrenderer/v6).

## Wrapping up

Combine this chapter with [Reading files](reading-files.md) and you have the core of a static site
generator: read a folder of markdown posts, render each into a page, render an index, write them all
to disk. Add a stylesheet and it's a blog. The same idea works for any data source, like a database
or an API: fetch data, fill in a template, send HTML. That's often all a website needs.

### Rust

- askama compiles templates at build time. A typo in a field name or an unclosed `{% for %}` is a
  compiler error, and the templates end up inside the binary with nothing to ship alongside.
- A `#[derive(Template)]` struct declares exactly what a template can see. Keep it private, borrow
  what you can, and add fields for prepared values. That struct is your view model.
- Templates ending in `.html` are escaped automatically. `|safe` switches escaping off for one value,
  so use it only for HTML you produced or trust.
- Blocks and `{% extends %}` give every page the same frame. `{% include %}` shares smaller pieces.
- Accepting `&mut impl Write` lets the same code write to files, sockets, `io::sink()` or a
  `Vec<u8>` in tests.
- Struct update syntax, `..Default::default()`, keeps test data short.
- criterion benchmarks go in `benches/` with `harness = false`. criterion compares each run with the
  previous one. Trust big changes, not small percentages.

### TDD

- Start without the library. A `write!` call was enough to settle the API before any template
  existed.
- Snapshot tests with insta handle big, changing output like HTML: run, read the diff, approve,
  commit the `.snap` files. In CI, insta only compares.
- Snapshots don't drive design. Use test-first for new behaviour and API changes, and snapshots
  for markup.
- A snapshot can only show what the code produced. Something missing from the page won't fail the
  test unless you notice it when you approve.
- Keep logic out of templates. A method or a view model can be unit tested; a filter can only be
  tested by rendering a page.
- A test that passes straight away has to be broken on purpose once, to prove it can fail.

### Not just HTML

askama decides how to escape from the file extension, and files ending in `.txt` or `.md` aren't
escaped. The same approach (a struct, a template, a snapshot test) works for emails, config files,
generated source code, or any other text your program produces.
