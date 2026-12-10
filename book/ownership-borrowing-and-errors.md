# Ownership, borrowing & errors

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership)**

So far our structs were values we built once and then read. Real programs also keep **state that
changes**: a shopping basket fills up, a counter ticks, an account balance goes up and down. We want
that state behind methods, so the only way to change it is a way we designed.

Our example is a wallet for Bitcoin. You can put coins in, take coins out and ask how many are
left. A small domain, but it leads straight into the idea that makes Rust different from almost
every other language: **ownership**. Who owns a value? Who may look at it? Who may change it? The
compiler tracks all three, and this chapter is where the book explains how.

By the end of this chapter you will have seen:

- the three kinds of method receiver: `&self`, `&mut self` and `self`
- the ownership rules: moves, `Copy`, `Clone`, borrowing and `Drop`
- newtypes and the `Display` trait
- `Result`, your own error types, `Option` and the `?` operator

## Write the test first

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_adds_to_the_balance() {
        let wallet = Wallet::default();

        wallet.deposit(10);

        assert_eq!(wallet.balance(), 10);
    }
}
```

The test only talks to the wallet through methods. It never reads a `balance` field directly. A
wallet whose balance anyone can overwrite isn't much of a wallet, so we keep the data private and
expose behaviour instead.

## Try to run the test

```text
error[E0433]: cannot find type `Wallet` in this scope
 --> src/lib.rs:7:22
  |
7 |         let wallet = Wallet::default();
  |                      ^^^^^^ use of undeclared type `Wallet`
```

## Make it compile, then watch it fail

```rust
#[derive(Debug, Default)]
pub struct Wallet {}

impl Wallet {
    pub fn deposit(&self, amount: u64) {}

    pub fn balance(&self) -> u64 {
        0
    }
}
```

`#[derive(Default)]` asks the compiler to write a `Wallet::default()` function for us. It builds a
wallet with every field set to its default value: zero for numbers, an empty string for `String`,
and so on. `Debug` lets us print a wallet with `{:?}`, which is handy in test failures. Deriving it
on your own types is a good habit.

`u64` is an unsigned 64-bit integer. A balance can't be negative, so an unsigned type fits.

```text
thread 'tests::deposit_adds_to_the_balance' panicked at src/lib.rs:22:9:
assertion `left == right` failed
  left: 0
 right: 10
```

## Write enough code to make it pass

The wallet needs somewhere to keep its balance, and `deposit` has to add to it:

```rust
#[derive(Debug, Default)]
pub struct Wallet {
    balance: u64,
}

impl Wallet {
    pub fn deposit(&self, amount: u64) {
        self.balance += amount;
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }
}
```

The field has no `pub`, so code outside this module can't touch it. Only our methods can.

```text
error[E0594]: cannot assign to `self.balance`, which is behind a `&` reference
 --> src/lib.rs:8:9
  |
8 |         self.balance += amount;
  |         ^^^^^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be written to
  |
help: consider changing this to be a mutable reference
  |
7 |     pub fn deposit(&mut self, amount: u64) {
  |                     +++
```

The compiler won't build this. `&self` means "this method gets a **shared reference** to the
wallet": it may look at the wallet, but not change it. Adding to the balance is a change, so it's
refused.

This is worth pausing on. In many languages this code would compile, and depending on the language
it would either change the wallet or quietly change a throw-away copy of it. Go does the second
when a method has a value receiver, and the test then fails with a puzzling `0`. Rust settles the
question before the program ever runs: every method states up front what it intends to do with the
value it's called on.

### Three ways to receive `self`

A method's first parameter decides how it gets hold of the value it was called on:

| Receiver    | What the method gets                    | What the caller has afterwards  | Typical use                                  |
|-------------|-----------------------------------------|---------------------------------|----------------------------------------------|
| `&self`     | a shared reference: it can read         | the value, unchanged            | getters and questions: `balance()`, `len()`  |
| `&mut self` | an exclusive reference: it can change   | the value, possibly changed     | updates: `deposit()`, `push()`               |
| `self`      | the value itself: it now **owns** it    | nothing, the value has moved    | conversions and "finishing" calls: `into_bytes()` |

The compiler suggests `&mut self`. Before we take its advice, let's see what the third option
would do. Change `deposit` to take the wallet by value:

```rust
pub fn deposit(mut self, amount: u64) {
    self.balance += amount;
}
```

(`mut self` lets the method change the value it now owns, just as `let mut` does for a variable.)

```text
error[E0382]: borrow of moved value: `wallet`
  --> src/lib.rs:26:20
   |
22 |         let wallet = Wallet::default();
   |             ------ move occurs because `wallet` has type `Wallet`, which does not implement the `Copy` trait
23 |
24 |         wallet.deposit(10);
   |                ----------- `wallet` moved due to this method call
25 |
26 |         assert_eq!(wallet.balance(), 10);
   |                    ^^^^^^ value borrowed here after move
   |
note: `Wallet::deposit` takes ownership of the receiver `self`, which moves `wallet`
  --> src/lib.rs:7:24
   |
 7 |     pub fn deposit(mut self, amount: u64) {
   |                        ^^^^
```

The method itself compiles. The *test* is what breaks. Calling `deposit` handed the whole wallet
over to the method. The method added 10 to the balance, then reached its end, and the wallet was
thrown away with it. Back in the test, `wallet` no longer refers to anything, so Rust won't let us
ask it for a balance. We'll look at **moves** properly in a moment.

So `self` is wrong here, and `&self` is wrong too. Take the compiler's suggestion:

```rust
pub fn deposit(&mut self, amount: u64) {
    self.balance += amount;
}
```

```text
error[E0596]: cannot borrow `wallet` as mutable, as it is not declared as mutable
  --> src/lib.rs:24:9
   |
24 |         wallet.deposit(10);
   |         ^^^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
22 |         let mut wallet = Wallet::default();
   |             +++
```

One more step. Variables in Rust are immutable unless you say otherwise, and that includes letting
someone else change them through a reference. Both sides have to agree: the method declares that it
changes the wallet (`&mut self`), and the caller declares that this wallet may be changed
(`let mut`).

```rust
#[test]
fn deposit_adds_to_the_balance() {
    let mut wallet = Wallet::default();

    wallet.deposit(10);

    assert_eq!(wallet.balance(), 10);
}
```

```text
running 1 test
test tests::deposit_adds_to_the_balance ... ok
```

Two conveniences are hiding in this code:

- You write `wallet.deposit(10)`, not `Wallet::deposit(&mut wallet, 10)`. Method calls borrow the
  value for you, in whichever way the receiver asks for.
- Inside the method, `self` is a reference, yet you write `self.balance` rather than
  `(*self).balance`. Rust follows the reference to the field automatically.

> **Coming from Go:** `&mut self` plays the role of a pointer receiver (`func (w *Wallet)`), and
> `&self` is a pointer receiver that promises not to write. A value receiver in Go copies the
> struct. Rust's `self` *moves* it instead, so the caller can't keep using a stale copy by mistake.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership/v1).

## Ownership

The compiler just turned down three versions of our code, each for an ownership reason.
Before we go on with the wallet, let's look at the rules it's applying. There are only a few, and
everything else in this chapter follows from them.

1. Every value has exactly one **owner**: a variable, a field of a struct, a parameter of a
   function.
2. Ownership can be **moved** to a new owner. The old owner can't use the value any more.
3. When the owner goes out of scope, the value is **dropped**: its memory, and anything else it
   holds, is released.

On top of that you can **borrow** a value: get a reference to it without taking it away from its
owner.

### Stack and heap

To see why these rules exist, it helps to know where values live.

A `u64` is always 8 bytes. Our `Wallet` holds a single `u64`, so it's 8 bytes too. Values whose
size is known while compiling can sit directly on the **stack**, the scratch space of the function
that's running, and they disappear when the function returns.

A `String` is different: the text can grow while the program runs. So a `String` is a small,
fixed-size header (a pointer, a length and a capacity) that lives where the variable is, plus a
buffer on the **heap** that holds the actual characters:

```text
  name: String                     heap
  +-------------+                  +---+---+---+---+---+
  | ptr     ----+----------------->| C | h | r | i | s |
  | len   = 5   |                  +---+---+---+---+---+
  | cap   = 5   |
  +-------------+
```

`Vec<T>` works the same way, and so does `Box<T>`, which puts a single value on the heap. Somebody
has to free that heap buffer when it's no longer needed, exactly once. Free it too early and some
code reads garbage. Free it twice and the program corrupts its own memory. Never free it and you
leak.

Most languages hand this job to a garbage collector that runs alongside your program. C makes it
your job. Rust gives the job to the **owner**, and the rules above make sure there's always exactly
one.

### Moves

Here's what happens when you assign a `String` to another variable:

```rust
fn main() {
    let name = String::from("Chris");
    let other = name;

    println!("{name} and {other}");
}
```

```text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:5:16
  |
2 |     let name = String::from("Chris");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
3 |     let other = name;
  |                 ---- value moved here
4 |
5 |     println!("{name} and {other}");
  |                ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let other = name.clone();
  |                     ++++++++
```

`let other = name;` copies the small header, so now two headers point at the same heap buffer. If
both stayed usable, both would try to free that buffer when they go out of scope. Rust prevents this
by treating the assignment as a **move**: ownership passes to `other`, and `name` becomes unusable.
Nothing is freed twice, and nobody can read through a header that has been given away.

Passing a value to a function by value moves it in exactly the same way. That's what happened with
`deposit(mut self, …)`: the wallet moved into the method and was dropped at its end.

### `Copy` types

Integers behave differently:

```rust
fn main() {
    let amount = 10;
    let other = amount;

    println!("{amount} and {other}");
}
```

```text
10 and 10
```

A number has nothing on the heap. Copying its bytes gives you a second, completely independent
number, and there's nothing to free twice. Types like this implement the **`Copy`** trait, and
assigning or passing them copies instead of moving. All the integer and floating-point types, `bool`
and `char` are `Copy`. So are shared references, and so are your own structs if every field is
`Copy` and you opt in, as we'll do shortly.

### `Clone`: the explicit copy

When you really do want a second, independent `String`, ask for one:

```rust
fn main() {
    let name = String::from("Chris");
    let other = name.clone();

    println!("{name} and {other}");
}
```

```text
Chris and Chris
```

`clone()` allocates a new heap buffer and copies the characters into it. That costs time and memory,
and that's why Rust never does it behind your back. When you see `.clone()` in Rust code, you know
a copy is being made. When you don't, you know there isn't one.

> **Coming from Go:** assigning a Go struct copies it, but any slices, maps or pointers inside it are
> still shared with the original. In Rust, a move never duplicates heap data, `Copy` exists only for
> types where copying the bytes is the whole story, and a deep copy is always a visible `.clone()`.

### Borrowing

Most of the time you don't want to give a value away. You want to lend it to some code for a while
and get it back. That's what references are for:

- `&T` is a **shared** borrow. You can read through it. Any number of them can exist at once.
- `&mut T` is an **exclusive** borrow. You can change the value through it, and while it exists
  no other reference to that value may be used.

So at any moment you can have **either many readers or one writer**. Here's that rule catching a
real bug:

```rust
fn main() {
    let mut names = vec![String::from("Chris")];
    let first = &names[0];

    names.push(String::from("Elodie"));

    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `names` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:5
  |
3 |     let first = &names[0];
  |                  ----- immutable borrow occurs here
4 |
5 |     names.push(String::from("Elodie"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
6 |
7 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Why does this matter? A `Vec` keeps its items in one heap buffer. When the buffer is full, `push`
allocates a bigger one, moves the items over and frees the old one. `first` would then point into
freed memory. In C++ this is a classic crash. In garbage-collected languages it shows up as
"concurrent modification" errors at runtime. Rust refuses to compile it.

A borrow lasts until its **last use**, not until the end of the block. Move the `println!` above
the `push` and the program compiles, because by the time `push` needs exclusive access, nobody is
reading through `first` any more.

### No dangling references

A reference must never outlive the value it points to:

```rust
fn main() {
    let first_name;
    {
        let name = String::from("Chris");
        first_name = &name;
    }

    println!("{first_name}");
}
```

```text
error[E0597]: `name` does not live long enough
 --> src/main.rs:5:22
  |
4 |         let name = String::from("Chris");
  |             ---- binding `name` declared here
5 |         first_name = &name;
  |                      ^^^^^ borrowed value does not live long enough
6 |     }
  |     - `name` dropped here while still borrowed
7 |
8 |     println!("{first_name}");
  |                ---------- borrow later used here
```

`name` is dropped at the closing brace of the inner block, but `first_name` would still point at
it afterwards. The part of the compiler that checks this is called the **borrow checker**. The same
check stops a function from returning a reference to one of its own local variables. If you try,
the compiler tells you that "you are more likely to want to return an owned value". That's exactly
what `hello` did in the first chapter when it returned a `String` instead of a `&str`.

### Drop instead of a garbage collector

When an owner goes out of scope, Rust calls the value's **drop** code, at a point you can see in
the source. You can hook into it by implementing the `Drop` trait:

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let _outer = Noisy("outer");
    {
        let _inner = Noisy("inner");
        println!("end of the inner block");
    }
    println!("end of main");
}
```

```text
end of the inner block
dropping inner
end of main
dropping outer
```

This pattern has a clumsy name, RAII ("resource acquisition is initialisation"), and a simple
meaning: a value cleans up after itself when its owner is done with it. `String`, `Vec` and `Box`
free their heap memory this way. A `File` closes itself. A mutex guard unlocks. You'll rarely write
`Drop` yourself, but you rely on it in every program.

No garbage collector runs in the background, and you never call `free`. The compiler knows from the
ownership rules where every value's life ends, so it puts the cleanup there.

> **Coming from Go:** Go's garbage collector finds unreachable memory while the program runs, and
> you use `defer f.Close()` for other resources. In Rust both are handled by ownership: memory and
> files alike are released when their owner goes away, at a point fixed while compiling.

That's the theory. Back to the wallet, where these rules will keep turning up.

## Refactor

We called this a Bitcoin wallet, but the code only talks about `u64`. A `u64` could be a count of
anything: users, bytes, seconds. Let's give the amount its own type:

```rust
pub struct Bitcoin(u64);
```

This is a **tuple struct** with a single unnamed field. Wrapping an existing type like this is
called the **newtype** pattern. It costs nothing at runtime, because a `Bitcoin` takes up exactly as
much memory as a `u64`, but now the compiler can tell Bitcoin apart from any other number.

Use it in the wallet and in the test:

```rust
#[derive(Debug, Default)]
pub struct Wallet {
    balance: Bitcoin,
}

impl Wallet {
    pub fn deposit(&mut self, amount: Bitcoin) {
        self.balance += amount;
    }

    pub fn balance(&self) -> Bitcoin {
        self.balance
    }
}
```

```rust
#[test]
fn deposit_adds_to_the_balance() {
    let mut wallet = Wallet::default();

    wallet.deposit(Bitcoin(10));

    assert_eq!(wallet.balance(), Bitcoin(10));
}
```

You create a value with `Bitcoin(10)` and reach the number inside with `.0`.

The compiler has plenty to say about this:

```text
error[E0277]: `Bitcoin` doesn't implement `Debug`
error[E0277]: the trait bound `Bitcoin: Default` is not satisfied
error[E0368]: binary assignment operation `+=` cannot be applied to type `Bitcoin`
error[E0507]: cannot move out of `self.balance` which is behind a shared reference
error[E0369]: binary operation `==` cannot be applied to type `Bitcoin`
error[E0277]: `Bitcoin` doesn't implement `Debug`
```

A new type starts out with no abilities at all. It can't be printed, compared, copied or added up
until we say so. Let's go through the list.

- **`Debug` and `Default`**: `Wallet` derives both, and a derived implementation needs every field
  to support the same trait. `assert_eq!` also prints both sides with `Debug` when it fails.
- **`==`**: `assert_eq!` compares with `==`, which comes from the `PartialEq` trait.
- **Moving out of `self.balance`** is the most interesting one:

  ```text
  error[E0507]: cannot move out of `self.balance` which is behind a shared reference
    --> src/lib.rs:14:9
     |
  14 |         self.balance
     |         ^^^^^^^^^^^^ move occurs because `self.balance` has type `Bitcoin`, which does not implement the `Copy` trait
  ```

  With `u64`, returning `self.balance` copied the number. `Bitcoin` isn't `Copy`, so returning it
  would *move* the balance out of the wallet, through a reference that only allows reading. That's
  the ownership rules from the last section, now applied to our own type. But a `Bitcoin` is just
  a number, with nothing on the heap, so it's safe to let it be copied. Deriving `Copy` (which
  requires `Clone` as well) says exactly that.
- **`+=`**: a newtype doesn't inherit the arithmetic of the type it wraps.

  ```text
  error[E0368]: binary assignment operation `+=` cannot be applied to type `Bitcoin`
    --> src/lib.rs:10:9
     |
  10 |         self.balance += amount;
     |         ------------^^^^^^^^^^
     |         |
     |         cannot use `+=` on type `Bitcoin`
     |
  note: an implementation of `AddAssign` might be missing for `Bitcoin`
  ```

  We could implement the `AddAssign` trait to teach `Bitcoin` about `+=`. That's a nice feature of
  newtypes: you choose which operations make sense. Adding two amounts does, multiplying two amounts
  doesn't. For now the simplest fix is to add the numbers inside: `self.balance.0 += amount.0`.

Here's the result:

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bitcoin(pub u64);

#[derive(Debug, Default)]
pub struct Wallet {
    balance: Bitcoin,
}

impl Wallet {
    pub fn deposit(&mut self, amount: Bitcoin) {
        self.balance.0 += amount.0;
    }

    pub fn balance(&self) -> Bitcoin {
        self.balance
    }
}
```

- The field is now `pub u64`, so code outside the module can write `Bitcoin(10)` too.
- `Eq` is a promise on top of `PartialEq`: every value is equal to itself. That's true for integers
  but not for floats, where `NaN != NaN`. It costs nothing, so derive it whenever it holds.

The test passes again.

### Printing Bitcoin

A failing test would currently print `Bitcoin(10)`, the `Debug` output. That's readable enough for
us, but users of a wallet would expect to see something like `10 BTC`. In Rust, the user-facing
text of a type comes from the [`Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html)
trait. Let's write a test for it first.

```rust
#[test]
fn bitcoin_displays_with_its_unit() {
    let got = Bitcoin(10).to_string();

    assert_eq!(got, "10 BTC");
}
```

```text
error[E0599]: `Bitcoin` doesn't implement `std::fmt::Display`
  --> src/lib.rs:34:31
   |
 2 | pub struct Bitcoin(pub u64);
   | ------------------ method `to_string` not found for this struct because it doesn't satisfy `Bitcoin: ToString` or `Bitcoin: std::fmt::Display`
...
34 |         let got = Bitcoin(10).to_string();
   |                               ^^^^^^^^^ method cannot be called on `Bitcoin` due to unsatisfied trait bounds
```

`to_string()` exists for every type that implements `Display`. Unlike `Debug`, `Display` can't be
derived: only you know how your type should look to a human. So we implement it by hand, starting
with an implementation that writes nothing:

```rust
use std::fmt;

impl fmt::Display for Bitcoin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Ok(())
    }
}
```

```text
thread 'tests::bitcoin_displays_with_its_unit' panicked at src/lib.rs:44:9:
assertion `left == right` failed
  left: ""
 right: "10 BTC"
```

The formatter `f` is where the text goes. `write!` works like `format!`, but it writes into a
target you give it instead of building a new `String`:

```rust
impl fmt::Display for Bitcoin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} BTC", self.0)
    }
}
```

The test passes. Now `{}` placeholders print Bitcoin the way people expect, so we can use them in
the deposit test's failure message. `assert_eq!` takes an optional message after the two values,
written like a `format!` string:

```rust
#[test]
fn deposit_adds_to_the_balance() {
    let mut wallet = Wallet::default();

    wallet.deposit(Bitcoin(10));

    let got = wallet.balance();
    let want = Bitcoin(10);
    assert_eq!(got, want, "got {got}, want {want}");
}
```

Break the test on purpose by changing `want` to `Bitcoin(20)` to see the message:

```text
thread 'tests::deposit_adds_to_the_balance' panicked at src/lib.rs:39:9:
assertion `left == right` failed: got 10 BTC, want 20 BTC
  left: Bitcoin(10)
 right: Bitcoin(20)
```

Then change it back.

> **Coming from Go:** `Display` is Rust's `Stringer`. `Debug` is roughly what `%+v` gives you, except
> that a type has to derive it first.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership/v2).

## Withdrawing

A wallet that only fills up isn't very useful. Next we need `withdraw`.

### Write the test first

```rust
#[test]
fn withdraw_takes_from_the_balance() {
    let mut wallet = Wallet {
        balance: Bitcoin(20),
    };

    wallet.withdraw(Bitcoin(10));

    let got = wallet.balance();
    let want = Bitcoin(10);
    assert_eq!(got, want, "got {got}, want {want}");
}
```

The test builds a wallet with a starting balance by filling in the private field directly. That's
allowed because privacy in Rust is per **module**, and the `tests` module sits inside the module
that defines `Wallet`.

### Try to run the test

```text
error[E0599]: no method named `withdraw` found for struct `Wallet` in the current scope
  --> src/lib.rs:48:16
   |
13 | pub struct Wallet {
   | ----------------- method `withdraw` not found for this struct
...
48 |         wallet.withdraw(Bitcoin(10));
   |                ^^^^^^^^ method not found in `Wallet`
```

### Make it compile, then watch it fail

```rust
pub fn withdraw(&mut self, amount: Bitcoin) {}
```

```text
thread 'tests::withdraw_takes_from_the_balance' panicked at src/lib.rs:54:9:
assertion `left == right` failed: got 20 BTC, want 10 BTC
  left: Bitcoin(20)
 right: Bitcoin(10)
```

### Write enough code to make it pass

```rust
pub fn withdraw(&mut self, amount: Bitcoin) {
    self.balance.0 -= amount.0;
}
```

### Refactor

Both tests end the same way, so pull the check into a helper. It only needs to read the wallet, so
it borrows it with `&Wallet`:

```rust
#[test]
fn deposit_adds_to_the_balance() {
    // given
    let mut wallet = Wallet::default();

    // when
    wallet.deposit(Bitcoin(10));

    // then
    assert_balance(&wallet, Bitcoin(10));
}

#[test]
fn withdraw_takes_from_the_balance() {
    // given
    let mut wallet = Wallet {
        balance: Bitcoin(20),
    };

    // when
    wallet.withdraw(Bitcoin(10));

    // then
    assert_balance(&wallet, Bitcoin(10));
}

#[track_caller]
fn assert_balance(wallet: &Wallet, want: Bitcoin) {
    let got = wallet.balance();
    assert_eq!(got, want, "got {got}, want {want}");
}
```

The `// given`, `// when`, `// then` comments split each test into its setup, the action under test
and the check. They make longer tests easier to scan.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership/v3).

## Withdrawing more than you have

What should happen when someone tries to take out more than the wallet holds? There's no overdraft
in our wallet, so the withdrawal has to fail, and the caller has to find out.

Rust has no exceptions. A function that can fail says so in its return type, using the
[`Result`](https://doc.rust-lang.org/std/result/) enum:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

An `enum` is a type whose value is exactly one of several **variants**. A `Result` is either
`Ok` with the value you asked for, or `Err` with a description of what went wrong. You can't get at
the value without dealing with the possibility of an error first.

### Write the test first

```rust
#[test]
fn withdraw_refuses_to_take_more_than_the_balance() {
    // given
    let mut wallet = Wallet {
        balance: Bitcoin(20),
    };

    // when
    let result = wallet.withdraw(Bitcoin(100));

    // then
    assert!(result.is_err(), "wanted an error but didn't get one");
    assert_balance(&wallet, Bitcoin(20));
}
```

`assert!` checks that a condition is `true`. We want an error, and we want the balance untouched.

### Try to run the test

```text
error[E0599]: no method named `is_err` found for unit type `()` in the current scope
  --> src/lib.rs:72:24
   |
72 |         assert!(result.is_err(), "wanted an error but didn't get one");
   |                        ^^^^^^ method not found in `()`
```

`withdraw` returns nothing yet. In Rust, "nothing" is a real type called the **unit type**, written
`()`, and it has no `is_err` method.

### Make it compile, then watch it fail

Give `withdraw` a `Result` return type. On success there's nothing to hand back, so the `Ok` side is
`()`. For the error, a `String` will do for now:

```rust
pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), String> {
    self.balance.0 -= amount.0;
    Ok(())
}
```

```text
warning: unused `Result` that must be used
  --> src/lib.rs:56:9
   |
56 |         wallet.withdraw(Bitcoin(10));
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
56 |         let _ = wallet.withdraw(Bitcoin(10));
   |         +++++++

running 4 tests
test tests::deposit_adds_to_the_balance ... ok
test tests::bitcoin_displays_with_its_unit ... ok
test tests::withdraw_takes_from_the_balance ... ok
test tests::withdraw_refuses_to_take_more_than_the_balance ... FAILED

---- tests::withdraw_refuses_to_take_more_than_the_balance stdout ----

thread 'tests::withdraw_refuses_to_take_more_than_the_balance' panicked at src/lib.rs:23:9:
attempt to subtract with overflow
```

Two things to look at. We'll come back to the warning in the refactor step.

The failure is not the assertion we wrote. The test crashed inside `withdraw`, on the subtraction.
A `u64` can't hold `20 - 100`, and in debug builds (which is what `cargo test` uses) Rust checks
integer arithmetic and panics on overflow. In a release build the check is off by default and the
number would silently wrap around to something close to 18 quintillion: a very generous bank. The
test caught it either way, and it's another reason to want a proper check.

### Write enough code to make it pass

```rust
pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), String> {
    if amount > self.balance {
        return Err(String::from("withdrawal failed"));
    }

    self.balance.0 -= amount.0;
    Ok(())
}
```

```text
error[E0369]: binary operation `>` cannot be applied to type `Bitcoin`
  --> src/lib.rs:23:19
   |
23 |         if amount > self.balance {
   |            ------ ^ ------------ Bitcoin
   |            |
   |            Bitcoin
   |
note: an implementation of `PartialOrd` might be missing for `Bitcoin`
```

Another ability our newtype doesn't have yet. Comparing with `<` and `>` comes from `PartialOrd`. A
derived `PartialOrd` compares the fields in order, and with a single `u64` inside that's what we
want:

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub struct Bitcoin(pub u64);
```

All four tests pass.

### Refactor

#### The compiler noticed an ignored error

Back to that warning. Our first `withdraw` test calls `wallet.withdraw(Bitcoin(10))` and throws the
`Result` away. If that withdrawal had failed, the test would never know.

`Result` is marked with the `#[must_use]` attribute, so the compiler warns whenever one is dropped
without being looked at. You don't need a separate tool to find ignored errors; every build points
them out. With `cargo clippy -- -D warnings` in your CI, the warning becomes an error and can't be
merged. If you ever do want to ignore a `Result`, you have to say so with `let _ = …`, which makes
the decision visible to the next reader.

> **Coming from Go:** the Go compiler is happy to let you drop an `error` return on the floor. You
> need a linter such as `errcheck` to catch it. In Rust, the check is built into the compiler.

So the successful withdrawal should check that there was no error. And while we're at it, the
"wanted an error" check deserves a helper too:

```rust
#[test]
fn withdraw_takes_from_the_balance() {
    // given
    let mut wallet = Wallet {
        balance: Bitcoin(20),
    };

    // when
    let result = wallet.withdraw(Bitcoin(10));

    // then
    assert_no_error(result);
    assert_balance(&wallet, Bitcoin(10));
}

#[track_caller]
fn assert_no_error(result: Result<(), String>) {
    if let Err(err) = result {
        panic!("got an error but didn't want one: {err}");
    }
}

#[track_caller]
fn assert_error(result: Result<(), String>) {
    assert!(result.is_err(), "wanted an error but didn't get one");
}
```

The overdraw test now ends with `assert_error(result);` followed by the balance check.

`if let Err(err) = result` is a short form of `match` for when only one pattern interests you: if
`result` is an `Err`, its contents are bound to `err` and the block runs. `panic!` fails the test
with a message, just as a failed assertion does.

## Better error messages

"withdrawal failed" doesn't tell anyone what went wrong or what to do about it. Suppose this error
ends up in front of a user. The test should pin down what it says.

### Write the test first

Let the helper take the message we expect:

```rust
#[track_caller]
fn assert_error(result: Result<(), String>, want: &str) {
    match result {
        Ok(()) => panic!("wanted an error but didn't get one"),
        Err(got) => assert_eq!(got, want),
    }
}
```

`match` makes us handle both variants of the `Result`. If we get `Ok`, there's no message to
compare, so we fail straight away. If we get `Err`, we compare its message.

```rust
// then
assert_error(result, "cannot withdraw more than the balance");
assert_balance(&wallet, Bitcoin(20));
```

### Try to run the test

```text
thread 'tests::withdraw_refuses_to_take_more_than_the_balance' panicked at src/lib.rs:78:9:
assertion `left == right` failed
  left: "withdrawal failed"
 right: "cannot withdraw more than the balance"
```

Thanks to `#[track_caller]`, line 78 is the `assert_error` call in the test, not the `assert_eq!`
inside the helper.

### Write enough code to make it pass

```rust
if amount > self.balance {
    return Err(String::from("cannot withdraw more than the balance"));
}
```

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership/v4).

### Refactor

The error message now lives in two places, the code and the test. If someone polishes the wording,
a test about *overdrawing* breaks for a reason that has nothing to do with overdrawing. And think of
the callers of `withdraw`: to tell "not enough money" apart from any other failure, they'd have to
compare strings too.

A message is for humans. Programs need something they can check reliably. In Rust, that's a type:

```rust
use std::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsufficientFundsError {
    pub requested: Bitcoin,
    pub available: Bitcoin,
}

impl fmt::Display for InsufficientFundsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "cannot withdraw {}, the balance is only {}",
            self.requested, self.available
        )
    }
}

impl Error for InsufficientFundsError {}
```

And `withdraw` returns it:

```rust
pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), InsufficientFundsError> {
    if amount > self.balance {
        return Err(InsufficientFundsError {
            requested: amount,
            available: self.balance,
        });
    }

    self.balance.0 -= amount.0;
    Ok(())
}
```

A few things are going on here:

- The error is a struct, so it can carry **data**. A caller can read `requested` and `available`
  instead of digging numbers out of a sentence.
- `Display` gives the human-readable message. It reuses `Bitcoin`'s `Display`, so it reads
  `cannot withdraw 100 BTC, the balance is only 20 BTC`.
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html) is the trait that all
  error types share. It needs `Debug` and `Display`, and all of its methods have default
  implementations, so the `impl` block can be empty. Implementing it lets our error work with the
  rest of the ecosystem, for example inside a `Box<dyn Error>` that can hold any kind of error.

The tests can now compare whole errors with `==`, because the error derives `PartialEq`. The wording
gets one test of its own, so it's pinned down in exactly one place:

```rust
#[test]
fn withdraw_refuses_to_take_more_than_the_balance() {
    // given
    let mut wallet = Wallet {
        balance: Bitcoin(20),
    };

    // when
    let result = wallet.withdraw(Bitcoin(100));

    // then
    let want = InsufficientFundsError {
        requested: Bitcoin(100),
        available: Bitcoin(20),
    };
    assert_error(result, want);
    assert_balance(&wallet, Bitcoin(20));
}

#[test]
fn insufficient_funds_error_explains_the_problem() {
    let err = InsufficientFundsError {
        requested: Bitcoin(100),
        available: Bitcoin(20),
    };

    assert_eq!(
        err.to_string(),
        "cannot withdraw 100 BTC, the balance is only 20 BTC"
    );
}

#[track_caller]
fn assert_no_error(result: Result<(), InsufficientFundsError>) {
    if let Err(err) = result {
        panic!("got an error but didn't want one: {err}");
    }
}

#[track_caller]
fn assert_error(result: Result<(), InsufficientFundsError>, want: InsufficientFundsError) {
    match result {
        Ok(()) => panic!("wanted an error but didn't get one"),
        Err(got) => assert_eq!(got, want),
    }
}
```

The tests also show how the API feels from the outside: a caller gets a typed error back and can
check it, match on it or print it.

> **Coming from Go:** a sentinel like `var ErrInsufficientFunds = errors.New(…)` is compared by
> identity. In Rust you compare error *values*, here with a derived `PartialEq`. When a function can
> fail in several different ways, the idiomatic tool is an `enum` with one variant per failure.
> You'll build one in the next chapter.

## What about nil?

You may have noticed that nothing in this chapter could be `null` or `nil`. Safe Rust doesn't have
a null value at all. A reference always points at a live value (that's what the borrow checker
guarantees), and a `Wallet` is always a wallet.

When a value might genuinely be missing, the type says so with
[`Option`](https://doc.rust-lang.org/std/option/), another enum from the standard library:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

As with `Result`, you can't use the value inside without first handling the `None` case. The
compiler won't let you forget. The standard library uses `Option` everywhere. For example,
`u64::checked_sub` returns `None` instead of overflowing, so `withdraw` could also be written like
this:

```rust
pub fn withdraw(&mut self, amount: Bitcoin) -> Result<(), InsufficientFundsError> {
    match self.balance.0.checked_sub(amount.0) {
        Some(remaining) => {
            self.balance = Bitcoin(remaining);
            Ok(())
        }
        None => Err(InsufficientFundsError {
            requested: amount,
            available: self.balance,
        }),
    }
}
```

Both versions pass the tests. We'll keep the `if`, because it reads closer to the rule it
implements. The rule of thumb: `Option` when "nothing" is a normal answer, `Result` when something
went wrong and the caller deserves to know what.

## Passing errors on with `?`

Real programs have layers. Something higher up calls `withdraw` and often can't do anything useful
about a failure except pass it on to *its* caller. Let's add a `transfer` function that moves
Bitcoin from one wallet to another, starting with its tests:

```rust
#[test]
fn transfer_moves_bitcoin_between_wallets() {
    // given
    let mut from = Wallet {
        balance: Bitcoin(20),
    };
    let mut to = Wallet::default();

    // when
    let result = transfer(&mut from, &mut to, Bitcoin(5));

    // then
    assert_no_error(result);
    assert_balance(&from, Bitcoin(15));
    assert_balance(&to, Bitcoin(5));
}

#[test]
fn failed_transfer_leaves_both_wallets_unchanged() {
    // given
    let mut from = Wallet {
        balance: Bitcoin(20),
    };
    let mut to = Wallet::default();

    // when
    let result = transfer(&mut from, &mut to, Bitcoin(100));

    // then
    let want = InsufficientFundsError {
        requested: Bitcoin(100),
        available: Bitcoin(20),
    };
    assert_error(result, want);
    assert_balance(&from, Bitcoin(20));
    assert_balance(&to, Bitcoin(0));
}
```

You know the drill by now: the compiler asks for a `transfer` function, and then the tests fail
until it does its job. Here's the implementation:

```rust
pub fn transfer(
    from: &mut Wallet,
    to: &mut Wallet,
    amount: Bitcoin,
) -> Result<(), InsufficientFundsError> {
    from.withdraw(amount)?;
    to.deposit(amount);
    Ok(())
}
```

The `?` after `from.withdraw(amount)` is the **question mark operator**. If the `Result` is an
`Err`, `?` returns that error from `transfer` immediately, so the deposit never happens. If it's
`Ok`, `?` hands over the value inside (here just `()`) and the function carries on. It's the
short, readable form of a `match` that returns early on errors. `?` can also convert the error
into the caller's error type along the way, which becomes useful once a function can fail for
several reasons.

The signature also shows borrowing at work in the domain. `transfer` takes two exclusive borrows,
and the rule of "one writer at a time" means they can never be the same wallet:

```rust
let result = transfer(&mut wallet, &mut wallet, Bitcoin(5));
```

```text
error[E0499]: cannot borrow `wallet` as mutable more than once at a time
   --> src/lib.rs:124:44
    |
124 |         let result = transfer(&mut wallet, &mut wallet, Bitcoin(5));
    |                      -------- -----------  ^^^^^^^^^^^ second mutable borrow occurs here
    |                      |        |
    |                      |        first mutable borrow occurs here
    |                      first borrow later used by call
```

In many languages, `transfer(a, a, …)` is a bug you have to remember to test for. Here, it can't
be written.

Sometimes an error needs more context as it travels up, such as which account was involved. You can
convert it with `map_err` or wrap it in a bigger error type. The [Error types](error-types.md)
chapter goes into that.

The final code is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/ownership/v5).

## Wrapping up

### Ownership

- Every value has one owner. Assigning or passing a value by value **moves** it, and the compiler
  won't let you use the old name afterwards.
- Types with nothing to clean up, like integers and our `Bitcoin`, can be `Copy`: they're copied
  instead of moved. A deep copy of anything else is an explicit `.clone()`.
- **Borrowing** lends a value without giving it away. You can have many `&` readers or a single
  `&mut` writer at a time, and no reference may outlive its value.
- When the owner goes out of scope, the value is **dropped**. Memory and other resources are
  released at a point the compiler works out for you, with no garbage collector.
- A method's receiver says what it does with the value: `&self` reads, `&mut self` changes, `self`
  consumes. The caller opts in to changes with `let mut`.

### Errors

- A function that can fail returns `Result<T, E>`. Failures are ordinary values, not exceptions.
- `Result` is `#[must_use]`, so the compiler warns about errors you ignore.
- Give errors their own types. Tests and callers compare them with `==` or `match`, and `Display`
  holds the message for humans. Implement `std::error::Error` so they fit in with other errors.
- There's no `nil`. A value that may be missing is an `Option<T>`.
- `?` passes an error up to the caller in one character.

### Newtypes

- `struct Bitcoin(u64)` gives a number a meaning, costs nothing at runtime and starts with no
  abilities. You derive or implement exactly the ones that make sense.
- `Display` is how a type presents itself to people. Use it to make failure messages readable.

### TDD

- The compiler did a lot of the teaching in this chapter. Each derive went in when an error asked
  for it, not before.
- A test that pinned an error message turned out to be fragile. Listening to that pushed us towards
  a typed error, which is better for every caller, not only for the tests.

Ownership is the part of Rust that takes longest to feel natural. You don't need to memorise the
rules: write the code you think is right, read what the borrow checker says, and ask yourself which
of the rules above it's applying. Its messages are precise, and after a while you'll start to see
the same few patterns again and again.
