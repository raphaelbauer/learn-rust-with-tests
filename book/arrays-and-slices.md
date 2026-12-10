# Arrays and slices

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays)**

Most programs deal with lists of things: prices in a basket, lines in a file, scores in a game. Rust
gives you three closely related ways to hold a run of values of the same type, and this chapter meets
all of them:

- an **array**, `[i32; 5]`, which holds exactly five numbers, no more and no less
- a **vector**, `Vec<i32>`, which owns a list that can grow and shrink
- a **slice**, `&[i32]`, which borrows a view of numbers that live somewhere else

We'll use them to write a `sum` function and a few variations of it. Along the way you'll take your
first proper look at **borrowing**, meet **iterators**, and measure **test coverage**.

## Write the test first

Start a new library with `cargo new --lib arrays` and replace `src/lib.rs` with a test:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_5_numbers() {
        let numbers = [1, 2, 3, 4, 5];

        let got = sum(numbers);
        let want = 15;

        assert_eq!(got, want, "given {numbers:?}");
    }
}
```

`[1, 2, 3, 4, 5]` is an **array literal**. Its type is written `[i32; 5]`: the element type, then the
length. The length is fixed when the array is created. If you want five zeros, `[0; 5]` is a
shortcut for `[0, 0, 0, 0, 0]`.

`assert_eq!` takes an optional message after the two values, written like a `format!` string. When the
assertion fails, the message is printed too. Including the input makes a failure much easier to
understand.

`{numbers:?}` prints the array with its **Debug** format, the one meant for programmers. `{numbers}`
(the **Display** format, meant for end users) won't compile here: Rust has no idea how you'd want
an array shown to a user, so it doesn't guess. Debug formatting works for arrays, vectors and most
standard types.

## Try to run the test

```text
error[E0425]: cannot find function `sum` in this scope
 --> src/lib.rs:9:19
  |
9 |         let got = sum(numbers);
  |                   ^^^ not found in this scope
```

## Make it compile, then watch it fail

```rust
pub fn sum(numbers: [i32; 5]) -> i32 {
    0
}
```

```text
---- tests::sums_a_collection_of_5_numbers stdout ----

thread 'tests::sums_a_collection_of_5_numbers' panicked at src/lib.rs:16:9:
assertion `left == right` failed: given [1, 2, 3, 4, 5]
  left: 0
 right: 15
```

Our message appears right after `failed:`, so we can see the input that caused the failure.

## Write enough code to make it pass

```rust
pub fn sum(numbers: [i32; 5]) -> i32 {
    let mut total = 0;
    for i in 0..5 {
        total += numbers[i];
    }
    total
}
```

`numbers[i]` reads the element at position `i`, counting from zero. The range `0..5` from the last
chapter produces exactly the positions we need, and `+=` adds to `total` in place.

The test passes. The code is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v1).

## Refactor

Rust comes with a second pair of eyes called **Clippy**, a linter that knows hundreds of common
mistakes and clumsy patterns. It's installed along with Rust. Run it:

```sh
cargo clippy
```

```text
warning: the loop variable `i` is only used to index `numbers`
 --> src/lib.rs:3:14
  |
3 |     for i in 0..5 {
  |              ^^^^
  |
note: for this index operation
 --> src/lib.rs:4:18
  |
4 |         total += numbers[i];
  |                  ^^^^^^^^^^
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_range_loop
  = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator
  |
3 -     for i in 0..5 {
3 +     for <item> in &numbers {
  |
```

Clippy's point: we only use `i` to fetch `numbers[i]`, so why not loop over the numbers directly? A
`for` loop can walk through the elements of an array just as well as through a range:

```rust
pub fn sum(numbers: [i32; 5]) -> i32 {
    let mut total = 0;
    for number in numbers {
        total += number;
    }
    total
}
```

That's shorter, and there's no index to get wrong. If you ever need the position *and* the value,
`for (i, number) in numbers.iter().enumerate()` gives you both. We'll use that later in this
chapter.

Make running `cargo clippy` a habit, just like `cargo test`. All the code in this book is
Clippy-clean. (The v1 code in the repository carries an `#[allow(clippy::needless_range_loop)]`
attribute to keep Clippy quiet about the warning we just fixed.)

The code is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v2).

### Arrays and their type

Rust counts the length as part of an array's type. Hand `sum` four numbers and it won't compile:

```rust
let numbers = [1, 2, 3, 4];
let got = sum(numbers);
```

```text
error[E0308]: mismatched types
  --> src/lib.rs:27:23
   |
27 |         let got = sum(numbers);
   |                   --- ^^^^^^^ expected an array with a size of 5, found one with a size of 4
   |                   |
   |                   arguments to this function are incorrect
```

Sometimes that's exactly what you want: an RGB colour is always three numbers, and a chess board
always has 64 squares. But a `sum` that only works for five numbers isn't much use. Most of the
time you'll want a collection whose length is only known while the program runs.

## Write the test first

Let's sum a collection of a different size. For that we use a **vector**, `Vec<i32>`: a list that
lives on the heap, owns its elements and can grow as you add more. The `vec!` macro creates one
with the values you list.

```rust
#[test]
fn sums_a_collection_of_any_size() {
    let numbers = vec![1, 2, 3];

    let got = sum(numbers);
    let want = 6;

    assert_eq!(got, want, "given {numbers:?}");
}
```

## Try to run the test

```text
error[E0308]: mismatched types
  --> src/lib.rs:27:23
   |
27 |         let got = sum(numbers);
   |                   --- ^^^^^^^ expected `[i32; 5]`, found `Vec<{integer}>`
   |                   |
   |                   arguments to this function are incorrect
   |
   = note: expected array `[i32; 5]`
             found struct `Vec<{integer}>`
```

## Make it compile, then watch it fail

Since `sum` has no users besides our tests, we're free to change its signature instead of adding a
`sum_vec` next to it.

The obvious move is to make `sum` take a `Vec<i32>`, and switch the first test over to
`vec![1, 2, 3, 4, 5]` as well. But now *neither* test compiles:

```text
error[E0382]: borrow of moved value: `numbers`
  --> src/lib.rs:20:39
   |
15 |         let numbers = vec![1, 2, 3, 4, 5];
   |             ------- move occurs because `numbers` has type `Vec<i32>`, which does not implement the `Copy` trait
16 |
17 |         let got = sum(numbers);
   |                       ------- value moved here
...
20 |         assert_eq!(got, want, "given {numbers:?}");
   |                                       ^^^^^^^ value borrowed here after move
   |
note: consider changing this parameter type in function `sum` to borrow instead if owning the value isn't necessary
  --> src/lib.rs:1:21
   |
 1 | pub fn sum(numbers: Vec<i32>) -> i32 {
   |        ---          ^^^^^^^^ this parameter takes ownership of the value
   |        |
   |        in this function
```

This is **ownership** at work. Every value in Rust has exactly one owner. When you pass a `Vec` to a
function that takes a `Vec`, you hand the vector over: it **moves** into the function, and the test
can't use `numbers` afterwards, not even to print it in a message.

Why didn't this happen with the array? An array of five numbers is small and cheap to duplicate, so
Rust simply copies it when you pass it along (that's what the `Copy` trait in the message is about).
A vector owns memory on the heap, and Rust never duplicates that behind your back.

The compiler's note tells us what to do: `sum` only needs to *look* at the numbers, so it should
**borrow** them instead of taking them. The type for borrowing a run of numbers is a **slice**,
`&[i32]`:

```rust
pub fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for number in numbers {
        total += number;
    }
    total
}
```

A slice is a view into a sequence of values stored somewhere else: in an array, in a vector, or in
part of either. It knows where the values start and how many there are, but it doesn't own them.
Callers borrow with `&`:

```rust
#[test]
fn sums_a_collection_of_5_numbers() {
    let numbers = [1, 2, 3, 4, 5];

    let got = sum(&numbers);
    let want = 15;

    assert_eq!(got, want, "given {numbers:?}");
}

#[test]
fn sums_a_collection_of_any_size() {
    let numbers = vec![1, 2, 3];

    let got = sum(&numbers);
    let want = 6;

    assert_eq!(got, want, "given {numbers:?}");
}
```

Notice that the first test went back to using an array. `&numbers` borrows the array as a slice just
as easily as it borrows a vector. One function now handles both.

`sum` borrows the numbers, it doesn't take them, so the test still owns `numbers` and can print it.
That's all you need to know about borrowing for now. It gets a whole chapter of its own later.

> **Rule of thumb:** if a function only reads a list, take a slice `&[T]`, not a `Vec<T>`. It's the
> same idea as taking `&str` rather than `String` for text. In fact, `&str` is a slice too: a slice
> of UTF-8 bytes.

> **Coming from Go:** Go slices do two jobs: they're a view of an array *and* the thing you `append`
> to. Rust splits those jobs. `Vec<T>` owns and grows, and `&[T]` only looks.

## Write enough code to make it pass

Nothing more to do: once it compiled, both tests went green.

## Refactor

`sum` is already in good shape, so let's look at the tests. A test suite isn't free: each test is
more code to read, run and update when the design changes. What you want from it is **confidence**
that the code works, and past a certain point, more tests of the same thing don't add any.

Our two tests check the same thing. If `sum` adds up five numbers correctly, there's little reason to
think three numbers would break it. One of them is redundant.

A **coverage** tool can help you think about this. It records which parts of your code ran during
the tests, so you can see what no test touches. The usual tool in Rust is
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), which you install once:

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
```

Then run your tests through it:

```sh
cargo llvm-cov
```

```text
running 2 tests
test tests::sums_a_collection_of_5_numbers ... ok
test tests::sums_a_collection_of_any_size ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename       Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover
----------------------------------------------------------------------------------------------------------------------------------
src/lib.rs          28                 0   100.00%           3                 0   100.00%          18                 0   100.00%
----------------------------------------------------------------------------------------------------------------------------------
TOTAL               28                 0   100.00%           3                 0   100.00%          18                 0   100.00%
```

(I've shortened the file path and dropped the branch columns, which stay empty unless you turn on
branch coverage.)

Everything ran. A **line** is a line of code, and a **region** is a smaller piece, such as one arm
of an `if`, so region coverage can catch gaps that line coverage misses. The counts include the test
functions themselves, because they live in the same file.

Now delete `sums_a_collection_of_5_numbers` and run it again:

```text
Filename       Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover
----------------------------------------------------------------------------------------------------------------------------------
src/lib.rs          17                 0   100.00%           2                 0   100.00%          12                 0   100.00%
----------------------------------------------------------------------------------------------------------------------------------
TOTAL               17                 0   100.00%           2                 0   100.00%          12                 0   100.00%
```

Still 100%, with one test less to look after. Coverage won't tell you whether your tests are *good*,
and chasing 100% for its own sake is a poor goal. It's useful for spotting code that no test runs.
If you work test-first, every line exists because a test asked for it, so your coverage tends to be
high without any extra effort.

> **Coming from Go:** `go test -cover` is built in. Rust's coverage comes from this Cargo plugin,
> which uses LLVM's instrumentation under the hood. `cargo llvm-cov --open` shows an HTML report with
> every line highlighted.

The code is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v3). It's a good moment to commit your work.

## Summing several collections

Next up is `sum_all`: it takes several collections of numbers and returns a new collection with the
total of each one. Given `[1, 2]` and `[0, 9]` it should return `[3, 9]`. Given just `[1, 1, 1]` it
should return `[3]`.

How do we pass "several collections"? Some languages have **variadic functions** that accept any
number of arguments. Rust doesn't. Only macros like `vec!` and `println!` can do that. A function
takes a fixed list of parameters, so we pass one slice that holds all the collections:
`&[Vec<i32>]`, a borrowed list of vectors.

> **Coming from Go:** there's no `...[]int`. The caller writes `sum_all(&[vec![1, 2], vec![0, 9]])`
> instead, which is about as short.

### Write the test first

```rust
#[test]
fn sums_each_collection() {
    let got = sum_all(&[vec![1, 2], vec![0, 9]]);
    let want = vec![3, 9];

    assert_eq!(got, want);
}
```

`&[vec![1, 2], vec![0, 9]]` builds an array of two vectors on the spot and borrows it as a slice.

We compare two vectors with `assert_eq!`, the same as we compared numbers and strings. Vectors are
equal when they have the same length and the same elements in the same order. When they differ,
`assert_eq!` prints both of them.

> **Coming from Go:** you can't use `==` on Go slices, which is why Go needs `slices.Equal`. In Rust,
> `==` works on `Vec`, arrays and slices as long as their elements can be compared. You can even
> compare a `Vec` with an array.

### Try to run the test

```text
error[E0425]: cannot find function `sum_all` in this scope
  --> src/lib.rs:25:19
   |
25 |         let got = sum_all(&[vec![1, 2], vec![0, 9]]);
   |                   ^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

```rust
pub fn sum_all(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    Vec::new()
}
```

The function borrows the list of vectors and returns a brand-new `Vec<i32>` that the caller will own.
`Vec::new()` creates an empty one.

```text
---- tests::sums_each_collection stdout ----

thread 'tests::sums_each_collection' panicked at src/lib.rs:32:9:
assertion `left == right` failed
  left: []
 right: [3, 9]
```

### Write enough code to make it pass

We need one total per collection, so let's make a vector of the right length, filled with zeros, and
fill in each slot:

```rust
pub fn sum_all(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    let mut sums = vec![0; numbers_to_sum.len()];
    for (i, numbers) in numbers_to_sum.iter().enumerate() {
        sums[i] = sum(numbers);
    }
    sums
}
```

New things here:

- `numbers_to_sum.len()` is the number of elements in the slice, as a `usize`.
- `vec![0; n]` makes a vector of `n` zeros, like `[0; 5]` for arrays, but `n` can be decided while
  the program runs.
- `.iter().enumerate()` walks through the slice and hands out pairs of position and element. The
  pattern `(i, numbers)` unpacks each pair into two variables.
- `sums[i] = …` overwrites the element at position `i`.
- `numbers` is a `&Vec<i32>`, but `sum` wants a `&[i32]`. Rust converts one into the other for us: a
  reference to a vector can be used wherever a slice is expected.

The tests pass. The code is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v4).

### Refactor

Indexing needs care. If you write to `sums[10]` and the vector only has two elements, Rust doesn't
corrupt memory. It **panics** at runtime: the program stops with an "index out of bounds" error.
That's safe, but it's still a crash. We can avoid the question altogether by starting with an empty
vector and pushing each total onto the end:

```rust
pub fn sum_all(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    let mut sums = Vec::new();
    for numbers in numbers_to_sum {
        sums.push(sum(numbers));
    }
    sums
}
```

`push` appends an element and grows the vector when needed, just like `push` on a `String`. No
lengths, no positions.

#### Iterators

Look at the two functions we have now. `sum` goes through a list and combines the elements into one
value. `sum_all` goes through a list and turns each element into something new. These are such common
jobs that Rust has a vocabulary for them: **iterators**.

```rust
pub fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

pub fn sum_all(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum.iter().map(|numbers| sum(numbers)).collect()
}
```

- `.iter()` creates an **iterator**, something that hands out the elements of the slice one at a time.
- `.sum()` consumes the iterator and adds everything up.
- `.map(…)` takes a closure and applies it to each element, producing a new iterator of results.
  Here each vector becomes its total.
- `.collect()` gathers whatever the iterator produces into a collection. Which collection? Rust
  works it out from the context: the function returns a `Vec<i32>`, so that's what `collect` builds.

You can read these one-liners from left to right as a description of the result: "go through the
numbers and sum them", "go through the lists, sum each one, and collect the totals". There's no
`mut` variable left to keep track of.

Iterators aren't slower than the loops they replace. The compiler turns them into the same kind of
machine code, which is why Rust programmers use them freely. Both styles are fine, though. If a loop
reads more clearly to you, write a loop.

You might wonder why we don't write `.map(sum)`. The elements are `&Vec<i32>`, while `sum` takes a
`&[i32]`. The automatic conversion from one to the other only happens when a function is actually
called, so the closure, which makes that call, is needed here.

Run the tests: still green. The code is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v5).

## Summing the tails

The next requirement changes `sum_all` into `sum_all_tails`. The **tail** of a collection is
everything except the first element, which is called the **head**. So given `[1, 2]` and `[0, 9]`, we
want `[2, 9]`.

### Write the test first

Replace the `sum_all` test with:

```rust
#[test]
fn sums_the_tails_of_each_collection() {
    let got = sum_all_tails(&[vec![1, 2], vec![0, 9]]);
    let want = vec![2, 9];

    assert_eq!(got, want);
}
```

### Try to run the test

```text
error[E0425]: cannot find function `sum_all_tails` in this scope
  --> src/lib.rs:25:19
   |
25 |         let got = sum_all_tails(&[vec![1, 2], vec![0, 9]]);
   |                   ^^^^^^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

Rename `sum_all` to `sum_all_tails` and run the test again:

```text
---- tests::sums_the_tails_of_each_collection stdout ----

thread 'tests::sums_the_tails_of_each_collection' panicked at src/lib.rs:28:9:
assertion `left == right` failed
  left: [3, 9]
 right: [2, 9]
```

### Write enough code to make it pass

```rust
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum
        .iter()
        .map(|numbers| sum(&numbers[1..]))
        .collect()
}
```

(The chain got too long for one line, so `cargo fmt` puts each step on its own line.)

`&numbers[1..]` takes a slice of the vector, starting at position 1 and running to the end. Ranges
inside square brackets select a part of an array, vector or slice:

| Expression | Selects |
|------------|---------|
| `&v[1..]`  | from position 1 to the end |
| `&v[..2]`  | from the start up to, but not including, position 2 |
| `&v[1..3]` | positions 1 and 2 |
| `&v[..]`   | everything |

Slicing doesn't copy anything. The new slice points into the same memory as the vector, with a
different start and length. Try a few slices of your own in a scratch test until the ranges feel natural.

The test passes. The code is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v6).

### Refactor

The implementation is a single expression, so leave it be. Think about edge cases instead. Every
collection in our tests had at least one element. With an empty vector, `&numbers[1..]` asks for a
slice that starts beyond the end. Let's see what Rust makes of that.

## Write the test first

Let's find out with a test:

```rust
#[test]
fn safely_sums_empty_collections() {
    let got = sum_all_tails(&[vec![], vec![3, 4, 5]]);
    let want = vec![0, 9];

    assert_eq!(got, want);
}
```

## Try to run the test

```text
running 3 tests
test tests::sums_a_collection_of_any_size ... ok
test tests::sums_the_tails_of_each_collection ... ok
test tests::safely_sums_empty_collections ... FAILED

failures:

---- tests::safely_sums_empty_collections stdout ----

thread 'tests::safely_sums_empty_collections' panicked at src/lib.rs:8:36:
range start index 1 out of range for slice of length 0
```

The code compiled, and then it crashed. Look at the location: `src/lib.rs:8:36` is not the test, it's
our `&numbers[1..]`. You can't start a slice at position 1 when there's no position 1.

This is the difference between a **compile error** and a **runtime error**. The compiler catches
compile errors before anyone runs the code, and that's why we've been so happy to see them. A runtime
panic shows up while the program is running, maybe in front of a user. We were lucky to find this
one with a test.

## Write enough code to make it pass

Give empty collections a total of zero:

```rust
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum
        .iter()
        .map(|numbers| {
            if numbers.is_empty() {
                0
            } else {
                sum(&numbers[1..])
            }
        })
        .collect()
}
```

A closure can have a whole block as its body, and like a function, it returns the value of its last
expression. The `if`/`else` here produces either `0` or the sum of the tail.

All three tests pass.

## Refactor

The code works, but it relies on discipline: the `is_empty` check and the slicing are separate
steps, and if someone later removes the check, the panic is back. The standard library has a method
that does both steps at once.
[`split_first`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first) splits a slice
into its head and its tail, if it has a head:

```rust
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum
        .iter()
        .map(|numbers| sum_tail(numbers))
        .collect()
}

fn sum_tail(numbers: &[i32]) -> i32 {
    match numbers.split_first() {
        Some((_head, tail)) => sum(tail),
        None => 0,
    }
}
```

`split_first` returns an **`Option`**, Rust's way of saying "there may or may not be a value".
An `Option` is either `Some(value)` or `None`. For a non-empty slice we get `Some((head, tail))`, and
for an empty one, `None`. Because `match` must cover every case, the compiler won't let us forget
about the empty slice. And since there's no indexing, there's nothing left that can panic. We don't
need the head, so we name it `_head`. The underscore tells Rust that leaving it unused is deliberate.

We also pulled the per-collection logic into a small private function, `sum_tail`, so
`sum_all_tails` reads as one sentence again.

`Option` is everywhere in Rust. Whenever a value might be missing, you'll find one, where other
languages would use `null` or a special value. For example, `numbers.get(1..)` returns
`Some(slice)` or `None` instead of panicking. You'll get to know `Option` well in the coming chapters.

### Refactoring the tests

The two `sum_all_tails` tests repeat the same steps: call the function, compare the result. Let's give
them a helper, and keep it where only they can see it, in a module of their own:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_any_size() {
        let numbers = vec![1, 2, 3];

        let got = sum(&numbers);
        let want = 6;

        assert_eq!(got, want, "given {numbers:?}");
    }

    mod sum_all_tails {
        use super::*;

        #[test]
        fn sums_the_tails_of_each_collection() {
            check_sums(&[vec![1, 2], vec![0, 9]], &[2, 9]);
        }

        #[test]
        fn safely_sums_empty_collections() {
            check_sums(&[vec![], vec![3, 4, 5]], &[0, 9]);
        }

        #[track_caller]
        fn check_sums(numbers_to_sum: &[Vec<i32>], want: &[i32]) {
            let got = sum_all_tails(numbers_to_sum);

            assert_eq!(got, want, "given {numbers_to_sum:?}");
        }
    }
}
```

- `mod sum_all_tails` groups the tests for one function. Test names include the module path, so the
  output now reads `tests::sum_all_tails::safely_sums_empty_collections`. (A module and a function may
  share a name, because Rust keeps the names of modules and functions apart.)
- `check_sums` is private to that module, so tests elsewhere in the file can't use it by accident.
  Keeping helpers as close as possible to the code that needs them is good design, in tests too.
- `#[track_caller]` makes a failure point at the test that called the helper, as in Hello World.
- The helper adds the input to the failure message, which none of the old `sum_all_tails` tests did.
- Each test is now a single statement: these collections have those tail sums.

Typed parameters also make the helper hard to misuse. Write the expected totals as text by mistake,
and the build fails before any test runs:

```rust
check_sums(&[vec![1, 2], vec![0, 9]], "2, 9");
```

```text
error[E0308]: mismatched types
  --> src/lib.rs:38:51
   |
38 |             check_sums(&[vec![1, 2], vec![0, 9]], "2, 9");
   |             ----------                            ^^^^^^ expected `&[i32]`, found `&str`
   |             |
   |             arguments to this function are incorrect
```

Finally, let's check that coverage tool from earlier. Delete `safely_sums_empty_collections` for a
moment and ask `cargo llvm-cov` which lines no test runs:

```sh
cargo llvm-cov --show-missing-lines
```

```text
Filename       Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover
----------------------------------------------------------------------------------------------------------------------------------
src/lib.rs          39                 1    97.44%           7                 0   100.00%          26                 1    96.15%
----------------------------------------------------------------------------------------------------------------------------------
TOTAL               39                 1    97.44%           7                 0   100.00%          26                 1    96.15%
Uncovered Lines:
src/lib.rs: 15
```

Line 15 is `None => 0,`. Without the test, nothing checks what happens to an empty collection, and the
coverage report points straight at it. Put the test back.

The code is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/arrays/v7).

## Wrapping up

We've covered a lot of ground in this chapter.

### Rust

- **Arrays** `[T; N]` have a fixed length that's part of their type. `[0; 5]` repeats a value.
- **Vectors** `Vec<T>` own a list on the heap that can grow. Create them with `vec![…]` or
  `Vec::new()`, and add to them with `push`.
- **Slices** `&[T]` borrow a view of an array, a vector or part of one. A function that only reads a
  list should take a slice, so it works with all of them and leaves the caller's data where it is.
- Passing a `Vec` by value **moves** it into the function. **Borrowing** with `&` lets the caller keep
  it. You'll learn the full rules in the chapter on ownership.
- `for item in collection` walks through the elements. `.iter().enumerate()` adds the positions.
- `&v[1..]` slices with a range. Going out of bounds **panics** at runtime.
- **Iterators** describe a computation in steps: `.iter()`, `.map(…)`, `.sum()`, `.collect()`.
- `Option` (`Some` or `None`) represents a value that might be missing, and `split_first` uses it to
  make the empty case impossible to forget.
- `assert_eq!` compares vectors directly and can print a custom message. `{:?}` uses the Debug format.
- **Clippy** (`cargo clippy`) points out code that could be simpler or safer.

### TDD

- Tests are code you maintain. Keep the ones that add confidence and delete the ones that only
  repeat others.
- **Coverage** (`cargo llvm-cov`) shows code that no test runs. It's a flashlight, not a target.
- Ask "what about the empty case?" and write a test for it. A runtime panic found by a test is one
  that no user will ever see.
- Test code deserves refactoring too: helpers with clear types, kept close to where they're used.

Nothing here was specific to `i32`: `Vec<String>`, `[bool; 3]` and the `&[Vec<i32>]` you've just
used all follow the same rules. To dig deeper, the
[`slice` documentation](https://doc.rust-lang.org/std/primitive.slice.html) and the
[`Vec` documentation](https://doc.rust-lang.org/std/vec/struct.Vec.html) list everything you can do
with them. Try a few methods out in tests.
