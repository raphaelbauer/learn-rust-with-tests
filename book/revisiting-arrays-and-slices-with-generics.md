# Revisiting arrays and slices with generics

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/revisiting-arrays)**

In [Arrays and slices](arrays-and-slices.md) we wrote `sum` and `sum_all_tails`. Here they are again,
written with plain loops:

```rust
pub fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for number in numbers {
        total += number;
    }
    total
}

pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    let mut sums = Vec::new();
    for numbers in numbers_to_sum {
        match numbers.split_first() {
            Some((_head, tail)) => sums.push(sum(tail)),
            None => sums.push(0),
        }
    }
    sums
}
```

Different jobs, same shape:

1. Start with a value: `0`, or an empty `Vec`.
2. Go through the collection and combine each item with the value so far, which gives the new value
   so far.
3. When the items run out, return the value.

This shape has a name, or rather two: **fold** and **reduce**. Functional programmers use it all
the time, and so do Rust's iterators. The name may sound academic, but you've written that loop
many times. In this chapter we'll write the function ourselves with the generics from the
[previous chapter](generics.md), use it in several places, and then meet the version the standard
library already has.

The crates are called `revisiting-arrays-v1` to `v3`. In a real project these functions would simply
live in the crate you already have.

## A generic refactor

There's a trap with new language features: using them because they're new, not because the code
needs them. We're safe from that here. `sum` and `sum_all_tails` already work and have tests, so
anything we try happens in the refactoring step: change the code, run the tests, keep the change if
it's better and throw it away if it isn't.

Copy the two functions and their tests from the arrays chapter:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_any_size() {
        assert_eq!(sum(&[1, 2, 3]), 6);
    }

    #[test]
    fn sums_the_tails_of_each_collection() {
        assert_eq!(sum_all_tails(&[vec![1, 2], vec![0, 9]]), vec![2, 9]);
    }

    #[test]
    fn safely_sums_empty_collections() {
        assert_eq!(sum_all_tails(&[vec![], vec![3, 4, 5]]), vec![0, 9]);
    }
}
```

Then try writing a generic `reduce` yourself and use it inside both functions. Begin with the
parameters, because they almost write the function for you:

- the collection to go through
- a function that combines the value so far with the next item
- the starting value

### A first attempt

The item type is the type parameter, `A`. My first try used `A` for everything:

```rust
pub fn reduce<A>(collection: &[A], f: impl Fn(A, A) -> A, initial: A) -> A {
    let mut result = initial;
    for item in collection {
        result = f(result, item);
    }
    result
}
```

```text
error[E0308]: mismatched types
 --> src/lib.rs:4:28
  |
1 | pub fn reduce<A>(collection: &[A], f: impl Fn(A, A) -> A, initial: A) -> A {
  |               - expected this type parameter
...
4 |         result = f(result, item);
  |                  -         ^^^^ expected type parameter `A`, found `&A`
  |                  |
  |                  arguments to this function are incorrect
```

The ownership rules are telling us something. `reduce` *borrows* the collection (`&[A]`), so looping
over it gives us `&A`, references to items that still belong to the caller. We can't hand out the
items themselves without taking them away from their owner. The value so far is different: `reduce`
owns it, passes it into `f`, gets a new one back, and passes *that* in next time. So the combining
function takes the value so far by value and the item by reference:

```rust
/// Combines all items of `collection` into one value, starting from `initial`.
pub fn reduce<A>(collection: &[A], f: impl Fn(A, &A) -> A, initial: A) -> A {
    let mut result = initial;
    for item in collection {
        result = f(result, item);
    }
    result
}
```

`f: impl Fn(A, &A) -> A` means "any function or closure that takes an `A` and an `&A` and returns
an `A`". `Fn` is one of three closure traits. We'll see the other two later in this chapter.

That's the whole pattern. There's no `i32` and no `Vec` in sight, just the shape of the loop. And
anyone who knows the word "reduce" from another language knows what the function does without
reading the body.

### Using it

```rust
/// Adds up all the numbers.
pub fn sum(numbers: &[i32]) -> i32 {
    let add = |total, number: &i32| total + number;
    reduce(numbers, add, 0)
}

/// Sums all numbers but the first of each collection.
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    let sum_tail = |mut sums: Vec<i32>, numbers: &Vec<i32>| {
        match numbers.split_first() {
            Some((_head, tail)) => sums.push(sum(tail)),
            None => sums.push(0),
        }
        sums
    };
    reduce(numbers_to_sum, sum_tail, Vec::new())
}
```

The tests still pass. Each function now opens with its *rule*: how to add a number, how to add one
tail's sum to the list. Going through the collection is `reduce`'s business.

Look at `sum_tail`. It takes `sums` by value and marks it `mut`, pushes onto it, and returns it. The
`Vec` travels through `reduce` from one call to the next. No two places ever have it at the same
time, so there's no shared state to worry about.

### More uses for reduce

The tests let us try `reduce` on other jobs:

```rust
    #[test]
    fn reduce_can_multiply_all_elements() {
        let multiply = |x: i32, y: &i32| x * y;

        assert_eq!(reduce(&[1, 2, 3], multiply, 1), 6);
    }

    #[test]
    fn reduce_can_concatenate_strings() {
        let concatenate = |x: String, y: &String| x + y;
        let words = ["a".to_string(), "b".to_string(), "c".to_string()];

        assert_eq!(reduce(&words, concatenate, String::new()), "abc");
    }
```

Both pass. Notice the starting values. For adding it's `0`, for multiplying it's `1` (start at `0`
and every product would be `0`), and for joining strings it's the empty string. Each is the value
that changes nothing when you combine it with something else. Mathematicians call that the
**identity element** of the operation.

The starting value also decides what an *empty* collection gives you: `sum(&[])` is `0`, and
multiplying nothing gives `1`.

> **Coming from Go:** Go has a zero value for every type, so you might wonder why `Reduce` needs an
> initial value at all. In Rust the question doesn't come up. There are no zero values, so the
> starting point always has to be given, and multiplication shows why it should be.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/revisiting-arrays/v1).

## Reducing into a different type

So far the items and the result have always had the same type. Let's write something where they
don't: a bank that works out a person's balance from a list of transactions.

We'll count money in whole units as `i64`. Floating-point numbers can't represent most decimal
fractions exactly, so they're a poor choice for money. A real bank would count cents as integers.

### Write the test first

The bank gets its own module, `src/bank.rs`, which `lib.rs` declares with `pub mod bank;`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balance_for_adds_money_received_and_subtracts_money_sent() {
        let transactions = vec![
            Transaction {
                from: "Alice".to_string(),
                to: "Bob".to_string(),
                sum: 100,
            },
            Transaction {
                from: "Carol".to_string(),
                to: "Alice".to_string(),
                sum: 25,
            },
        ];

        assert_eq!(balance_for(&transactions, "Bob"), 100);
        assert_eq!(balance_for(&transactions, "Alice"), -75);
        assert_eq!(balance_for(&transactions, "Carol"), -25);
    }
}
```

### Try to run the test

```text
error[E0422]: cannot find struct, variant or union type `Transaction` in this scope
 --> src/bank.rs:8:13
  |
8 |             Transaction {
  |             ^^^^^^^^^^^ not found in this scope

error[E0425]: cannot find function `balance_for` in this scope
  --> src/bank.rs:20:20
   |
20 |         assert_eq!(balance_for(&transactions, "Bob"), 100);
   |                    ^^^^^^^^^^^ not found in this scope
```

(Plus the same errors for the second transaction and the other two asserts.)

### Make it compile, then watch it fail

```rust
/// Money moving from one person to another.
#[derive(Debug)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub sum: i64,
}

/// Works out how much money `name` has, given everything they sent and received.
pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
    0
}
```

Apart from warnings about the unused parameters:

```text
thread 'bank::tests::balance_for_adds_money_received_and_subtracts_money_sent' panicked at src/bank.rs:33:9:
assertion `left == right` failed
  left: 0
 right: 100
```

`assert_eq!` stops the test at the first failure, so we only hear about Bob. Once his balance is
right, the next assert gets its turn.

### Write enough code to make it pass

First without `reduce`, the way we'd write it if `reduce` didn't exist:

```rust
pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
    let mut balance = 0;
    for transaction in transactions {
        if transaction.from == name {
            balance -= transaction.sum;
        }
        if transaction.to == name {
            balance += transaction.sum;
        }
    }
    balance
}
```

All green. If this were a real project, now would be the moment to commit. That way, whatever we try
next, getting back to working code is one `git checkout` away.

### Refactor

It's our familiar shape again: start at `0`, adjust for each transaction, return. Let's use
`reduce`:

```rust
use crate::reduce;
```

```rust
pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
    let adjust_balance = |balance: i64, transaction: &Transaction| {
        if transaction.from == name {
            return balance - transaction.sum;
        }
        if transaction.to == name {
            return balance + transaction.sum;
        }
        balance
    };
    reduce(transactions, adjust_balance, 0)
}
```

`use crate::reduce;` brings in the function from the crate root, `lib.rs`. The closure *captures*
`name` from `balance_for`, so it can compare against it without taking it as a parameter.

```text
error[E0308]: mismatched types
  --> src/bank.rs:22:12
   |
12 | pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
   |                                                                 --- this return type influences the call expression's return type
...
22 |     reduce(transactions, adjust_balance, 0)
   |     ------ ^^^^^^^^^^^^ expected `&[i64]`, found `&[Transaction]`
   |     |
   |     arguments to this function are incorrect
   |
   = note: expected reference `&[i64]`
              found reference `&[Transaction]`
```

There's a second error too, saying the closure's `&Transaction` should be `&i64`. Both come from
the same place. Our `reduce` uses `A` for the items *and* for the result, so a collection of
transactions can only reduce to a transaction. The compiler saw that we want an `i64` back, took
`A = i64`, and then the transactions didn't fit.

The fix is to give the result a type parameter of its own:

```rust
/// Combines all items of `collection` into one value, starting from `initial`.
pub fn reduce<A, B>(collection: &[A], f: impl Fn(B, &A) -> B, initial: B) -> B {
    let mut result = initial;
    for item in collection {
        result = f(result, item);
    }
    result
}
```

Items are `A`, the result is `B`. They *may* be the same type, as in `sum`, but they don't have to
be. Only the signature changed. The body is the same, and none of the callers had to change. All
tests pass, the bank's included.

Adding a type parameter made `reduce` accept *more* uses. It also lets the string test do something
it couldn't before: join `&str` slices into one owned `String`, so `A = &str` and `B = String`:

```rust
    #[test]
    fn reduce_can_concatenate_strings() {
        let concatenate = |text: String, word: &&str| text + word;

        assert_eq!(reduce(&["a", "b", "c"], concatenate, String::new()), "abc");
    }
```

The item type is `&&str`: a reference (from `reduce`) to an item that is itself a `&str`. `String + &str`
appends to the string, and Rust's deref coercion takes care of the extra `&`.

### Accounts

The bank would read better with accounts instead of bare names. Here's the test I wanted to be able
to write. I'll skip the individual TDD steps, since they're like the ones above:

```rust
    #[test]
    fn new_balance_for_applies_every_transaction_to_an_account() {
        // given
        let alice = Account {
            name: "Alice".to_string(),
            balance: 100,
        };
        let bob = Account {
            name: "Bob".to_string(),
            balance: 75,
        };
        let carol = Account {
            name: "Carol".to_string(),
            balance: 200,
        };
        let transactions = vec![
            Transaction::new(&bob, &alice, 100),
            Transaction::new(&carol, &bob, 25),
        ];

        // then
        assert_eq!(new_balance_for(&alice, &transactions).balance, 200);
        assert_eq!(new_balance_for(&bob, &transactions).balance, 0);
        assert_eq!(new_balance_for(&carol, &transactions).balance, 175);
    }
```

And the code that makes it pass:

```rust
impl Transaction {
    pub fn new(from: &Account, to: &Account, sum: i64) -> Self {
        Transaction {
            from: from.name.clone(),
            to: to.name.clone(),
            sum,
        }
    }
}

/// Someone's bank account.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub name: String,
    pub balance: i64,
}

/// Returns the account as it looks after all the transactions.
pub fn new_balance_for(account: &Account, transactions: &[Transaction]) -> Account {
    reduce(transactions, apply_transaction, account.clone())
}

fn apply_transaction(mut account: Account, transaction: &Transaction) -> Account {
    if transaction.from == account.name {
        account.balance -= transaction.sum;
    }
    if transaction.to == account.name {
        account.balance += transaction.sum;
    }
    account
}
```

Some things to notice:

- `reduce` doesn't care whether `f` is a closure or a named function. `apply_transaction` has the
  right signature, `(Account, &Transaction) -> Account`, so we pass it by name.
- `new_balance_for` borrows the account and starts from a *clone*. The caller's `alice` stays as it
  was, and they get a new `Account` back.
- `apply_transaction` owns the account it's given, changes it and returns it. That's the same
  hand-over we saw in `sum_tail`.

Read `new_balance_for` out loud: "apply every transaction to the account". It says *what* happens.
The *how* (a loop, a mutable variable) is out of sight in `reduce`, and the business rule for one
transaction sits in `apply_transaction`, small enough to understand at a glance. When you skim
code to find out what it does, this style helps.

A fold is useful well beyond sums. A few more ideas to try: count how often each word appears in a
text by folding into a `HashMap`, find the longest line in a file, or merge several layers of
settings into one, where later layers win.

## Find

Generic functions that take other functions save a lot of repetition. A function that finds the
first matching item in a slice is a classic. First the test:

```rust
    #[test]
    fn find_returns_the_first_even_number() {
        let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

        let first_even_number = find(&numbers, |x| x % 2 == 0);

        assert_eq!(first_even_number, Some(&2));
    }
```

and an implementation:

```rust
/// Returns the first item for which `predicate` is true.
pub fn find<A>(items: &[A], predicate: impl Fn(&A) -> bool) -> Option<&A> {
    for item in items {
        if predicate(item) {
            return Some(item);
        }
    }
    None
}
```

A function that answers yes or no about a value is called a *predicate*. `find` returns an
`Option<&A>`: a reference to the item inside the slice, so nothing is copied, or `None` if no item
matches. A test for that case too:

```rust
    #[test]
    fn find_returns_none_when_nothing_matches() {
        assert_eq!(find(&[1, 3, 5], |x| x % 2 == 0), None);
    }
```

Because `find` is generic, it works with our own types just as well:

```rust
    #[derive(Debug, PartialEq)]
    struct Person {
        name: String,
    }

    #[test]
    fn find_works_with_any_type() {
        // given
        let people = [
            Person {
                name: "Ada Lovelace".to_string(),
            },
            Person {
                name: "Alan Turing".to_string(),
            },
            Person {
                name: "Grace Hopper".to_string(),
            },
        ];

        // when
        let found = find(&people, |person| person.name.contains("Turing"));

        // then
        let want = Person {
            name: "Alan Turing".to_string(),
        };
        assert_eq!(found, Some(&want));
    }
```

The tests pass, but clippy has something to say:

```text
error: manual implementation of `Iterator::find`
  --> src/lib.rs:14:5
   |
14 | /     for item in items {
15 | |         if predicate(item) {
16 | |             return Some(item);
...  |
19 | |     None
   | |________^ help: replace with an iterator: `items.iter().find(|&item| predicate(item)).map(|v| v as _)`
   |
   = note: `-D clippy::manual-find` implied by `-D warnings`
```

Fair point. We'll get to the standard library's version at the end of the chapter. Until then we
keep ours on purpose, so we silence this lint for this one function and say why:

```rust
/// Returns the first item for which `predicate` is true.
// Clippy points out that the standard library already has this. We write it by hand to learn how.
#[allow(clippy::manual_find)]
pub fn find<A>(items: &[A], predicate: impl Fn(&A) -> bool) -> Option<&A> {
```

## `Fn`, `FnMut` and `FnOnce`

Both of our functions take `impl Fn(...)`. Is that the right choice? Let's write a test that counts
how often `reduce` calls its function. We expect once per item:

```rust
    #[test]
    fn reduce_calls_the_function_once_per_item() {
        let mut calls = 0;
        let count_and_add = |total: i32, number: &i32| {
            calls += 1;
            total + number
        };

        let total = reduce(&[1, 2, 3], count_and_add, 0);

        assert_eq!(total, 6);
        assert_eq!(calls, 3);
    }
```

```text
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
  --> src/lib.rs:76:29
   |
76 |         let count_and_add = |total: i32, number: &i32| {
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^ this closure implements `FnMut`, not `Fn`
77 |             calls += 1;
   |             ----- closure is `FnMut` because it mutates the variable `calls` here
...
81 |         let total = reduce(&[1, 2, 3], count_and_add, 0);
   |                     ------             ------------- the requirement to implement `Fn` derives from here
   |                     |
   |                     required by a bound introduced by this call
   |
note: required by a bound in `reduce`
  --> src/lib.rs:4:47
   |
 4 | pub fn reduce<A, B>(collection: &[A], f: impl Fn(B, &A) -> B, initial: B) -> B {
   |                                               ^^^^^^^^^^^^^^ required by this bound in `reduce`
```

Rust sorts closures into three traits, depending on what they do with the variables they capture:

- **`Fn`**: the closure only *reads* what it captured. You can call it as often as you like, even
  from several places at once.
- **`FnMut`**: the closure *changes* something it captured, like `calls` here. You can call it as
  often as you like, but only one call at a time, and whoever calls it needs mutable access to it.
- **`FnOnce`**: the closure may *use up* something it captured, for example by moving a captured
  `String` out. It can only be called once.

They're nested. Every `Fn` closure is also `FnMut`, and every `FnMut` closure is also `FnOnce`. You
never choose the trait when you write a closure: the compiler looks at the body and picks the most
capable trait that fits. Plain named functions like `apply_transaction` capture nothing, so they
implement all three.

So the choice belongs to the function that *accepts* the closure. The less it demands, the more
closures it accepts. `reduce` calls `f` many times, but always one call after the other, never two
at once. That's exactly what `FnMut` allows:

```rust
pub fn reduce<A, B>(collection: &[A], mut f: impl FnMut(B, &A) -> B, initial: B) -> B {
```

The parameter needs `mut` now, because calling an `FnMut` closure can change it. The counting test
passes, and so does everything else.

Why not go all the way to `FnOnce`? Because then `reduce` may call `f` only once, and the compiler
holds us to that:

```text
error[E0382]: use of moved value: `f`
 --> src/lib.rs:7:18
  |
4 | pub fn reduce<A, B>(collection: &[A], f: impl FnOnce(B, &A) -> B, initial: B) -> B {
  |                                       - move occurs because `f` has type `impl FnOnce(B, &A) -> B`, which does not implement the `Copy` trait
5 |     let mut result = initial;
6 |     for item in collection {
  |     ---------------------- inside of this loop
7 |         result = f(result, item);
  |                  ^--------------
  |                  |
  |                  `f` moved due to this call, in previous iteration of loop
```

The rule of thumb for functions that take closures:

| How you call the closure            | Ask for  | Examples in std                     |
|-------------------------------------|----------|-------------------------------------|
| at most once                        | `FnOnce` | `Option::map`, `unwrap_or_else`     |
| many times, one call at a time      | `FnMut`  | `Iterator::fold`, `find`, `map`     |
| many times, possibly at once        | `Fn`     | `std::panic::set_hook`              |

`find` calls its predicate repeatedly, one call at a time, so it gets `FnMut` too:

```rust
pub fn find<A>(items: &[A], mut predicate: impl FnMut(&A) -> bool) -> Option<&A> {
```

> **Coming from Go:** a Go closure can always change the variables it captures, so the language
> needs only one kind of function value. Rust's three traits put "does this closure change
> anything?" into the type, which is how the compiler can rule out two threads changing the same
> captured variable at once.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/revisiting-arrays/v2).

## The standard library got there first

Clippy already hinted at it: Rust's iterators have all of this built in.

- [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold) is our
  `reduce`: a starting value and an `FnMut(B, Item) -> B`.
- [`Iterator::find`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.find) is our
  `find`.
- `sum`, `map` and `collect` handle the cases from the arrays chapter directly.

With those, the functions look like this:

```rust
/// Adds up all the numbers.
pub fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

/// Sums all numbers but the first of each collection.
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum
        .iter()
        .map(|numbers| match numbers.split_first() {
            Some((_head, tail)) => sum(tail),
            None => 0,
        })
        .collect()
}
```

```rust
/// Works out how much money `name` has, given everything they sent and received.
pub fn balance_for(transactions: &[Transaction], name: &str) -> i64 {
    let adjust_balance = |balance: i64, transaction: &Transaction| {
        if transaction.from == name {
            return balance - transaction.sum;
        }
        if transaction.to == name {
            return balance + transaction.sum;
        }
        balance
    };
    transactions.iter().fold(0, adjust_balance)
}

/// Returns the account as it looks after all the transactions.
pub fn new_balance_for(account: &Account, transactions: &[Transaction]) -> Account {
    transactions.iter().fold(account.clone(), apply_transaction)
}
```

`adjust_balance` and `apply_transaction` didn't change at all. They already had the shape `fold`
expects, because we gave `reduce` that shape.

What about `reduce` and `find` themselves? In real code you'd delete them and call `fold` and
`find` directly. Here they stay as one-line wrappers, so their tests can show, unchanged, that the
standard library behaves like our hand-written versions:

```rust
/// Combines all items of `collection` into one value, starting from `initial`.
///
/// This is `Iterator::fold` under another name.
pub fn reduce<A, B>(collection: &[A], f: impl FnMut(B, &A) -> B, initial: B) -> B {
    collection.iter().fold(initial, f)
}

/// Returns the first item for which `predicate` is true.
///
/// This is `Iterator::find` under another name.
pub fn find<A>(items: &[A], mut predicate: impl FnMut(&A) -> bool) -> Option<&A> {
    items.iter().find(|item| predicate(item))
}
```

`Iterator::find` passes its predicate a reference to each item, and `iter()` already yields
references, so the closure receives an `&&A`. Deref coercion turns that into the `&A` our predicate
wants. Every test from v2 passes without a single change, which is how you know the refactoring
kept the behaviour.

### Names matter

Watch out for one name: Rust also has
[`Iterator::reduce`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.reduce), and
it's *not* our `reduce`. It takes no starting value: it starts from the first item and returns an
`Option`, because an empty iterator has nothing to start from. What we built is `fold`.

That's a good reason to learn the established names. Before you write a helper called
`convert_all` or `first_matching`, check whether it's already `map` or `find`. Other programmers
will recognise the standard name at once, and a search engine will find it too.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/revisiting-arrays/v3).

## Wrapping up

### Rust

- Generic functions that take other functions (`impl FnMut(B, &A) -> B`) capture *patterns* such as
  fold and find, separate from any particular type.
- When a function borrows a collection, it hands out `&A`. The accumulator of a fold is *owned*
  and moves from one step to the next, so no state is ever shared.
- A second type parameter (`B`) let `reduce` turn transactions into a number or an account. Adding a
  parameter widened what the function accepts, without changing its body or its callers.
- Closures implement `Fn`, `FnMut` or `FnOnce`, depending on what they do with what they capture.
  Functions that take closures should ask for the least they need: `FnMut` for "many times, one at a
  time", `FnOnce` for "at most once".
- The standard library already has `fold`, `find`, `sum`, `map` and `collect`. Clippy will point you
  to them when you write the loop by hand.
- `Iterator::reduce` has no starting value and returns an `Option`. Our `reduce` is `fold`.
- Money belongs in integers, not floats.

### TDD

- New language features are best tried in the refactoring step, on code that already works and
  already has tests. If the experiment doesn't help, throw it away.
- Commit when the tests are green, before you refactor. Then a refactoring that goes wrong costs you
  nothing.
- When a refactoring leaves every test unchanged and green, you've shown that behaviour stayed the
  same. That's what let us swap our loops for the standard library's iterators without worrying.
- Abstractions found by refactoring working code fit, because they come from real examples. `fold`
  and `find` didn't come from a plan. They came from noticing the same loop over and over.
