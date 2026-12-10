# Intro to property based tests

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals)**

Converting numbers to Roman numerals is a classic coding kata, and a favourite in job interviews. It's
a good exercise for TDD because the full problem looks intimidating, but every small piece of it is
easy. At the end of the chapter we'll use it to meet a different kind of test: one where you describe
a *rule* and let the computer come up with the examples.

A quick refresher if Roman numerals are rusty for you. Romans wrote numbers by lining up symbols and
adding their values together:

| Symbol | Value |
| ------ | ----: |
| I      |     1 |
| V      |     5 |
| X      |    10 |
| L      |    50 |
| C      |   100 |
| D      |   500 |
| M      |  1000 |

So `III` is 3 and `XVI` is 16. There's a twist that makes it interesting: you may not write the same
symbol four times in a row. 4 is not `IIII` but `IV`, "one before five". Putting a smaller symbol in
front of a bigger one means "subtract it". With these rules 1984 becomes `MCMLXXXIV`.

Writing a function that produces `MCMLXXXIV` from 1984 in one go is hard to even think about. So we
won't. We start with 1, the most boring number there is, and let the tests pull us forward one small
step at a time.

## Starting with one

Create a library crate:

```sh
cargo new --lib roman-numerals
```

### Write the test first

Replace the contents of `src/lib.rs` with a test:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_1_to_i() {
        let got = convert_to_roman(1);
        let want = "I";

        assert_eq!(got, want);
    }
}
```

If you've worked through the earlier chapters, this should feel routine by now. Routine is good: it
means your attention is free for the problem.

### Try to run the test

```text
error[E0425]: cannot find function `convert_to_roman` in this scope
 --> src/lib.rs:7:19
  |
7 |         let got = convert_to_roman(1);
  |                   ^^^^^^^^^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    String::new()
}
```

We need to pick a type for the number. Roman numerals are never negative, and they never get very big,
so an unsigned 16-bit integer, `u16`, looks like a reasonable fit. It holds 0 to 65,535. Keep that
upper limit in mind, because it will come back to bite us at the end of the chapter.

We return a `String` because the function builds new text.

```text
warning: unused variable: `arabic`
 --> src/lib.rs:1:25
  |
1 | pub fn convert_to_roman(arabic: u16) -> String {
  |                         ^^^^^^ help: if this is intentional, prefix it with an underscore: `_arabic`

running 1 test
test tests::converts_1_to_i ... FAILED

---- tests::converts_1_to_i stdout ----

thread 'tests::converts_1_to_i' panicked at src/lib.rs:14:9:
assertion `left == right` failed
  left: ""
 right: "I"
```

### Write enough code to make it pass

```rust
pub fn convert_to_roman(_arabic: u16) -> String {
    "I".to_string()
}
```

Yes, we're hard-coding the answer. That's on purpose. The test is green, we've settled on the name and
signature of our function, and one rule of the domain is written down as a test. The `_` in front of
`_arabic` tells the compiler we know the parameter is unused, which silences the warning. It won't stay
unused for long.

If returning a constant feels like cheating, good. Use that itch to write the next test, the one that
makes the cheat stop working.

### Refactor

Nothing to tidy yet.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v1).

## Two

### Write the test first

```rust
#[test]
fn converts_1_to_i() {
    let got = convert_to_roman(1);
    let want = "I";

    assert_eq!(got, want);
}

#[test]
fn converts_2_to_ii() {
    let got = convert_to_roman(2);
    let want = "II";

    assert_eq!(got, want);
}
```

### Try to run the test

```text
running 2 tests
test tests::converts_1_to_i ... ok
test tests::converts_2_to_ii ... FAILED

---- tests::converts_2_to_ii stdout ----

thread 'tests::converts_2_to_ii' panicked at src/lib.rs:22:9:
assertion `left == right` failed
  left: "I"
 right: "II"
```

### Write enough code to make it pass

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    if arabic == 2 {
        return "II".to_string();
    }

    "I".to_string()
}
```

Still not much of an algorithm. We need more tests before a pattern shows up.

### Refactor

The two tests are copies of each other with different numbers. Whenever your tests boil down to
"for this input, expect that output", a **table-driven test** is a good fit: write the cases down as
data and run the same check over each of them.

```rust
#[test]
fn converts_arabic_numbers_to_roman_numerals() {
    let cases = [
        ("1 gets converted to I", 1, "I"),
        ("2 gets converted to II", 2, "II"),
    ];

    for (description, arabic, want) in cases {
        let got = convert_to_roman(arabic);

        assert_eq!(got, want, "{description}");
    }
}
```

- `cases` is an array of **tuples**. A tuple groups a few values of possibly different types without
  giving them names; `("2 gets converted to II", 2, "II")` has the type `(&str, u16, &str)`. Rust
  works out that the middle number is a `u16` because that's what `convert_to_roman` takes.
- `for (description, arabic, want) in cases` takes the tuples apart as it walks through the array.
  This is pattern matching again, the same idea you know from `match` and `let`.
- Anything after the two values in `assert_eq!` is a format string. It's printed when the assertion
  fails, so we can tell which case broke.

> **Coming from Go:** there's no `t.Run`. The loop runs inside a single test, and the first failing
> case panics and ends it. In practice that's fine: you fix one case at a time anyway. If you really
> want every case to show up as its own test, you can generate one `#[test]` function per case with a
> `macro_rules!` macro, as in the Reflection chapter.

Adding a case is now a single line.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v2).

## Three

### Write the test first

```rust
("3 gets converted to III", 3, "III"),
```

### Try to run the test

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:23:13:
assertion `left == right` failed: 3 gets converted to III
  left: "I"
 right: "III"
```

The description tells us straight away which case failed.

### Write enough code to make it pass

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    if arabic == 3 {
        return "III".to_string();
    }

    if arabic == 2 {
        return "II".to_string();
    }

    "I".to_string()
}
```

### Refactor

Those `if`s are getting silly, and they hint at what's really going on: we output one `I` for every
unit in `arabic`. Bigger numbers will clearly need some kind of arithmetic plus gluing strings
together. Let's restructure the code in that direction, knowing we may well throw it away later. The
tests will tell us if we break anything.

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    let mut result = String::new();

    for _ in 0..arabic {
        result.push('I');
    }

    result
}
```

- `String::new()` creates an empty string. A `String` owns a growable buffer on the heap, so adding
  to it doesn't create a new string every time.
- `push` appends a single `char` (single quotes). `push_str` appends a `&str` (double quotes); we'll
  need that one soon.
- `0..arabic` is a range that counts from 0 up to, but not including, `arabic`. We don't need the
  counter itself, so we name it `_`.

> **Coming from Go:** a `String` already behaves like a `strings.Builder`. There's no separate builder
> type to reach for.

The code now describes what we know about the domain so far. That's all we can ask of it.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v3).

## Four, and the rule about repeating

Here's where the Romans make our life harder. Four `I`s in a row is not allowed, so 4 is written `IV`.

### Write the test first

```rust
(
    "4 gets converted to IV (can't repeat more than 3 times)",
    4,
    "IV",
),
```

(`cargo fmt` spreads this case over several lines because the description is long.)

### Try to run the test

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:27:13:
assertion `left == right` failed: 4 gets converted to IV (can't repeat more than 3 times)
  left: "IIII"
 right: "IV"
```

### Write enough code to make it pass

The quickest way to green is a special case at the top:

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    if arabic == 4 {
        return "IV".to_string();
    }

    let mut result = String::new();

    for _ in 0..arabic {
        result.push('I');
    }

    result
}
```

### Refactor

That early return sits outside our "build up a string" idea. Let's fold it into the loop. To do that,
we count *down* from `arabic` instead of up:

```rust
pub fn convert_to_roman(arabic: u16) -> String {
    let mut result = String::new();

    for i in (1..=arabic).rev() {
        if i == 4 {
            result.push_str("IV");
            break;
        }
        result.push('I');
    }

    result
}
```

`1..=arabic` is an *inclusive* range: it includes `arabic` itself. `.rev()` walks it backwards. When
we reach 4, we write `IV` and stop. I'm not convinced this will survive the next few numbers, but it
keeps everything in one shape, and the tests are green.

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v4).

## Five

### Write the test first

```rust
("5 gets converted to V", 5, "V"),
```

### Try to run the test

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:32:13:
assertion `left == right` failed: 5 gets converted to V
  left: "IIV"
 right: "V"
```

### Write enough code to make it pass

Copy the trick we used for 4:

```rust
for i in (1..=arabic).rev() {
    if i == 5 {
        result.push('V');
        break;
    }
    if i == 4 {
        result.push_str("IV");
        break;
    }
    result.push('I');
}
```

### Refactor

The loop has grown a pattern: check for a value, write its symbol, stop. When a loop keeps jumping out
early like this, it's often trying to tell you something. Look at what it really does: every time it
writes a symbol, it has used up that symbol's value from `arabic`. That's subtraction, so let's write
it as subtraction.

```rust
pub fn convert_to_roman(mut arabic: u16) -> String {
    let mut result = String::new();

    while arabic > 0 {
        match arabic {
            5.. => {
                result.push('V');
                arabic -= 5;
            }
            4 => {
                result.push_str("IV");
                arabic -= 4;
            }
            _ => {
                result.push('I');
                arabic -= 1;
            }
        }
    }

    result
}
```

- `mut arabic` in the parameter list makes the parameter mutable inside the function. The caller isn't
  affected: a `u16` is copied into the function, and we change our own copy.
- `while arabic > 0` keeps going until everything has been converted.
- `5..` in the `match` is a **range pattern**. It matches 5 and anything above it. Arms are tried from
  top to bottom, so the order matters: the most valuable symbol has to come first.
- The `_` arm catches what's left (1, 2 and 3). The compiler insists that a `match` covers every
  possible `u16`, so we can't forget a case.

I'm fairly confident this handles 6, 7 and 8 already.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v5).

## Six to nine

### Write the test first

```rust
("6 gets converted to VI", 6, "VI"),
("7 gets converted to VII", 7, "VII"),
("8 gets converted to VIII", 8, "VIII"),
("9 gets converted to IX", 9, "IX"),
```

### Try to run the test

6, 7 and 8 pass straight away. 9 is another subtraction case, "one before ten":

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:45:13:
assertion `left == right` failed: 9 gets converted to IX
  left: "VIV"
 right: "IX"
```

### Write enough code to make it pass

Add an arm above `5..`:

```rust
9.. => {
    result.push_str("IX");
    arabic -= 9;
}
```

### Refactor

The code still seems to be hinting at something, but I can't quite see what yet. Let's keep going.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v6).

## Ten and beyond

### Write the test first

```rust
("10 gets converted to X", 10, "X"),
```

### Try to run the test

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:50:13:
assertion `left == right` failed: 10 gets converted to X
  left: "IXI"
 right: "X"
```

### Write enough code to make it pass

One more arm, at the top this time:

```rust
10.. => {
    result.push('X');
    arabic -= 10;
}
```

I'm now confident the code works up to 39, so let's add a few more cases to back that up:

```rust
("14 gets converted to XIV", 14, "XIV"),
("18 gets converted to XVIII", 18, "XVIII"),
("20 gets converted to XX", 20, "XX"),
("39 gets converted to XXXIX", 39, "XXXIX"),
```

They all pass.

### Refactor

Now I can see what's been bugging me. Every arm of the `match` does the same three things: compare
against a value, push a symbol, subtract the value. The only differences are the value and the
symbol. In other words, the `match` mixes **data** (which symbols exist and what they're worth) with
**behaviour** (how to use them). Let's pull the two apart.

```rust
/// A Roman numeral symbol and the value it stands for.
struct RomanNumeral {
    value: u16,
    symbol: &'static str,
}

/// Every symbol we know about, from the largest value to the smallest.
#[rustfmt::skip]
const ALL_ROMAN_NUMERALS: [RomanNumeral; 5] = [
    RomanNumeral { value: 10, symbol: "X" },
    RomanNumeral { value: 9, symbol: "IX" },
    RomanNumeral { value: 5, symbol: "V" },
    RomanNumeral { value: 4, symbol: "IV" },
    RomanNumeral { value: 1, symbol: "I" },
];

/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(mut arabic: u16) -> String {
    let mut result = String::new();

    for numeral in &ALL_ROMAN_NUMERALS {
        while arabic >= numeral.value {
            result.push_str(numeral.symbol);
            arabic -= numeral.value;
        }
    }

    result
}
```

There's a fair bit of Rust packed in here:

- `symbol` is a `&'static str` because every symbol is a string literal that lives inside the
  compiled program. We never need to own or change them.
- `const` declares a value that's fixed at compile time. Its type must be written out:
  `[RomanNumeral; 5]` is an **array** of exactly five `RomanNumeral`s. The length is part of the type,
  and you'll see in a minute why that's handy.
- `for numeral in &ALL_ROMAN_NUMERALS` borrows the array and visits each entry in order, largest
  first. For each one, the `while` loop takes away that value as many times as it fits.
- `#[rustfmt::skip]` asks `cargo fmt` to leave the table alone. Without it, rustfmt would spread each
  entry over four lines and our neat table would no longer look like a table.

The rules of Roman numerals are now written down as data, in one place, and the algorithm is short
enough to read in one glance: work through the symbols from biggest to smallest and use each one as
often as it fits.

The code so far is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v7).

## Forty and fifty

Does the new design hold up? Let's find out with the next symbol, `L` for 50.

### Write the test first

```rust
("40 gets converted to XL", 40, "XL"),
("47 gets converted to XLVII", 47, "XLVII"),
("49 gets converted to XLIX", 49, "XLIX"),
("50 gets converted to L", 50, "L"),
```

### Try to run the test

```text
thread 'tests::converts_arabic_numbers_to_roman_numerals' panicked at src/lib.rs:57:13:
assertion `left == right` failed: 40 gets converted to XL
  left: "XXXX"
 right: "XL"
```

### Write enough code to make it pass

This time we don't touch the algorithm at all. We add two entries to the table: `L` and `XL`, the
"ten before fifty" that 40 needs.

```rust
const ALL_ROMAN_NUMERALS: [RomanNumeral; 5] = [
    RomanNumeral { value: 50, symbol: "L" },
    RomanNumeral { value: 40, symbol: "XL" },
    RomanNumeral { value: 10, symbol: "X" },
    // ...
```

```text
error[E0308]: mismatched types
  --> src/lib.rs:6:47
   |
 6 |   const ALL_ROMAN_NUMERALS: [RomanNumeral; 5] = [
   |  ___________________________-----------------___^
   | |                           |
   | |                           expected because of the type of the constant
 7 | |     RomanNumeral { value: 50, symbol: "L" },
 8 | |     RomanNumeral { value: 40, symbol: "XL" },
 9 | |     RomanNumeral { value: 10, symbol: "X" },
...  |
13 | |     RomanNumeral { value: 1, symbol: "I" },
14 | | ];
   | |_^ expected an array with a size of 5, found one with a size of 7
   |
   = note: expected array `[RomanNumeral; 5]`
              found array `[RomanNumeral; 7]`
help: consider specifying the actual array length
```

The compiler counted the entries for us. Because the length is part of the array's type, the table
can't quietly end up with a different size than we said. Change the `5` to `7` and the tests pass.

## The rest of the numerals

Only three symbols are left:

| Symbol | Value |
| ------ | ----: |
| C      |   100 |
| D      |   500 |
| M      |  1000 |

Adding them follows the same routine as `L`: write test cases, watch them fail, add symbols to the
table. Don't forget the subtraction pairs `XC` (90), `CD` (400) and `CM` (900). Try it yourself
before reading on. Does your code turn 1984 into `MCMLXXXIV`?

Here is the finished table:

```rust
#[rustfmt::skip]
const ALL_ROMAN_NUMERALS: [RomanNumeral; 13] = [
    RomanNumeral { value: 1000, symbol: "M" },
    RomanNumeral { value: 900, symbol: "CM" },
    RomanNumeral { value: 500, symbol: "D" },
    RomanNumeral { value: 400, symbol: "CD" },
    RomanNumeral { value: 100, symbol: "C" },
    RomanNumeral { value: 90, symbol: "XC" },
    RomanNumeral { value: 50, symbol: "L" },
    RomanNumeral { value: 40, symbol: "XL" },
    RomanNumeral { value: 10, symbol: "X" },
    RomanNumeral { value: 9, symbol: "IX" },
    RomanNumeral { value: 5, symbol: "V" },
    RomanNumeral { value: 4, symbol: "IV" },
    RomanNumeral { value: 1, symbol: "I" },
];
```

And the final test:

```rust
#[test]
fn converts_arabic_numbers_to_roman_numerals() {
    let cases = [
        (1, "I"),
        (2, "II"),
        (3, "III"),
        (4, "IV"),
        (5, "V"),
        (6, "VI"),
        (7, "VII"),
        (8, "VIII"),
        (9, "IX"),
        (10, "X"),
        (14, "XIV"),
        (18, "XVIII"),
        (20, "XX"),
        (39, "XXXIX"),
        (40, "XL"),
        (47, "XLVII"),
        (49, "XLIX"),
        (50, "L"),
        (100, "C"),
        (90, "XC"),
        (400, "CD"),
        (500, "D"),
        (900, "CM"),
        (1000, "M"),
        (1984, "MCMLXXXIV"),
        (3999, "MMMCMXCIX"),
        (2014, "MMXIV"),
        (1006, "MVI"),
        (798, "DCCXCVIII"),
    ];

    for (arabic, roman) in cases {
        let got = convert_to_roman(arabic);

        assert_eq!(got, roman, "{arabic} gets converted to {roman}");
    }
}
```

The descriptions are gone. `(1984, "MCMLXXXIV")` says everything a description would, so the failure
message is now built from the data itself. I also threw in a few awkward numbers. With a table test
each extra case costs one line, so there's no reason to be stingy.

The algorithm didn't change once while we added all of this. Only the data grew.

The code so far is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v8).

## Going the other way

Now let's write the opposite function: it takes a Roman numeral and gives back the number.

### Write the test first

The cases we already have work just as well in reverse, so let's share them. Move the array out of the
test function and into the `tests` module as a constant:

```rust
const CASES: &[(u16, &str)] = &[
    (1, "I"),
    (2, "II"),
    // ... all the other cases ...
    (798, "DCCXCVIII"),
];

#[test]
fn converts_arabic_numbers_to_roman_numerals() {
    for &(arabic, roman) in CASES {
        let got = convert_to_roman(arabic);

        assert_eq!(got, roman, "{arabic} gets converted to {roman}");
    }
}

#[test]
fn converts_roman_numerals_to_arabic_numbers() {
    for &(arabic, roman) in &CASES[..1] {
        let got = convert_to_arabic(roman);

        assert_eq!(got, arabic, "{roman} gets converted to {arabic}");
    }
}
```

- `CASES` is a **slice** (`&[…]`) rather than an array, so we don't have to keep its length up to
  date by hand.
- Looping over a slice hands out *references* to its elements. The `&` in the pattern `&(arabic, roman)`
  unwraps the reference, so `arabic` and `roman` are plain values again.
- `&CASES[..1]` takes just the first element. Making all 29 cases pass at once would be a big leap, so
  we'll widen the window one step at a time.

### Try to run the test

```text
error[E0425]: cannot find function `convert_to_arabic` in this scope
  --> src/lib.rs:83:23
   |
83 |             let got = convert_to_arabic(roman);
   |                       ^^^^^^^^^^^^^^^^^ not found in this scope
   |
note: similarly named function `convert_to_roman` defined here
  --> src/lib.rs:22:1
   |
22 | pub fn convert_to_roman(mut arabic: u16) -> String {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: a function with a similar name exists
```

The compiler thinks we may have mistyped the name of the other function. Not this time.

### Make it compile, then watch it fail

```rust
pub fn convert_to_arabic(roman: &str) -> u16 {
    0
}
```

The function only reads the numeral, so it borrows a `&str`.

```text
thread 'tests::converts_roman_numerals_to_arabic_numbers' panicked at src/lib.rs:89:13:
assertion `left == right` failed: I gets converted to 1
  left: 0
 right: 1
```

### Write enough code to make it pass

Return `1`, of course. Then widen the window to `&CASES[..2]` and `&CASES[..3]`, and make each pass
with the dumbest code you can come up with. Mine was a pile of `if`s again, and once more it shows a
pattern: we walk over the input and add something up for each symbol.

```rust
pub fn convert_to_arabic(roman: &str) -> u16 {
    let mut total = 0;

    for _ in roman.chars() {
        total += 1;
    }

    total
}
```

`chars()` walks over the characters of a string. That's good enough for `I`, `II` and `III`.

### Write the test first

Widen the window to `&CASES[..4]`, which brings in `IV`:

```text
thread 'tests::converts_roman_numerals_to_arabic_numbers' panicked at src/lib.rs:95:13:
assertion `left == right` failed: IV gets converted to 4
  left: 2
 right: 4
```

### Write enough code to make it pass

Counting characters won't get us any further. But we already have a table that knows every symbol and
its value, ordered from biggest to smallest. We can run our earlier algorithm backwards: for each
symbol, as long as the numeral *starts with* that symbol, add its value and cut the symbol off.

```rust
/// Converts a Roman numeral into an Arabic number.
pub fn convert_to_arabic(mut roman: &str) -> u16 {
    let mut arabic = 0;

    for numeral in &ALL_ROMAN_NUMERALS {
        while let Some(rest) = roman.strip_prefix(numeral.symbol) {
            arabic += numeral.value;
            roman = rest;
        }
    }

    arabic
}
```

- [`strip_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_prefix) returns
  `Some(rest)` when the string starts with the prefix, where `rest` is everything after it. Otherwise
  it returns `None`.
- `while let` keeps looping as long as the pattern matches. So "while the numeral starts with `M`, take
  the `M` off and add 1000".
- `mut roman: &str` means we can point `roman` at a different string slice. `rest` is a view into the
  same text, so cutting off a prefix copies nothing. We just move the start of the view forward.

Swap `&CASES[..4]` for `CASES`, so the test runs every case. All green.

> **Going further:** this could also be written as a recursive function. Try it, and write a benchmark
> if you're curious which version is faster.

The code so far is in [v9](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v9).

## Property-based tests

We've collected a few rules about Roman numerals along the way:

- the same symbol never appears more than three times in a row
- only `I`, `X` and `C` are ever put in front of a bigger symbol to subtract
- if you convert a number to a Roman numeral and back again, you get the number you started with

Every test we've written so far is **example-based**: we picked an input, worked out the answer by
hand and checked the code agrees. Examples are great, but they only cover the cases we thought of.

A **property-based test** works the other way round. You write down a rule that must hold for *every*
input, and the test framework generates lots of inputs and checks the rule against each one. People
often think the random data is the clever part. It isn't. The hard and valuable part is understanding
your domain well enough to state its rules precisely.

Rust's standard library has nothing for this, so we use the [proptest](https://docs.rs/proptest)
crate. We only need it for tests, so it goes into the `[dev-dependencies]` section of `Cargo.toml`:

```toml
[dev-dependencies]
proptest = { workspace = true }
```

(In a standalone project you'd write `cargo add --dev proptest` instead. The book's crates share
their versions through the workspace.)

> **Coming from Go:** proptest plays the role of `testing/quick`, with one big extra: when it finds a
> failing input, it **shrinks** it to a simpler one before reporting it. You'll see that in action
> shortly.

### The round trip

The third rule makes a great first property. It's easy to state, and it checks both of our functions
at once:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ... the example tests from before ...

    proptest! {
        #[test]
        fn converting_to_roman_and_back_gives_the_original_number(arabic: u16) {
            let roman = convert_to_roman(arabic);
            let from_roman = convert_to_arabic(&roman);

            prop_assert_eq!(from_roman, arabic);
        }
    }
}
```

- The `proptest!` macro turns each function inside it into a normal `#[test]`.
- The function's parameters are its inputs. `arabic: u16` means "any `u16` at all". proptest
  generates 256 of them by default and runs the body once for each.
- `prop_assert_eq!` works like `assert_eq!`, but instead of panicking it hands the failure back to
  proptest as a value. proptest copes with a panicking `assert_eq!` as well, but the `prop_` versions
  keep the output tidy while it hunts for a simpler failing input.

```text
running 3 tests
test tests::converts_roman_numerals_to_arabic_numbers ... ok
test tests::converts_arabic_numbers_to_roman_numerals ... ok
test tests::converting_to_roman_and_back_gives_the_original_number ... ok
```

Green straight away. That should make you a little suspicious. You know the rule: never trust a test
you haven't seen fail.

### Watching it fail

Let's break `convert_to_arabic` on purpose. Change `while let` to `if let`, so that each symbol can be
taken off at most once:

```rust
if let Some(rest) = roman.strip_prefix(numeral.symbol) {
```

```text
---- tests::converts_roman_numerals_to_arabic_numbers stdout ----

thread 'tests::converts_roman_numerals_to_arabic_numbers' panicked at src/lib.rs:99:13:
assertion `left == right` failed: II gets converted to 2
  left: 1
 right: 2

---- tests::converting_to_roman_and_back_gives_the_original_number stdout ----
proptest: Saving this and future failures in /…/roman-numerals/proptest-regressions/lib.txt
proptest: If this test was run on a CI system, you may wish to add the following line to your copy of the file. (You may need to create it.)
cc 27ae102f2a28664d58ff6afc4fc429672122eb9b621b596b9bc1c4ac14f1fa1d

thread 'tests::converting_to_roman_and_back_gives_the_original_number' panicked at src/lib.rs:103:5:
Test failed: assertion failed: `(left == right)`
  left: `600`,
 right: `700` at src/lib.rs:109.
minimal failing input: arabic = 700
	successes: 0
	local rejects: 0
	global rejects: 0
```

The example test catches the bug too, of course. Look at what proptest reports, though:

- The first random number that failed was most likely a big one. Rather than show you that, proptest
  **shrank** it: it kept trying smaller numbers and stopped at one that still fails and can't easily
  be made simpler. 700 is `DCC`, and our broken code only counts one `C`.
- "Minimal" means "proptest couldn't simplify it any further", not "the smallest failing number there
  is". Shrinking is a search, and it starts from a random place. Run the test a few times and you'll
  see other numbers, such as 520 or 1962. The same bug shows up in every one of them.
- proptest saved the failing case in `proptest-regressions/lib.txt`. From now on that case is tried
  first, before any random ones, so a bug it found once can't slip past unnoticed later. The file is
  meant to be committed to version control.

Change `if let` back to `while let`, delete the `proptest-regressions` folder, and we're green again.

The code so far is in [v10](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v10).

### A second property

Let's write down the first rule: no symbol appears four times in a row.

```rust
#[test]
fn never_repeats_a_symbol_more_than_three_times(arabic: u16) {
    let roman = convert_to_roman(arabic);

    for symbol in ["I", "V", "X", "L", "C", "D", "M"] {
        let four_in_a_row = symbol.repeat(4);

        prop_assert!(
            !roman.contains(&four_in_a_row),
            "{roman} contains {four_in_a_row}"
        );
    }
}
```

`"M".repeat(4)` builds the string `"MMMM"`, and `contains` checks whether it appears anywhere in the
numeral. This goes inside the same `proptest!` block as the round trip.

```text
---- tests::never_repeats_a_symbol_more_than_three_times stdout ----

thread 'tests::never_repeats_a_symbol_more_than_three_times' panicked at src/lib.rs:103:5:
Test failed: MMMM contains MMMM at src/lib.rs:119.
minimal failing input: arabic = 4000
	successes: 0
	local rejects: 0
	global rejects: 0
```

This time the shrinking lands on exactly 4000 every time, and that number tells us something real.
The largest number you can write without four `M`s in a row is 3999 (`MMMCMXCIX`). Above that, the
standard rules simply run out of symbols. And there's no Roman numeral for 0 either.

So the bug isn't in our algorithm. It's in our choice of type. A `u16` goes all the way up to 65,535,
which means our functions accept tens of thousands of numbers that have no Roman numeral. It also
explains why the round trip passed so happily: `convert_to_roman(5000)` produces `MMMMM`, and
`convert_to_arabic` faithfully turns that back into 5000. Both functions agree on the same nonsense.
Even worse, roughly 15 out of every 16 random `u16`s are above 3999, so most of the round-trip runs
tested numbers we don't care about.

Two example-based tests wouldn't have found this. A property did, simply because we had to write down
which inputs the rule applies to. That's the real strength of property-based testing: it makes you
think hard about your domain.

### Filtering inputs, or generating the right ones

The first fix you might reach for is to skip numbers that are out of range. proptest has
`prop_assume!` for that:

```rust
fn never_repeats_a_symbol_more_than_three_times(arabic: u16) {
    prop_assume!(arabic <= 3999);
    // ...
```

```text
thread 'tests::never_repeats_a_symbol_more_than_three_times' panicked at src/lib.rs:103:5:
Test aborted: Too many global rejects
	successes: 72
	local rejects: 0
	global rejects: 1024
		1024 times at src/lib.rs:114:13: arabic <= 3999
```

proptest threw away 1024 inputs and only managed 72 useful runs before giving up. Filtering is fine
when you only need to skip the odd value. When most inputs are wrong, you're generating the wrong
inputs.

The better fix is to tell proptest exactly which values to generate. Every input in proptest comes
from a **strategy**. `arabic: u16` is shorthand for "use the strategy for any `u16`", and a range is a
strategy too. Use the `in` form to pick one:

```rust
proptest! {
    #[test]
    fn converting_to_roman_and_back_gives_the_original_number(arabic in 1..=3999u16) {
        let roman = convert_to_roman(arabic);
        let from_roman = convert_to_arabic(&roman);

        prop_assert_eq!(from_roman, arabic);
    }

    #[test]
    fn never_repeats_a_symbol_more_than_three_times(arabic in 1..=3999u16) {
        let roman = convert_to_roman(arabic);

        for symbol in ["I", "V", "X", "L", "C", "D", "M"] {
            let four_in_a_row = symbol.repeat(4);

            prop_assert!(
                !roman.contains(&four_in_a_row),
                "{roman} contains {four_in_a_row}"
            );
        }
    }
}
```

`1..=3999u16` generates only numbers that have a Roman numeral, so every single run now checks
something we care about. Both properties pass.

If 256 cases don't feel like enough, you can ask for more by putting
`#![proptest_config(ProptestConfig::with_cases(1000))]` at the top of the `proptest!` block.

The code so far is in [v11](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/roman-numerals/v11).

### Further work

- Write a property for the remaining rule: only `I`, `X` and `C` are ever used to subtract.
- Our tests now only use valid numbers, but `convert_to_roman(5000)` still compiles and returns
  nonsense. How could you make that impossible?
  - `convert_to_roman` could return an `Option<String>` and give back `None` for numbers outside
    1 to 3999.
  - Or you could create a new type, say `struct RomanRange(u16)`, that can only be built from a valid
    number (for instance through `TryFrom<u16>`), and have `convert_to_roman` take that instead.
    Then every function that receives one knows the number is valid, without checking again.

  Which do you prefer, and why?

## Wrapping up

### More practice at taking small steps

Writing code that turns 1984 into `MCMLXXXIV` sounds daunting. We got there without ever making a big
leap: one boring case at a time, with plenty of silly hard-coded answers along the way, and with each
refactoring done while the tests were green. The interesting design, a table of symbols plus a short
loop, wasn't planned up front. It showed up once the code had repeated itself enough for the pattern
to be obvious.

Yes, it's only a kata. But bigger projects work the same way. You look for the thinnest slice that
does something useful, build it, and grow it in small steps. Learning to cut work into slices that
small takes practice, and TDD gives you plenty of it.

### Rust

- `u16` and the other unsigned integer types rule out negative numbers at compile time. Picking a
  type is a design decision, and the tests can show you when you picked the wrong one.
- `match` supports range patterns like `5..`, and the arms are tried in order.
- `const` arrays have their length in their type, so the compiler keeps count for you. A `&[…]` slice
  constant lets you skip the counting.
- `String` grows in place with `push` and `push_str`.
- `strip_prefix` returns an `Option`, and `while let` loops for as long as a pattern keeps matching.
- `#[rustfmt::skip]` keeps hand-formatted tables readable.

### Property-based tests

- They come from the [proptest](https://docs.rs/proptest) crate, added as a dev-dependency.
- You describe a rule that must always hold. proptest generates the inputs, and when the rule breaks it
  shrinks the failing input into something easier to debug.
- Generating the right inputs with a strategy (`1..=3999u16`) beats generating lots of inputs and then
  filtering them out with `prop_assume!`.
- Failures are saved in `proptest-regressions/`. Commit that folder.
- Most of the value comes from the thinking: writing a property forced us to notice that half our
  input type made no sense.
- They're a great addition to example-based tests, not a replacement. The examples document the
  behaviour for humans, and the properties go looking for the cases you didn't think of.
