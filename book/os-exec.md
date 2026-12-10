# OS Exec

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/os-exec)**

This chapter answers a question someone [asked on Reddit](https://www.reddit.com/r/golang/comments/aaz8ji/testdata_and_function_setup_help/)
about Go. The problem has nothing to do with Go, so here it is in Rust terms.

The person had a function that runs an external program. The program prints XML, and the function
reads that XML and pulls a value out of it. They already had some sample XML saved for testing, but
every time the test called the function, the real program ran. Their idea was to give the function
a "mode" argument, so that in tests it would read the sample file instead of running the command.

Please don't do that. A flag like that means your production code contains a code path that only
tests use, and the path your users take is the one you *don't* test. When code is awkward to test,
it's usually because it does two jobs at once. Split the jobs, pass the data in from the outside
(the [Dependency Injection](dependency-injection.md) chapter showed how) and the test mode isn't
needed any more.

## The code in question

We don't have the original code, so we'll write something like it. The command is `cat msg.xml`,
which prints a small XML file:

```xml
<payload>
    <message>Happy New Year!</message>
</payload>
```

The function runs the command, reads the `<message>` from its output and returns it in capitals.
That last step stands in for whatever business logic the real program had.

```rust
use std::error::Error;
use std::io::BufReader;
use std::process::{Command, Stdio};

use serde::Deserialize;

#[derive(Deserialize)]
struct Payload {
    message: String,
}

/// Runs `cat msg.xml` and returns the message inside it, in capitals.
pub fn get_data() -> Result<String, Box<dyn Error>> {
    let mut child = Command::new("cat")
        .arg("msg.xml")
        .stdout(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().ok_or("stdout was not captured")?;
    let payload: Payload = quick_xml::de::from_reader(BufReader::new(stdout))?;
    child.wait()?;

    Ok(payload.message.to_uppercase())
}
```

There's a fair bit going on here:

- [`std::process::Command`](https://doc.rust-lang.org/std/process/struct.Command.html) is a builder
  for running another program. You give it the program name, add arguments with `.arg`, and say what
  should happen to its input and output.
- `.stdout(Stdio::piped())` asks for a pipe, so we can read what the program prints instead of
  letting it go to the terminal.
- `.spawn()` starts the program and gives back a `Child` straight away, without waiting for it to
  finish.
- `child.stdout` is an `Option<ChildStdout>`. It's `Some` only because we asked for a pipe. `take()`
  moves the value out and leaves `None` behind, and `ok_or` turns a `None` into an error.
- `ChildStdout` implements [`Read`](https://doc.rust-lang.org/std/io/trait.Read.html), Rust's trait
  for "something you can pull bytes from". We wrap it in a `BufReader` and hand it to quick-xml,
  which deserializes the XML into our `Payload` with serde, the same way serde_json turned JSON into
  structs in earlier chapters. The name of the root element doesn't matter; quick-xml matches the
  `<message>` child to the `message` field.
- `child.wait()` waits for the program to exit, so we don't leave a finished process hanging around.
- `Box<dyn Error>` means "any kind of error". Spawning can fail with an I/O error, parsing can fail
  with a quick-xml error, and `?` converts either one into the box. Even the plain `&str` from
  `ok_or` can be turned into one. The [Error types](error-types.md) chapter looks at this type more
  closely.

The test calls the function and checks the result:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts_the_message_from_the_command() {
        let got = get_data().unwrap();

        assert_eq!(got, "HAPPY NEW YEAR!");
    }
}
```

```text
running 1 test
test tests::shouts_the_message_from_the_command ... ok
```

`cargo test` runs a crate's unit tests with the crate's folder as the working directory, so `cat`
finds the `msg.xml` that sits next to `Cargo.toml`. (This needs a system that has `cat`, such as
Linux or macOS.)

The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/os-exec/v1).

## Two jobs in one function

The test passes, but think about what else you could test with it. Every call runs the same command
on the same file. To check a different message, or XML without a `<message>`, you'd have to edit
`msg.xml` or change the command. That's exactly the corner the Reddit poster was stuck in.

Read `get_data` again and you'll find two jobs:

1. **Getting the XML.** Start a process, pipe its output, wait for it to end. This is plumbing.
2. **Making sense of the XML.** Parse it and turn the message into capitals. This is the logic we
   actually care about.

The point where one job hands over to the other is easy to spot: it's the `ChildStdout`. From that
line on, the code only needs *some* source of bytes. It has no reason to know those bytes came from
a child process. So the seam is already there, and it has a name: `Read`.

> **Coming from Go:** `std::io::Read` plays the role of `io.Reader`, and `BufRead` is roughly a
> reader with a `bufio` buffer built in. Lots of types implement them: files, sockets, child
> process pipes, and in-memory data.

## Write the test first

Let's write the test we wish we had: give `get_data` some XML straight from the test and check the
answer, with no process involved.

```rust
#[test]
fn shouts_the_message_from_any_xml() {
    let input = "
<payload>
    <message>Cats are the best animal</message>
</payload>";

    let got = get_data(input.as_bytes()).unwrap();

    assert_eq!(got, "CATS ARE THE BEST ANIMAL");
}
```

`as_bytes()` gives us the string's bytes as a `&[u8]`. A byte slice implements both `Read` and
`BufRead`: reading from it hands out its bytes and moves the start of the slice forward. It's the
simplest in-memory reader there is.

## Try to run the test

```text
error[E0061]: this function takes 0 arguments but 1 argument was supplied
  --> src/lib.rs:44:19
   |
44 |         let got = get_data(input.as_bytes()).unwrap();
   |                   ^^^^^^^^ ---------------- unexpected argument of type `&[u8]`
   |
note: function defined here
  --> src/lib.rs:13:8
   |
13 | pub fn get_data() -> Result<String, Box<dyn Error>> {
   |        ^^^^^^^^
```

## Make it compile, then watch it fail

Give `get_data` a parameter and, for now, ignore it:

```rust
pub fn get_data(_data: impl BufRead) -> Result<String, Box<dyn Error>> {
    // …same body as before…
}
```

`impl BufRead` in parameter position means "any type that implements `BufRead`". The caller picks
the concrete type: a byte slice in the test, something else elsewhere. The leading `_` in `_data`
tells the compiler we know the parameter is unused.

Why `BufRead` and not plain `Read`? Because quick-xml's
[`from_reader`](https://docs.rs/quick-xml/latest/quick_xml/de/fn.from_reader.html) asks for it. A
parser looks at the input in chunks while it searches for `<` and `>`, and `BufRead` provides that
internal buffer. A byte slice already is one. A raw reader such as `ChildStdout` or a `File` needs
wrapping in a `BufReader` first, as `get_data` already does.

The old test needs an argument now too. Pass it an empty slice to keep it compiling:

```rust
let got = get_data("".as_bytes()).unwrap();
```

```text
running 2 tests
test tests::shouts_the_message_from_the_command ... ok
test tests::shouts_the_message_from_any_xml ... FAILED

---- tests::shouts_the_message_from_any_xml stdout ----

thread 'tests::shouts_the_message_from_any_xml' (28133828) panicked at src/lib.rs:46:9:
assertion `left == right` failed
  left: "HAPPY NEW YEAR!"
 right: "CATS ARE THE BEST ANIMAL"
```

This failure is worth reading. We gave the function cats and it answered with New Year's wishes. The
function still ignores its input and runs `cat`. That's the coupling we talked about, written down
as a failing test.

## Write enough code to make it pass

Split the function along the seam. `get_data` parses whatever reader it gets, and a new function
does the process work:

```rust
use std::io::{self, BufRead};
use std::process::Command;

use serde::Deserialize;

#[derive(Deserialize)]
struct Payload {
    message: String,
}

/// Reads an XML payload from `data` and returns its message in capitals.
pub fn get_data(data: impl BufRead) -> Result<String, quick_xml::DeError> {
    let payload: Payload = quick_xml::de::from_reader(data)?;

    Ok(payload.message.to_uppercase())
}

/// Runs `cat msg.xml` and returns everything the command printed.
pub fn get_xml_from_command() -> io::Result<Vec<u8>> {
    let output = Command::new("cat").arg("msg.xml").output()?;

    Ok(output.stdout)
}
```

[`output()`](https://doc.rust-lang.org/std/process/struct.Command.html#method.output) is the short
way to run a command: it starts the process, waits for it to finish and collects everything it
printed into a `Vec<u8>`. No pipes to manage, no `Child` to wait for.

Both functions got more honest return types along the way. `get_data` can only fail to parse, so it
returns quick-xml's `DeError`. `get_xml_from_command` can only fail to run the process, so it
returns an `io::Result`. A reader of the signatures can see what might go wrong in each half.

The first test now has a job of its own. It's the only test that runs the real command, so it checks
that the two halves fit together. Feed it the command's output:

```rust
#[test]
fn shouts_the_message_from_the_command() {
    let xml = get_xml_from_command().unwrap();

    let got = get_data(xml.as_slice()).unwrap();

    assert_eq!(got, "HAPPY NEW YEAR!");
}
```

`xml.as_slice()` borrows the `Vec<u8>` as a `&[u8]`, which, as we saw, is a `BufRead`.

```text
running 2 tests
test tests::shouts_the_message_from_any_xml ... ok
test tests::shouts_the_message_from_the_command ... ok
```

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/os-exec/v2).

## Refactor

There isn't much left to tidy, but look at what we have now:

- `get_data` is plain logic that doesn't care where its XML comes from. You can test it with any XML
  you can type, including broken XML or a payload with no `<message>`, and every test runs in
  microseconds. That also answers the original question: to use sample data from a file, pass
  `BufReader::new(File::open("testdata/msg.xml").unwrap())` in the test. No mode flag needed.
- `get_xml_from_command` is a thin shell around `Command`. There's almost nothing in it to get
  wrong, and the one integration test covers it.

If the real command can fail, a sensible next step for `get_xml_from_command` would be to check
`output.status.success()` and report stderr. Without that check, a failing command shows up as a
confusing parse error about an unexpected end of file. That change, too, would stay inside the
thin shell and leave the logic alone.

## Wrapping up

### Rust

- `std::process::Command` runs other programs. Use `spawn` with `Stdio::piped()` when you want to
  stream the output, or `output()` when you just want all of it once the program exits.
- `Read` and `BufRead` are the standard traits for sources of bytes. Taking `impl BufRead` as a
  parameter lets a function work with files, pipes, sockets and plain byte slices alike.
- `&[u8]` (from `str::as_bytes` or `Vec::as_slice`) is a ready-made in-memory reader, which makes it
  the natural test input for anything that takes a reader.
- quick-xml plus serde turns XML into structs the same way serde_json does for JSON.

### TDD

- If code is hard to test, look for two concerns sharing one function before you reach for test
  flags or tricks.
- The failing test told us something real: the function ignored the input we handed it.
- Keep the part that talks to the outside world thin and cover it with a few integration tests. Put
  the logic behind a seam that already exists, such as `Read`, and test it as much as you like.
