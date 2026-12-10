# Refactoring Checklist

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/refactoring-checklist)**

Every chapter so far has ended its TDD cycles with "Refactor", and most of the time we kept that step
short. This chapter is all about that third step: what counts as refactoring, what doesn't, and a
list of small, safe changes you can run through every time your tests go green.

It's a mostly-prose chapter. There's one running example, a small HTTP client, in a "before" crate
([v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/refactoring-checklist/v1)) and an "after" crate ([v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/refactoring-checklist/v2))
that share the same test.

Refactoring is a skill like any other. At first every rename feels like a decision. With practice
it becomes a reflex, and the code you leave behind gets steadily better without you having to
plan for it. To get there, it helps to be strict about one thing: knowing when you're refactoring
and when you're doing something else.

## Refactoring means the tests stay the same

Refactoring changes the structure of code without changing what it does. If the behaviour stays the
same, the tests that pin down that behaviour stay the same too. That's the whole definition, and
it's why refactoring sits *after* the green step: you've just written a test, it passes, and now you
may reshape the code as much as you like as long as you don't touch the test.

So while refactoring you **may**:

- add private functions, private fields, and new private types or traits
- change how a public function does its work
- rename local variables, reorder code, and split or merge private helpers

and you **may not**:

- change what the code does
- change the signature of a public function or method

because the tests depend on exactly those two things. If you notice you're editing tests to keep
them compiling or passing, stop and admit that you've moved on to something else. That's often fine,
but it needs a different kind of care.

Rust adds one wrinkle. A unit test in `mod tests` sits inside the module it tests, so it can call
private functions too. Every test that calls a private helper is glued to that helper: rename it,
merge it into its caller or change its arguments, and the test breaks even though nothing visible
changed. Testing a small private function while you build it is fine, but most of your tests should
go through the public API. Tests in the `tests/` folder can't see private items at all, which is why
the example in this chapter keeps its test there.

## Changing a signature is design work

Say a birthday greeter has grown a long argument list:

```rust
pub fn wish_happy_birthday(&self, age: u32, first_name: &str, last_name: &str, email: &str) -> String
```

Four loose values that always travel together want to be one type:

```rust
pub fn wish_happy_birthday_to(&self, person: &Person) -> String
```

That's a good change, but it isn't a refactoring. Every caller has to change, including the tests,
and probably other code too. You're **designing**. Design goes wrong more easily than refactoring
does, so this is exactly where you want the safety of small steps and tests going first.

In Rust the compiler makes a "change everything at once" approach painful. As long as one test in a
crate calls the old signature, the whole test target fails to compile and *no* test runs. Instead,
change it in parallel:

1. Write a test that calls the new method. Watch it fail to compile, then add the method.
2. Make the old method call the new one, and mark it `#[deprecated]`:

   ```rust
   #[deprecated(note = "use `wish_happy_birthday_to`, which takes a `Person`")]
   pub fn wish_happy_birthday(
       &self,
       age: u32,
       first_name: &str,
       last_name: &str,
       email: &str,
   ) -> String {
       self.wish_happy_birthday_to(&Person {
           age,
           first_name: first_name.to_string(),
           last_name: last_name.to_string(),
           email: email.to_string(),
       })
   }
   ```

3. Now the compiler hands you a to-do list. Everything still builds and every test runs, but each
   remaining caller gets a warning:

   ```text
   warning: use of deprecated method `BirthdayGreeter::wish_happy_birthday`: use `wish_happy_birthday_to`, which takes a `Person`
     --> src/lib.rs:41:39
      |
   41 |         let message = BirthdayGreeter.wish_happy_birthday(36, "Ada", "Lovelace", "ada@example.com");
      |                                       ^^^^^^^^^^^^^^^^^^^
      |
      = note: `#[warn(deprecated)]` on by default

   warning: use of deprecated method `BirthdayGreeter::wish_happy_birthday`: use `wish_happy_birthday_to`, which takes a `Person`
     --> src/lib.rs:51:39
      |
   51 |         let message = BirthdayGreeter.wish_happy_birthday(7, "Bo", "Peep", "bo@example.com");
      |                                       ^^^^^^^^^^^^^^^^^^^
   ```

4. Move the callers over one at a time, running the tests after each.
5. When the warnings are gone, delete the old method.

Each step leaves the code compiling and the tests green, so you can stop, commit, or go for lunch at
any point. If other crates or teams call your method, the deprecation warning reaches them too and
gives them time to move.

> **Coming from Go:** a Go package doesn't compile while any of its tests uses an old signature
> either, so the usual Go advice is to comment out the other tests while you drive the change
> through one of them. `#[deprecated]` gives you a gentler route in Rust: both methods live side by
> side, and the compiler finds the stragglers for you.

### Larger design changes

Some design changes are much bigger than one signature: splitting a module in two, changing how
data flows through the system, replacing a dependency. They take longer, involve more people and
more opinions, and there's rarely one right answer. Even so, you can usually get there in a string
of small steps, each of which keeps the tests passing. The parallel change above is one such
step, and you can repeat it over and over at a larger scale.

### Tidy details make the big picture visible

Those big design conversations only work when people can see the shape of the system. If reading
any function means untangling a pile of temporary variables, copy-pasted blocks and unexplained
numbers, all your attention goes into the details and none is left for the structure. Problems like
a type with too many jobs or a module in the wrong place stay hidden behind the mess.

That's why the refactor step happens in *every* cycle and not once a quarter. Small messes are cheap
to clean up while they're small. Left alone, people build on top of them, and every new feature
costs a bit more than the one before.

## A checklist for every refactor step

Each time your tests go green, take a moment to run through the list below. None of these changes
should need a change to your tests. If it does, look again: you may have changed behaviour by
accident.

Most of them are a keystroke in a good editor. Rust editors (VS Code, Zed, Helix, Neovim and
others) get their refactorings from [rust-analyzer](https://rust-analyzer.github.io), which offers
them as *code actions* or *assists*. Put the cursor on some code and open the code action menu
(`Ctrl+.` in VS Code, `Cmd+.` on a Mac). The ones you'll use most are:

- **Inline variable**: replace a variable with its value everywhere it's used.
- **Extract into variable**: give an expression a name.
- **Extract into function**: move the selected code into a new function, with parameters and a
  return type worked out for you.
- **Promote local to constant**: turn a `let` with a constant value into a `const`.
- **Rename** (`F2` in VS Code): rename a symbol everywhere it's used.

RustRover, JetBrains' Rust IDE, has its own versions of all of these, with the usual JetBrains
shortcuts. Whichever editor you use, learn these by heart. A refactoring that takes one keystroke
gets done. One that takes two minutes of careful typing usually doesn't.

### Inline variables

A variable that's used once, right after it's made, and whose name doesn't tell you anything new:

```rust
let url = format!("{base_url}/users/{id}");
let response = client.get(url).send().await?;
```

can be inlined:

```rust
let response = client.get(format!("{base_url}/users/{id}")).send().await?;
```

Don't take this too far. The goal isn't zero variables, and a chain of five calls in one expression
is harder to read than three named steps. Keep a variable when its name explains something the
expression doesn't.

Clippy spots the simplest case for you, a `let` that's returned right away:

```text
warning: returning the result of a `let` binding from a block
 --> src/lib.rs:4:5
  |
3 |     let names = widgets.iter().map(|(name, _)| name.clone()).collect();
  |     ------------------------------------------------------------------- unnecessary `let` binding
4 |     names
  |     ^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#let_and_return
  = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
  |
3 ~     
4 ~     widgets.iter().map(|(name, _)| name.clone()).collect()
  |
```

### Extract variables

The opposite move. If a function uses the same value or the same expression several times, give it
a name with *Extract into variable*. The name tells the reader what the value means, and the next
person who has to change it changes it in one place instead of hunting for every copy.

### Don't repeat yourself, with judgement

"Don't repeat yourself" (DRY) has a mixed reputation, and both sides have a point. Applied
mechanically, it produces helpers that merge two pieces of code just because they happen to look
alike today, with a flag parameter to tell the cases apart and a name nobody can explain. Ignored,
it leaves the same idea copied into six places, and someone eventually fixes a bug in five of them.

DRY was never about counting lines. It's about each *idea* living in one place. When you see
repetition, ask whether it's the same idea or a coincidence. Two functions that both format a
price are the same idea. Two structs that both have a `name` field probably aren't.

A useful warning sign is the parameter list. If your shared helper needs a long, confusing list of
arguments to cover all its callers, it's probably joining things that don't belong together. Clippy
has a blunt version of this signal: its `too_many_arguments` lint fires for functions with more than
seven parameters. And if making something DRY feels like a struggle, that's information too. Back
off and leave the repetition.

You build this judgement by trying. Make the change, look at the result, and if you don't like it,
throw it away with git. With good tests and source control, an experiment costs you a few minutes.

### Name your magic values

A *magic value* is a literal that shows up in the code without any explanation. Here are three HTTP
clients, each with the same unexplained timeout:

```rust
let orders = reqwest::Client::builder().timeout(Duration::from_secs(1)).build()?;
let stock = reqwest::Client::builder().timeout(Duration::from_secs(1)).build()?;
let mail = reqwest::Client::builder().timeout(Duration::from_secs(1)).build()?;
```

Extract the value into a variable, and then promote it to a constant. `Duration::from_secs` is a
`const fn`, so it can be evaluated at compile time:

```rust
const API_TIMEOUT: Duration = Duration::from_secs(1);
```

```rust
let orders = reqwest::Client::builder().timeout(API_TIMEOUT).build()?;
let stock = reqwest::Client::builder().timeout(API_TIMEOUT).build()?;
let mail = reqwest::Client::builder().timeout(API_TIMEOUT).build()?;
```

The magic number has a name now. But something else happened too: the three clients are now
*coupled*. Before, each had its own timeout that just happened to be the same. Now they share one,
and the day the mail server needs five seconds, changing `API_TIMEOUT` would change all three. That
may be exactly what you want, or not. Extracting a shared value is a claim that these things belong
together, so make it on purpose. If it turns out to be wrong, inline the value again and give each
client its own.

Switching back and forth between inlining and extracting is a good way to decide which version reads
better. With editor support, each direction is a single keystroke.

### Keep public functions easy to read

Here is the example for the rest of the chapter, a client for a widget API:

```rust
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;

/// Talks to the widget API at a base URL such as `http://localhost:8080`.
pub struct WidgetService {
    base_url: String,
    client: reqwest::Client,
}

impl WidgetService {
    pub fn new(base_url: &str) -> Result<WidgetService, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(WidgetService {
            base_url: base_url.to_string(),
            client,
        })
    }

    /// Asks the API to create a widget called `name`.
    pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/widgets", self.base_url);
        let payload = format!(r#"{{"name": "{name}"}}"#);
        self.client
            .post(url)
            .header(CONTENT_TYPE, "application/json")
            .body(payload)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
```

`r#"…"#` is a *raw string*, in which `"` needs no escaping, and `{{` and `}}` are how `format!`
writes literal braces. `error_for_status` turns an HTTP error status, like a 404, into an `Err`.

Its test lives in `tests/widget_service.rs`. It starts a small axum server that plays the widget
API and records every JSON body it receives:

```rust
#[tokio::test]
async fn creates_a_widget_with_the_given_name() {
    // given
    let received = Received::default();
    let app = Router::new()
        .route("/widgets", post(record_widget))
        .with_state(received.clone());
    let service = WidgetService::new(&start_widget_api(app).await).unwrap();

    // when
    service.create_widget("sprocket").await.unwrap();

    // then
    assert_eq!(*received.lock().unwrap(), vec![json!({"name": "sprocket"})]);
}
```

A second test checks that a 404 comes back as an error. Notice that the test compares parsed JSON
values, not strings, so it doesn't care about spaces or key order. A test that pins down the exact
bytes would break under refactorings that change nothing anyone cares about. (The crate is called
`refactoring_checklist_v1` because of how this book's code is laid out. In a real project it would
be something like `widgets`.)

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/refactoring-checklist/v1).

`create_widget` is short, but a reader has to work through the URL building and the hand-made JSON
before reaching the part that matters: *post a widget and check the answer*. Public functions should
say **what** they do and leave **how** to helpers.

First, inline `payload` into the call that uses it:

```rust
let url = format!("{}/widgets", self.base_url);
self.client
    .post(url)
    .header(CONTENT_TYPE, "application/json")
    .body(format!(r#"{{"name": "{name}"}}"#))
    .send()
    .await?
    .error_for_status()?;
```

Then select the `format!(…)` expression and use *Extract into function*. rust-analyzer works out the
parameter and return types and gives the new function the placeholder name `fun_name`. Type a real
name over it:

```rust
fn create_widget_payload(name: &str) -> String {
    format!(r#"{{"name": "{name}"}}"#)
}
```

and the call becomes `.body(create_widget_payload(name))`. Run the tests: green.

With the details tucked away, other questions get easier to ask. Should this type know about JSON at
all? Does creating a widget belong next to listing and deleting them? You'll spot such questions in
small, clear functions long before you'd see them in long ones.

The new function also makes a bug easier to see: a name containing a `"` produces broken JSON.
Fixing that, with `serde_json::json!` for example, *changes behaviour*, so it's not part of this
refactoring. It starts with a new failing test.

#### "Now I have to jump around to see how it works"

A common complaint about lots of small functions is that you can no longer read the whole story in
one place. But most readers of `create_widget` don't want the whole story. They want to know what it
does, and how the JSON string gets built is noise to them. The one reader in twenty who does care
can jump to the definition (`F12` in VS Code, or Ctrl/Cmd-click) and back again with the editor's
"go back" command. Learning to move around a codebase with your editor is part of the job, just like
learning to refactor with it.

### Build values once, in the constructor

`create_widget` still builds the URL every time it's called, from a value that never changes after
the service is made. If a value doesn't depend on a method's arguments, compute it once in the
constructor and keep it in a field:

```rust
pub struct WidgetService {
    client: reqwest::Client,
    create_widget_url: String,
}

impl WidgetService {
    pub fn new(base_url: &str) -> Result<WidgetService, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(WidgetService {
            client,
            create_widget_url: format!("{base_url}/widgets"),
        })
    }

    /// Asks the API to create a widget called `name`.
    pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
        self.client
            .post(&self.create_widget_url)
            .header(CONTENT_TYPE, "application/json")
            .body(create_widget_payload(name))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
```

Fields are private by default in Rust, so swapping `base_url` for `create_widget_url` is invisible
from outside, and the tests can't tell.

#### Before and after

We started with:

```rust
pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
    let url = format!("{}/widgets", self.base_url);
    let payload = format!(r#"{{"name": "{name}"}}"#);
    self.client
        .post(url)
        .header(CONTENT_TYPE, "application/json")
        .body(payload)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
```

and ended with:

```rust
pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
    self.client
        .post(&self.create_widget_url)
        .header(CONTENT_TYPE, "application/json")
        .body(create_widget_payload(name))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
```

It's a small win, but the function now reads as one sentence. With practice, changes like these take
a minute, mostly spent pressing keys in your editor, and the tests tell you that nothing broke. Here
is everything that changed in the test file between the two versions:

```text
9c9
< use refactoring_checklist_v1::WidgetService;
---
> use refactoring_checklist_v2::WidgetService;
```

Only the crate name, which is down to how this book's code is laid out.

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/refactoring-checklist/v2).

### Replace comments with names

When you feel the urge to put a comment above a block of code to say what it does, try extracting
the block into a function whose name says it instead. A comment like `// build the JSON body` above
three lines is a function called `create_widget_payload` waiting to happen. Names get checked by the
compiler and updated by rename. Comments go stale quietly.

This is about comments that explain *what* a block does. Comments that explain *why*, such as a
workaround for a bug in a dependency or a business rule that looks odd, are worth keeping. So are doc
comments (`///`) on public items: they're documentation, and `cargo doc` turns them into web pages.

## When changing tests is still refactoring

There's one exception to "the tests don't change". Renaming a public function, type or method with
your editor's rename changes every use, the tests included. It's still refactoring, because the
change is automatic and safe: the tool finds every use, and the compiler checks every use. You can't
end up in the half-broken state that hand-edited design changes so often leave behind.

The same goes for any other change your tools make for you across the codebase. If the editor or
`cargo clippy --fix` does it mechanically, and the tests still pass afterwards, call it refactoring.

## Let your tools do the work

- **Run the tests after every small change.** We put effort into making our code testable so that
  this loop is fast, so use it. Rather than typing `cargo test` over and over, let a watcher do it.
  [bacon](https://dystroy.org/bacon/) reruns a job every time you save: `bacon test` for the tests,
  `bacon clippy` for lints. The older `cargo watch -x test` does the same job. Your editor's
  rust-analyzer diagnostics are faster still for anything the compiler can catch, and in Rust that's
  a lot of refactoring mistakes.
- **Let clippy suggest refactorings.** Many of its lints are refactorings with an explanation
  attached: `let_and_return` above, `needless_return`, `needless_range_loop` for an index loop that
  could be an iterator, and many more. `cargo clippy --fix` applies the suggestions that are safe to
  apply mechanically. Commit first, because it edits your files: cargo refuses to run it on a working
  tree with uncommitted changes unless you pass `--allow-dirty`. Run `cargo fmt` afterwards, because
  the fixes can leave odd blank lines behind.
- **Never format by hand.** `cargo fmt` owns the layout, so your diffs only show changes that mean
  something.
- **Lean on git.** Commit every time the tests are green. When an idea doesn't work out,
  `git restore .` takes you back to the last good state in a second. When undoing costs nothing,
  you'll try more ideas, and trying ideas is how your design skills grow.
- **Learn your editor's refactoring keys.** Typing speed isn't what limits you as a programmer, but
  friction is. If extracting a function takes thirty seconds of careful cutting and pasting, you'll
  do it less often than if it takes one keystroke.

## Refactor without asking

Refactoring isn't a project that needs a ticket, an estimate or someone's approval. It's part of
writing code, the third step of every cycle, and done in small pieces it takes minutes. Teams that
"don't have time to refactor" usually don't have time *because* they skipped it: every change they
make now has to fight the mess left by the last hundred.

Code that is tidied a little at every step stays easy to change. Code that is never tidied gets
slower to work on every week, and the slower it gets, the less time there seems to be for cleaning
it up.

## Wrapping up

This list is a starting point, not the whole craft. If you want to go further, read Martin Fowler's
*Refactoring* (second edition). Its catalogue of refactorings is the standard reference, and most of
the ideas in this chapter come from it.

What to take away:

- **Refactoring changes structure, not behaviour, so the tests don't change.** If you're editing
  tests, you're designing. That's fine, but drive it with tests and small steps.
- **In Rust, change signatures in parallel.** Add the new method, deprecate the old one, and let
  the compiler's warnings lead you to every caller.
- **Run the checklist every cycle:** inline and extract variables, DRY up ideas (not just similar
  lines), name magic values and watch for coupling, keep public functions short by extracting
  helpers, compute values once in constructors, and replace "what" comments with names.
- **Use your tools:** rust-analyzer's assists for the edits, clippy for suggestions, `cargo fmt` for
  layout, bacon to rerun the tests and git to undo.

Refactoring done often is quick and safe, and it makes the next change easier.
