# Learn Rust with Tests

<p align="center">
  <img src="images/ferris.svg" alt="Ferris the crab, the unofficial mascot of Rust" width="300">
</p>

Learn Rust by writing tests first.

This book teaches you Rust one small test at a time. Each chapter introduces a language feature or a
library *because a test needs it*, then uses the red/green/refactor loop to build something real with
it. You'll leave with a working knowledge of Rust and a habit of test-driven development (TDD).

## About the author

I'm [Raphael](https://www.raphaelbauer.com), and I work as an interim and fractional CTO. I also run
technical due diligence and advise private equity firms and other investors. AI is changing how teams
and tech departments work, and at the same time Rust keeps gaining momentum. Even when an AI writes
much of the code, someone still has to guide the technology and architecture decisions, and that takes
a solid grasp of the basics. That's why I think learning Rust makes sense today, and why I made this
book: to learn those basics the way [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests)
teaches Go, one test at a time.

## Who this is for

- People who are curious about Rust
- People who know some Rust but want to understand testing and TDD better
- Go programmers who want to see how the same ideas look in Rust (watch for the **Coming from Go**
  notes)

You should know how to use a terminal and have written *some* code before. No Rust experience needed.

## How to use this book

Each chapter has its code in the `code/` folder of the repository, one Cargo
crate per step (`code/hello-world/v1`, `v2`, …). Those crates hold the *passing* state at the end of
each step and are tested in CI, so you can always compare your work against something that compiles.

The best way to learn is to type the code yourself, run the tests, see them fail and make them pass.
Don't copy and paste. The compiler errors you hit along the way are part of the lesson.

Start with [Install Rust](install-rust.md).

## Feedback and bugs

Found a bug, a typo or a step that didn't work for you? Do you have an idea or any other feedback?
Please let me know: write to [r@raphaelbauer.com](mailto:r@raphaelbauer.com) or open an
[issue on GitHub](https://github.com/raphaelbauer/learn-rust-with-tests/issues).

If you'd like to fix something yourself, use the *Edit this page on GitHub* link at the bottom of
every page (or the pencil icon at the top right). It opens the page's source on GitHub, where you can
propose your change as a pull request.

## Where this book comes from

This is a port of the curriculum of [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests)
by Chris James and contributors. Chris wrote something rare: a programming book where every single
step starts with a test, built around small programs that grow into a real application, and he gives
it away for free. It has helped a great many people learn a new language and TDD at the same time.
The order of its topics is so well thought out that there was no reason to invent a new one. So this
book follows the same chapters, the same example programs and the same rhythm, rewritten for Rust.
The credit for that design belongs to Chris; any mistakes in the Rust version are mine.

> **Thank Chris with a coffee.** If this book helps you, please consider
> [buying Chris a coffee](https://www.buymeacoffee.com/quii). The start page of
> [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests) has a *Support me* section with
> that link and other ways to support his work. And if you're curious about Go, read the original.

It differs where Rust needs something different:

| Go book | This book | Why |
|---|---|---|
| Pointers & errors | Ownership, borrowing & errors | Rust manages memory through ownership, not a garbage collector |
| Interfaces | Traits | Rust's way of describing shared behaviour |
| Goroutines, channels, `select` | Threads, channels, then `async`/`tokio::select!` | Async Rust needs a runtime, so we use tokio |
| `net/http` | axum + tokio | Rust's standard library has no HTTP server or client |
| `encoding/json` | serde + serde_json | No JSON in the standard library |
| `testing/quick` | proptest | Property-based testing lives in crates |
| Reflection | Traits + macros | Rust has no runtime reflection, so the problem is solved at compile time |
| `testing/synctest` | tokio's paused clock | The same idea: virtual time in tests |
| *(not in the Go book)* | PostgreSQL with sqlx | An extra chapter at the end of the poker app: the league moves into a real database |

## Image credits

The crab at the top of this page and in your browser tab is Ferris, the unofficial mascot of Rust.
Ferris was created by Karen Rustad Tölva and dedicated to the public domain
([rustacean.net](https://rustacean.net/)). The image files come from the
[rust-community/resources](https://github.com/rust-community/resources) repository, which is MIT
licensed. The details and the license text are in
[images/LICENSE-ferris.txt](images/LICENSE-ferris.txt).
