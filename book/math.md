# Maths

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math)**

Most programming jobs need surprisingly little maths. This chapter is the exception. We're going to
use the trigonometry you may have sworn off after school to draw a clock: not a digital one, but an
analogue one with three hands. Given a time, our code will produce an SVG picture of a clock face
with the hour, minute and second hands pointing the right way.

## The problem

SVG is an image format made of shapes described in XML, which makes it pleasant to generate from code.
This clock:

<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200" viewBox="0 0 300 300">
<circle cx="150" cy="150" r="100" style="fill:#fff;stroke:#000;stroke-width:5px;"/>
<line x1="150" y1="150" x2="89.778" y2="216.883" style="fill:none;stroke:#f00;stroke-width:3px;"/>
<line x1="150" y1="150" x2="212.782" y2="100.418" style="fill:none;stroke:#000;stroke-width:3px;"/>
<line x1="150" y1="150" x2="108.699" y2="121.818" style="fill:none;stroke:#000;stroke-width:3px;"/>
</svg>

looks like this on the inside:

```xml
<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
<svg xmlns="http://www.w3.org/2000/svg"
     width="100%"
     height="100%"
     viewBox="0 0 300 300"
     version="2.0">
  <!-- the bezel -->
  <circle cx="150" cy="150" r="100" style="fill:#fff;stroke:#000;stroke-width:5px;"/>
  <!-- second hand -->
  <line x1="150" y1="150" x2="89.778" y2="216.883" style="fill:none;stroke:#f00;stroke-width:3px;"/>
  <!-- minute hand -->
  <line x1="150" y1="150" x2="212.782" y2="100.418" style="fill:none;stroke:#000;stroke-width:3px;"/>
  <!-- hour hand -->
  <line x1="150" y1="150" x2="108.699" y2="121.818" style="fill:none;stroke:#000;stroke-width:3px;"/>
</svg>
```

A circle, plus three lines. Every line starts at the centre of the circle, `(150, 150)`, and ends
somewhere else. That "somewhere else", the `x2` and `y2` of each line, is what changes with the time.
Working out those two numbers for each hand is the whole problem.

## An acceptance test

Before we start, let's think about how we'll know we're finished.

The tests we've written so far each check one small piece of code. An **acceptance test** checks a
whole feature from the outside, the way a user would see it: "given this time, the clock shows the
hands here". It's usually the first test you write and the last one to turn green. In between, you
write many small unit tests that each drive out one piece the feature needs. When all those pieces
are in place, the acceptance test passes, and you know the feature is done rather than just hoping
it is. This style is called *outside-in* development.

Rust has a natural home for tests like this. Tests in the `tests/` folder are compiled as separate
crates that can only use your library's public API, just like any other user of it. Unit tests stay
next to the code in `src/` and can see private functions too.

To keep the first version small, we'll fix a few things now and maybe make them configurable later:

- every clock has its centre at `(150, 150)`
- the second hand is 90 long, the minute hand 80 and the hour hand 50
- SVG coordinates start at the **top left** corner, and `y` grows *downwards*. This will matter
  later.

We'll also put off deciding *how* to produce the SVG text. Whatever we do, we'll need the coordinates,
so let's start there.

### Write the test first

```sh
cargo new --lib clockface
```

> The crates in this book's repository are named after the chapter and step, so this one is `math-v1`
> and its tests say `use math_v1::…`. In your own project, the crate would simply be called
> `clockface`, and you'd write `use clockface::…`.

Create `tests/acceptance.rs`:

```rust
use math_v1::{Point, Time, second_hand};

#[test]
fn second_hand_at_midnight() {
    let t = Time::new(0, 0, 0);

    let want = Point {
        x: 150.0,
        y: 150.0 - 90.0,
    };
    let got = second_hand(t);

    assert_eq!(got, want);
}
```

At midnight the second hand points straight up. It hasn't moved sideways from the centre, so `x` is
still 150. And because `y` grows downwards in SVG, "90 up from the centre" is `150 - 90`.

What about `Time`? Rust's standard library can tell you the current moment
([`std::time::SystemTime`](https://doc.rust-lang.org/std/time/struct.SystemTime.html)), but it has no
type for a time of day, and no notion of hours or time zones. The [`chrono`](https://docs.rs/chrono)
and [`jiff`](https://docs.rs/jiff) crates fill that gap. A clock face only needs hours, minutes and
seconds, though, so we'll write our own small type instead of pulling in a dependency.

### Try to run the test

```text
error[E0432]: unresolved imports `math_v1::Point`, `math_v1::Time`, `math_v1::second_hand`
 --> tests/acceptance.rs:1:15
  |
1 | use math_v1::{Point, Time, second_hand};
  |               ^^^^^  ^^^^  ^^^^^^^^^^^ no `second_hand` in the root
  |               |      |
  |               |      no `Time` in the root
  |               no `Point` in the root
```

So we need a `Time`, a `Point` for the tip of the hand, and a function that connects them.

### Make it compile, then watch it fail

In `src/lib.rs`:

```rust
/// A time of day, as shown on a clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Time {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

impl Time {
    /// Creates a time from hours, minutes and seconds.
    pub fn new(hours: u32, minutes: u32, seconds: u32) -> Self {
        Time {
            hours,
            minutes,
            seconds,
        }
    }
}

/// A two-dimensional Cartesian coordinate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The tip of the second hand of an analogue clock at time `t`.
pub fn second_hand(t: Time) -> Point {
    Point { x: 0.0, y: 0.0 }
}
```

- `f64` is a 64-bit floating-point number. Coordinates won't be whole numbers once the hands start
  moving, so they need a fractional part. Note the literals: `0.0`, not `0`. Rust never quietly turns
  an integer into a float, not even a literal.
- `Debug` lets `assert_eq!` print the values when they differ, and `PartialEq` gives us `==`.
- `Clone` and `Copy` make these small structs behave like numbers: passing one to a function copies
  it, so we don't have to think about borrowing them.

```text
---- second_hand_at_midnight stdout ----

thread 'second_hand_at_midnight' panicked at tests/acceptance.rs:10:5:
assertion `left == right` failed
  left: Point { x: 0.0, y: 0.0 }
 right: Point { x: 150.0, y: 60.0 }
```

### Write enough code to make it pass

```rust
pub fn second_hand(_t: Time) -> Point {
    Point { x: 150.0, y: 60.0 }
}
```

Green.

### Refactor

There's hardly any code to refactor.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v1).

## More test cases

A clock that always shows midnight isn't much use. Let's try half a minute past.

### Write the test first

```rust
#[test]
fn second_hand_at_30_seconds() {
    let t = Time::new(0, 0, 30);

    let want = Point {
        x: 150.0,
        y: 150.0 + 90.0,
    };
    let got = second_hand(t);

    assert_eq!(got, want);
}
```

The hand now points straight down, so this time we *add* its length to `y`.

### Try to run the test

```text
---- second_hand_at_30_seconds stdout ----

thread 'second_hand_at_30_seconds' panicked at tests/acceptance.rs:26:5:
assertion `left == right` failed
  left: Point { x: 150.0, y: 60.0 }
 right: Point { x: 150.0, y: 240.0 }
```

It compiles and it fails. But how do we make it pass without another hard-coded answer? Time to
think.

## A little trigonometry

The second hand goes round once a minute, through 60 positions. At 0 seconds it points at the 12, at
30 seconds at the 6. At 37 seconds it has gone 37/60 of the way round. So the angle is easy. What we
really need, though, are the `x` and `y` of the hand's tip.

Picture a circle with a radius of 1 around the point `(0, 0)`. Mathematicians call it the **unit
circle**. Draw a line from the centre to any point on the circle. Together with the axes, that line
forms a right-angled triangle whose longest side is 1. Trigonometry tells us the other two sides: if
the line makes an angle `a` with the x axis, the point is at `(cos a, sin a)`.

Our clock measures angles differently. It starts at 12 o'clock, which is the y axis, and goes round
clockwise. Measured that way, the two functions swap places, and the point is at `(sin a, cos a)`:

```text
               y
               ▲     . (sin a, cos a)
               │    /
               │ a /
               │  /
               │ /
               │/
  ─────────────┼─────────────▶ x
               │
```

One more detail. Rust's [`f64::sin`](https://doc.rust-lang.org/std/primitive.f64.html#method.sin) and
`f64::cos` take their angle in **radians**, not degrees. In radians, a full turn is 2π instead of
360°, so half a turn is π. You'll find π as
[`std::f64::consts::PI`](https://doc.rust-lang.org/std/f64/consts/constant.PI.html).

That's enough theory. We know how to get from a time to an angle, and from an angle to a point. Let's
write the code one step at a time.

## Seconds in radians

### Write the test first

We don't want the failing acceptance test to distract us while we work on the pieces underneath it.
Mark it as ignored:

```rust
#[test]
#[ignore = "work in progress: needs the maths for the second hand"]
fn second_hand_at_30_seconds() {
```

```text
test second_hand_at_30_seconds ... ignored, work in progress: needs the maths for the second hand
```

Ignored tests show up in every test run with their reason, so you can't forget about them.
`cargo test -- --ignored` runs only the ignored ones, whenever you want to check on them.

> **Coming from Go:** this replaces commenting out a test you'll come back to.

The first piece is the angle of the second hand. That's an internal detail of our library, and it
might never become public, so we test it with a unit test at the bottom of `src/lib.rs`, where tests
can see private functions:

```rust
use std::f64::consts::PI;

// ...

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_seconds_to_radians() {
        let thirty_seconds = Time::new(0, 0, 30);
        let want = PI;
        let got = seconds_in_radians(thirty_seconds);

        assert_eq!(got, want);
    }
}
```

Thirty seconds is half a turn, and half a turn is π radians.

### Try to run the test

```text
error[E0425]: cannot find function `seconds_in_radians` in this scope
  --> src/lib.rs:45:19
   |
45 |         let got = seconds_in_radians(thirty_seconds);
   |                   ^^^^^^^^^^^^^^^^^^ not found in this scope
```

### Make it compile, then watch it fail

```rust
fn seconds_in_radians(t: Time) -> f64 {
    0.0
}
```

```text
warning: function `seconds_in_radians` is never used
  --> src/lib.rs:50:4
   |
50 | fn seconds_in_radians(t: Time) -> f64 {
   |    ^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

---- tests::converts_seconds_to_radians stdout ----

thread 'tests::converts_seconds_to_radians' panicked at src/lib.rs:47:9:
assertion `left == right` failed
  left: 0.0
 right: 3.141592653589793
```

The test fails as expected. But look at the warning too: the compiler says our function is never
used. It's right. Only the tests call it, and tests don't count, because they aren't part of the
library you'd ship. `second_hand` will use it soon. Until then, we tell the compiler we know:

```rust
// Only the tests use this so far. `second_hand` will use it soon.
#[allow(dead_code)]
fn seconds_in_radians(t: Time) -> f64 {
```

### Write enough code to make it pass

```rust
fn seconds_in_radians(_t: Time) -> f64 {
    PI
}
```

### More test cases

Let's turn the test into a table with a few more cases:

```rust
#[test]
fn converts_seconds_to_radians() {
    let cases = [
        (Time::new(0, 0, 30), PI),
        (Time::new(0, 0, 0), 0.0),
        (Time::new(0, 0, 45), (PI / 2.0) * 3.0),
        (Time::new(0, 0, 7), (PI / 30.0) * 7.0),
    ];

    for (time, want) in cases {
        let got = seconds_in_radians(time);

        assert_eq!(got, want, "at {time:?}");
    }
}
```

Formatting `time` with `{time:?}` uses its `Debug` output, so a failure tells us which time broke.

```text
thread 'tests::converts_seconds_to_radians' panicked at src/lib.rs:59:13:
assertion `left == right` failed: at Time { hours: 0, minutes: 0, seconds: 0 }
  left: 3.141592653589793
 right: 0.0
```

Now for the real thing. One full turn is 2π radians, and it takes 60 seconds, so each second is worth
2π/60, or π/30, radians:

```rust
fn seconds_in_radians(t: Time) -> f64 {
    f64::from(t.seconds) * (PI / 30.0)
}
```

`t.seconds` is a `u32`, and Rust won't multiply a `u32` by an `f64`. `f64::from` converts it first.
`From` is only implemented where the conversion can never lose information, and every `u32` fits
exactly in an `f64`, so this one always works.

The tests pass.

### Floats are fickle

Before we move on, try writing the same formula in a different order. π divided by (30 divided by
the seconds) is mathematically the same thing:

```rust
fn seconds_in_radians(t: Time) -> f64 {
    PI / (30.0 / f64::from(t.seconds))
}
```

```text
thread 'tests::converts_seconds_to_radians' panicked at src/lib.rs:59:13:
assertion `left == right` failed: at Time { hours: 0, minutes: 0, seconds: 7 }
  left: 0.7330382858376184
 right: 0.7330382858376183
```

Wrong by one in the 16th decimal place! A floating-point number stores a fixed number of binary
digits. Most decimal fractions, and π of course, can't be stored exactly, so every operation rounds
its result to the nearest value that *can* be stored. Do the same maths in a different order, and the
roundings add up differently.

Did you notice that this version didn't trip over 0 seconds? `30.0 / 0.0` is infinity, and π divided
by infinity is 0. Floats never panic when you divide by zero: you get infinity, or `NaN` ("not a
number") for `0.0 / 0.0`. Integers are different. Dividing an integer by zero panics at runtime, and
if the compiler can see it coming, it refuses to build:

```text
error: this operation will panic at runtime
 --> src/main.rs:4:20
  |
4 |     println!("{}", 10 / 0);
  |                    ^^^^^^ attempt to divide `10_i32` by zero
```

Our multiplication happens to round the same way as the expected values in the tests. That's luck,
and we shouldn't rely on it. We'll need a better way to compare floats very soon. For now, change the
formula back to the multiplication.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v2).

## A point on the unit circle

Next we turn the angle into a point. Let's stick to the unit circle for now, with a radius of 1.
That keeps the maths simple. Scaling up to the real hand length can come later.

### Write the test first

```rust
#[test]
fn second_hand_point_on_the_unit_circle() {
    let cases = [(Time::new(0, 0, 30), Point { x: 0.0, y: -1.0 })];

    for (time, want) in cases {
        let got = second_hand_point(time);

        assert_eq!(got, want, "at {time:?}");
    }
}
```

At 30 seconds the hand points straight down. On the unit circle, with `y` pointing *up* the way
mathematicians draw it, that's `(0, -1)`.

### Try to run the test

By now you know the drill: the compiler can't find `second_hand_point`.

### Make it compile, then watch it fail

Return `Point { x: 0.0, y: 0.0 }` (plus another `#[allow(dead_code)]`) and watch it fail.

### Write enough code to make it pass

Return `Point { x: 0.0, y: -1.0 }`.

### More test cases

```rust
let cases = [
    (Time::new(0, 0, 30), Point { x: 0.0, y: -1.0 }),
    (Time::new(0, 0, 45), Point { x: -1.0, y: 0.0 }),
];
```

At 45 seconds the hand points to the 9, which is left of the centre. Now the hard-coded point is no
good, and we need the formula from earlier: `x` is the sine of the angle and `y` is the cosine.

```rust
fn second_hand_point(t: Time) -> Point {
    let angle = seconds_in_radians(t);

    Point {
        x: angle.sin(),
        y: angle.cos(),
    }
}
```

```text
thread 'tests::second_hand_point_on_the_unit_circle' panicked at src/lib.rs:81:13:
assertion `left == right` failed: at Time { hours: 0, minutes: 0, seconds: 30 }
  left: Point { x: 1.2246467991473532e-16, y: -1.0 }
 right: Point { x: 0.0, y: -1.0 }
```

There they are again. `1.2246467991473532e-16` means 1.22 × 10⁻¹⁶, or 0.000000000000000122. `PI` is
the closest `f64` to π, but it isn't π itself, so `PI.sin()` comes out as a tiny number instead of
exactly zero.

We could hunt for a more precise representation. But we're drawing a clock, not landing on the moon,
and a hand that's off by a tiny fraction of a pixel will look just fine. So we'll compare our
floats with a little tolerance:

```rust
#[test]
fn second_hand_point_on_the_unit_circle() {
    let cases = [
        (Time::new(0, 0, 30), Point { x: 0.0, y: -1.0 }),
        (Time::new(0, 0, 45), Point { x: -1.0, y: 0.0 }),
    ];

    for (time, want) in cases {
        let got = second_hand_point(time);

        assert!(
            roughly_equal_point(got, want),
            "at {time:?}, wanted {want:?}, but got {got:?}"
        );
    }
}

const EQUALITY_THRESHOLD: f64 = 1e-7;

fn roughly_equal_float(a: f64, b: f64) -> bool {
    (a - b).abs() < EQUALITY_THRESHOLD
}

fn roughly_equal_point(a: Point, b: Point) -> bool {
    roughly_equal_float(a.x, b.x) && roughly_equal_float(a.y, b.y)
}
```

Two floats count as equal when they're less than 0.0000001 apart, and two points count as equal when
both of their coordinates are. The tests are green.

These helpers return a `bool`, and the `assert!` stays in the test. So unlike the helpers in
earlier chapters, they don't need `#[track_caller]`: a failure is already reported at the right line.
`assert!` takes a condition plus a message, and the message tells us the time and both points.

### Refactor

I'm happy with this.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v3).

## Scale, flip and translate

Now we can get back to the acceptance test. Remove the `#[ignore]` line and run it:

```text
---- second_hand_at_30_seconds stdout ----

thread 'second_hand_at_30_seconds' panicked at tests/acceptance.rs:26:5:
assertion `left == right` failed
  left: Point { x: 150.0, y: 60.0 }
 right: Point { x: 150.0, y: 240.0 }
```

### Write enough code to make it pass

Getting from a point on the unit circle to a point in our SVG takes three steps:

1. **Scale** it up by the length of the hand: multiply both coordinates by 90.
2. **Flip** it over the x axis, because SVG's `y` grows downwards while the unit circle's grows
   upwards.
3. **Translate** it, which means moving it so that it starts at the centre of the clock, `(150, 150)`,
   instead of at `(0, 0)`.

```rust
/// The tip of the second hand of an analogue clock at time `t`, in SVG coordinates.
pub fn second_hand(t: Time) -> Point {
    let p = second_hand_point(t);
    let p = Point {
        x: p.x * 90.0,
        y: p.y * 90.0,
    }; // scale
    let p = Point { x: p.x, y: -p.y }; // flip
    Point {
        x: p.x + 150.0,
        y: p.y + 150.0,
    } // translate
}
```

Each step shadows `p` with a new point, so the code reads from top to bottom like the list above.
Translating has to come last: try moving it up and watch the test fail.

Both acceptance tests pass. And now that `second_hand` calls them, the `#[allow(dead_code)]` lines
can go.

### Refactor

Let's give those magic numbers names:

```rust
const SECOND_HAND_LENGTH: f64 = 90.0;
const CLOCK_CENTRE_X: f64 = 150.0;
const CLOCK_CENTRE_Y: f64 = 150.0;

/// The tip of the second hand of an analogue clock at time `t`, in SVG coordinates.
pub fn second_hand(t: Time) -> Point {
    let p = second_hand_point(t);
    let p = Point {
        x: p.x * SECOND_HAND_LENGTH,
        y: p.y * SECOND_HAND_LENGTH,
    }; // scale
    let p = Point { x: p.x, y: -p.y }; // flip
    Point {
        x: p.x + CLOCK_CENTRE_X,
        y: p.y + CLOCK_CENTRE_Y,
    } // translate
}
```

The code so far is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v4).

## Drawing the clock

We have a working second hand, so let's draw it! There's no point in keeping working software to
ourselves.

A crate can contain a library and a program at the same time. Add `src/main.rs` next to `src/lib.rs`,
and `cargo run` will build and run it. The program uses the library just like the acceptance tests do:

```rust
//! Writes an SVG of a clock showing the current time (UTC) to standard output.

use std::io::{self, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use math_v5::{Point, Time, second_hand};

fn main() -> io::Result<()> {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the system clock is set to a date after 1970");
    let t = time_of_day(since_epoch);
    let sh = second_hand(t);

    let mut out = io::stdout().lock();
    out.write_all(SVG_START.as_bytes())?;
    out.write_all(BEZEL.as_bytes())?;
    out.write_all(second_hand_tag(sh).as_bytes())?;
    out.write_all(SVG_END.as_bytes())
}

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// Turns the time since the Unix epoch into a time of day, in UTC.
fn time_of_day(since_epoch: Duration) -> Time {
    let seconds_today = since_epoch.as_secs() % SECONDS_PER_DAY;
    let seconds_today =
        u32::try_from(seconds_today).expect("a day has fewer seconds than fit in a u32");

    Time::new(
        seconds_today / 3600,
        seconds_today / 60 % 60,
        seconds_today % 60,
    )
}

fn second_hand_tag(p: Point) -> String {
    format!(
        r#"<line x1="150" y1="150" x2="{}" y2="{}" style="fill:none;stroke:#f00;stroke-width:3px;"/>"#,
        p.x, p.y
    )
}

const SVG_START: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
<svg xmlns="http://www.w3.org/2000/svg"
     width="100%"
     height="100%"
     viewBox="0 0 300 300"
     version="2.0">"#;

const BEZEL: &str =
    r#"<circle cx="150" cy="150" r="100" style="fill:#fff;stroke:#000;stroke-width:5px;"/>"#;

const SVG_END: &str = "</svg>";
```

There's a lot going on, so let's go through it:

- `SystemTime::now().duration_since(UNIX_EPOCH)` gives us the time since 1 January 1970 as a
  `Duration`. It returns a `Result`, because the clock could be set to a date before 1970. That's not
  something we can do anything useful about, so we `expect` it: the program stops with our message.
  `expect` is fine in `main`, where we decide how the program reacts, but not in library code.
- `time_of_day` throws away whole days with `%` and splits the rest into hours, minutes and seconds.
  That gives us UTC. The local time zone would need one of the crates mentioned earlier.
  `u32::try_from` converts the `u64` from `as_secs` and would complain if the number didn't fit. Fewer
  than 86,400 seconds always fit, which is what the `expect` message says.
- `r#"…"#` is a **raw string**. Backslashes and quotes inside it are taken literally, which is handy
  for XML full of `"`.
- `io::stdout().lock()` gives us a handle to standard output, which implements
  [`io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html). `write_all` writes bytes to it,
  and `?` passes any error on to `main`'s `io::Result`.

`time_of_day` is easy to get wrong, so it gets a test of its own, in `main.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_out_the_time_of_day_in_utc() {
        // a billion seconds after the epoch: 2001-09-09 01:46:40 UTC
        let got = time_of_day(Duration::from_secs(1_000_000_000));

        assert_eq!(got, Time::new(1, 46, 40));
    }
}
```

Run the program and save what it prints:

```sh
cargo run > clock.svg
```

Open `clock.svg` in a browser, and you'll see a clock face with a single red hand.

The code so far is in [v5](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v5).

### Refactor

That works, but it doesn't sit right with me:

1. `second_hand` is all about SVG coordinates, yet it doesn't produce any SVG...
2. ...while the code that does produce SVG, in `main.rs`, isn't tested at all.

How could we test the SVG? We could check that the output contains a string like
`<line x1="150" y1="150" x2="150" y2="60"`. But that test would pass for output that isn't valid SVG
at all, and fail if we added a harmless extra space between two attributes. It's too lenient and too
strict at the same time, because it treats a structured document as a bag of characters.

SVG is XML. So let's test it *as* XML: parse it, and then check the parsed elements.

## Parsing XML

Rust's standard library doesn't parse XML. We'll use [quick-xml](https://docs.rs/quick-xml) together
with [serde](https://serde.rs), the standard Rust framework for turning data formats into structs and
back. Both are only needed by the tests:

```toml
[dev-dependencies]
quick-xml = { workspace = true }
serde = { workspace = true }
```

(In your own project: `cargo add --dev quick-xml --features serialize` and
`cargo add --dev serde --features derive`.)

### Write the test first

We describe the parts of the SVG we care about as Rust structs, and serde fills them in for us:

```rust
use math_v6::{Time, svg_writer};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Svg {
    #[serde(rename = "line", default)]
    lines: Vec<Line>,
}

#[derive(Debug, Deserialize)]
struct Line {
    #[serde(rename = "@x1")]
    x1: String,
    #[serde(rename = "@y1")]
    y1: String,
    #[serde(rename = "@x2")]
    x2: String,
    #[serde(rename = "@y2")]
    y2: String,
}

#[test]
fn svg_writer_at_midnight() {
    let t = Time::new(0, 0, 0);
    let mut buffer = Vec::new();

    svg_writer(&mut buffer, t).unwrap();

    let svg: Svg = quick_xml::de::from_reader(buffer.as_slice()).unwrap();
    let (x2, y2) = ("150", "60");

    assert!(
        svg.lines.iter().any(|line| line.x2 == x2 && line.y2 == y2),
        "expected to find the second hand with x2 of {x2} and y2 of {y2}, in the SVG lines {:?}",
        svg.lines
    );
}
```

- `#[derive(Deserialize)]` generates the code that fills a struct from parsed data. serde works with
  JSON, YAML, TOML and many more formats; quick-xml is the part that knows about XML.
- quick-xml maps child elements to fields by name. There are several `<line>` elements, so we collect
  them into a `Vec` and rename the field to match the element. `default` means "an empty `Vec` if
  there are none".
- XML attributes are marked with an `@` in front of their name.
- Anything we don't describe, like the `<circle>`, the `style` attributes or the `<!DOCTYPE>`, is
  skipped. Our structs only say what the test is interested in.
- `Vec<u8>` implements `io::Write`, so it works as an in-memory buffer to write the SVG into.
- `svg.lines.iter().any(…)` is true if at least one line matches the closure, a small anonymous
  function written as `|line| …`.
- `unwrap` is fine in a test: if writing or parsing fails, the test should fail.

### Try to run the test

```text
error[E0432]: unresolved import `math_v5::svg_writer`
 --> tests/acceptance.rs:1:21
  |
1 | use math_v5::{Time, svg_writer};
  |                     ^^^^^^^^^^ no `svg_writer` in the root
```

### Write enough code to make it pass

We move the SVG code from `main.rs` into the library. The second hand's scale, flip and translate move
with it, into a private function that writes the `<line>` tag:

```rust
use std::f64::consts::PI;
use std::io::{self, Write};

// ... Time, Point and the constants as before ...

/// Writes an SVG of an analogue clock showing the time `t` to `w`.
pub fn svg_writer(w: &mut impl Write, t: Time) -> io::Result<()> {
    w.write_all(SVG_START.as_bytes())?;
    w.write_all(BEZEL.as_bytes())?;
    second_hand(w, t)?;
    w.write_all(SVG_END.as_bytes())
}

fn second_hand(w: &mut impl Write, t: Time) -> io::Result<()> {
    let p = second_hand_point(t);
    let p = Point {
        x: p.x * SECOND_HAND_LENGTH,
        y: p.y * SECOND_HAND_LENGTH,
    }; // scale
    let p = Point { x: p.x, y: -p.y }; // flip
    let p = Point {
        x: p.x + CLOCK_CENTRE_X,
        y: p.y + CLOCK_CENTRE_Y,
    }; // translate

    write!(
        w,
        r#"<line x1="150" y1="150" x2="{}" y2="{}" style="fill:none;stroke:#f00;stroke-width:3px;"/>"#,
        p.x, p.y
    )
}

// ... SVG_START, BEZEL and SVG_END, moved here from main.rs ...
```

`svg_writer` takes `&mut impl Write`, so it can write into anything that accepts bytes: standard
output in our program, a `Vec<u8>` in our tests, or a file or a network connection one day. That's the
same dependency injection you saw in the Dependency Injection chapter. `write!` works on any
`io::Write` and returns an `io::Result`, which we pass on.

```text
warning: fields `x1` and `y1` are never read
  --> tests/acceptance.rs:13:5
   |
11 | struct Line {
   |        ---- fields in this struct
12 |     #[serde(rename = "@x1")]
13 |     x1: String,
   |     ^^
14 |     #[serde(rename = "@y1")]
15 |     y1: String,
   |     ^^
   |
   = note: `Line` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis

running 1 test
test svg_writer_at_midnight ... ok
```

The test passes, and the compiler has a point to make: we never look at `x1` and `y1`. Our test
would be happy with a hand that starts in the wrong place. Keep that in mind.

### Refactor

Rust prints an `f64` with as many digits as it needs to be exact. At 7 seconds the tip of the hand is
at `x2="210.22175457229724"`, which is a little silly for a picture. Let's settle on three decimal
places with the `{:.3}` format:

```rust
write!(
    w,
    r#"<line x1="150" y1="150" x2="{:.3}" y2="{:.3}" style="fill:none;stroke:#f00;stroke-width:3px;"/>"#,
    p.x, p.y
)
```

That's a refactoring: the SVG means exactly the same thing as before. But:

```text
thread 'svg_writer_at_midnight' panicked at tests/acceptance.rs:32:5:
expected to find the second hand with x2 of 150 and y2 of 60, in the SVG lines [Line { x1: "150", y1: "150", x2: "150.000", y2: "60.000" }]
```

`"150.000"` isn't the same text as `"150"`, even though it's the same number. We're still comparing
characters, just in smaller pieces. Coordinates are numbers, so let's parse them as numbers, and
compare the whole line while we're at it:

```rust
use math_v6::{Time, svg_writer};
use serde::Deserialize;

/// The parts of an SVG document that our tests care about.
#[derive(Debug, Deserialize)]
struct Svg {
    #[serde(rename = "line", default)]
    lines: Vec<Line>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Line {
    #[serde(rename = "@x1")]
    x1: f64,
    #[serde(rename = "@y1")]
    y1: f64,
    #[serde(rename = "@x2")]
    x2: f64,
    #[serde(rename = "@y2")]
    y2: f64,
}

#[test]
fn draws_the_second_hand() {
    assert_draws_line(Time::new(0, 0, 0), line(150.0, 150.0, 150.0, 60.0));
    assert_draws_line(Time::new(0, 0, 30), line(150.0, 150.0, 150.0, 240.0));
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> Line {
    Line { x1, y1, x2, y2 }
}

#[track_caller]
fn assert_draws_line(time: Time, want: Line) {
    let svg = render(time);

    assert!(
        svg.lines.contains(&want),
        "at {time:?}, expected to find the line {want:?} in the SVG lines {:?}",
        svg.lines
    );
}

fn render(time: Time) -> Svg {
    let mut buffer = Vec::new();
    svg_writer(&mut buffer, time).expect("writing to a Vec<u8> never fails");

    quick_xml::de::from_reader(buffer.as_slice()).expect("the clock should be valid XML")
}
```

- The attributes are `f64`s now. serde parses `"150.000"` and `"150"` into the same number, so the
  number of decimal places no longer matters to the test.
- With `PartialEq` on `Line`, `Vec::contains` can look for an exact match, and all four coordinates
  get checked.
- `render` hides the buffer and parsing boilerplate.
- `assert_draws_line` is marked `#[track_caller]`, so when it fails, Rust reports the line in
  `draws_the_second_hand` that called it. Each call is one case, and the line number tells us which.
- `line(…)` is a tiny constructor to keep the cases short.

Comparing floats exactly is fine here, because the SVG contains numbers rounded to three decimals,
and `150.000` parses to exactly `150.0`.

Now `main.rs` gets much shorter:

```rust
use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use math_v6::{Time, svg_writer};

fn main() -> io::Result<()> {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the system clock is set to a date after 1970");

    svg_writer(&mut io::stdout().lock(), time_of_day(since_epoch))
}
```

The old `second_hand(t) -> Point` function and its acceptance tests are gone. Their job is now done
by `svg_writer` and a better acceptance test. Now *that's* an acceptance test: it checks what the
user actually gets, a valid SVG with a line in the right place, without caring how we produce it.

The code so far is in [v6](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v6).

## The minute hand

### Write the test first

```rust
#[test]
fn draws_the_minute_hand() {
    assert_draws_line(Time::new(0, 0, 0), line(150.0, 150.0, 150.0, 70.0));
}
```

### Try to run the test

```text
thread 'draws_the_minute_hand' panicked at tests/acceptance.rs:53:5:
at Time { hours: 0, minutes: 0, seconds: 0 }, expected to find the line Line { x1: 150.0, y1: 150.0, x2: 150.0, y2: 70.0 } in the SVG lines [Line { x1: 150.0, y1: 150.0, x2: 150.0, y2: 60.0 }]
```

Only the second hand is there. We'll build the minute hand the same way as the second hand, piece by
piece with unit tests, so let's mark this one `#[ignore]` until we're ready.

### Write the test first

```rust
#[test]
fn converts_minutes_to_radians() {
    let cases = [(Time::new(0, 30, 0), PI)];

    for (time, want) in cases {
        let got = minutes_in_radians(time);

        assert_eq!(got, want, "at {time:?}");
    }
}
```

### Try to run the test

The compiler can't find `minutes_in_radians`.

### Make it compile, then watch it fail

```rust
fn minutes_in_radians(_t: Time) -> f64 {
    PI
}
```

That's even enough to pass.

### More test cases

Now for some real work. The minute hand could jump from one minute to the next, but real clocks don't
work like that. The hand creeps forward a tiny bit every second. How tiny? There are 60 seconds in a
minute, and 30 minutes in half a turn (π radians), so there are 30 × 60 seconds in half a turn. At 7
seconds past the hour, the minute hand should be at 7 × (π / (30 × 60)) radians:

```rust
let cases = [
    (Time::new(0, 30, 0), PI),
    (Time::new(0, 0, 7), 7.0 * (PI / (30.0 * 60.0))),
];
```

```text
thread 'tests::converts_minutes_to_radians' panicked at src/lib.rs:152:13:
assertion `left == right` failed: at Time { hours: 0, minutes: 0, seconds: 7 }
  left: 3.141592653589793
 right: 0.012217304763960306
```

### Write enough code to make it pass

We don't need to work this out from scratch. For every second, the minute hand moves 1/60 of the
angle the second hand moves, and `seconds_in_radians` already knows that angle. On top of that comes
the movement for the whole minutes, which works just like the seconds:

```rust
fn minutes_in_radians(t: Time) -> f64 {
    seconds_in_radians(t) / 60.0 + f64::from(t.minutes) * (PI / 30.0)
}
```

```text
thread 'tests::converts_minutes_to_radians' panicked at src/lib.rs:151:13:
assertion `left == right` failed: at Time { hours: 0, minutes: 0, seconds: 7 }
  left: 0.012217304763960305
 right: 0.012217304763960306
```

The floats again. Our luck from earlier has run out. We already know the cure: compare with
`roughly_equal_float`. And if one radians test needs a tolerance, they all should, so let's switch all
of them over:

```rust
for (time, want) in cases {
    let got = minutes_in_radians(time);

    assert!(
        roughly_equal_float(got, want),
        "at {time:?}, wanted {want} radians, but got {got}"
    );
}
```

Green. Should we add more cases? I'm confident about how this function works now, and more cases
wouldn't teach me anything new, so I'm moving on. A good time to stop adding tests is when they stop
feeling necessary and start feeling dull.

### Write the test first

The point on the unit circle:

```rust
#[test]
fn minute_hand_point_on_the_unit_circle() {
    let cases = [
        (Time::new(0, 30, 0), Point { x: 0.0, y: -1.0 }),
        (Time::new(0, 45, 0), Point { x: -1.0, y: 0.0 }),
    ];

    for (time, want) in cases {
        let got = minute_hand_point(time);

        assert!(
            roughly_equal_point(got, want),
            "at {time:?}, wanted {want:?}, but got {got:?}"
        );
    }
}
```

### Write enough code to make it pass

After the usual compiler error, a quick copy of `second_hand_point` does the job:

```rust
fn minute_hand_point(t: Time) -> Point {
    let angle = minutes_in_radians(t);

    Point {
        x: angle.sin(),
        y: angle.cos(),
    }
}
```

### Refactor

We just copied a function, which is a sure sign of duplication. The part that turns an angle into a
point deserves a name:

```rust
fn second_hand_point(t: Time) -> Point {
    angle_to_point(seconds_in_radians(t))
}

fn minutes_in_radians(t: Time) -> f64 {
    seconds_in_radians(t) / 60.0 + f64::from(t.minutes) * (PI / 30.0)
}

// Only the tests use this so far. The minute hand will use it soon.
#[allow(dead_code)]
fn minute_hand_point(t: Time) -> Point {
    angle_to_point(minutes_in_radians(t))
}

fn angle_to_point(angle: f64) -> Point {
    Point {
        x: angle.sin(),
        y: angle.cos(),
    }
}
```

The code so far is in [v7](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v7).

## Drawing the minute hand

Remove the `#[ignore]` from `draws_the_minute_hand`. To make it pass, we add a `minute_hand` function
that's a copy of `second_hand` with a different point, length and colour, and call it from
`svg_writer`:

```rust
const MINUTE_HAND_LENGTH: f64 = 80.0;

pub fn svg_writer(w: &mut impl Write, t: Time) -> io::Result<()> {
    w.write_all(SVG_START.as_bytes())?;
    w.write_all(BEZEL.as_bytes())?;
    second_hand(w, t)?;
    minute_hand(w, t)?;
    w.write_all(SVG_END.as_bytes())
}
```

The acceptance tests pass, and `minute_hand_point` no longer needs its `#[allow(dead_code)]`.
`cargo run > clock.svg` now draws two hands.

### Refactor

Another copy, another chance to tidy up. Scale, flip and translate are the same for every hand, so
they move into one function:

```rust
fn second_hand(w: &mut impl Write, t: Time) -> io::Result<()> {
    let p = make_hand(second_hand_point(t), SECOND_HAND_LENGTH);
    write!(
        w,
        r#"<line x1="150" y1="150" x2="{:.3}" y2="{:.3}" style="fill:none;stroke:#f00;stroke-width:3px;"/>"#,
        p.x, p.y
    )
}

fn minute_hand(w: &mut impl Write, t: Time) -> io::Result<()> {
    let p = make_hand(minute_hand_point(t), MINUTE_HAND_LENGTH);
    write!(
        w,
        r#"<line x1="150" y1="150" x2="{:.3}" y2="{:.3}" style="fill:none;stroke:#000;stroke-width:3px;"/>"#,
        p.x, p.y
    )
}

/// Scales a unit vector to the length of a hand, flips it because SVG's y axis points down,
/// and moves it to the centre of the clock.
fn make_hand(p: Point, length: f64) -> Point {
    let p = Point {
        x: p.x * length,
        y: p.y * length,
    };
    let p = Point { x: p.x, y: -p.y };
    Point {
        x: p.x + CLOCK_CENTRE_X,
        y: p.y + CLOCK_CENTRE_Y,
    }
}
```

The code so far is in [v8](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v8).

## The hour hand

### Write the test first

At 6 o'clock the hour hand points straight down, 50 below the centre:

```rust
#[test]
fn draws_the_hour_hand() {
    assert_draws_line(Time::new(6, 0, 0), line(150.0, 150.0, 150.0, 200.0));
}
```

### Try to run the test

```text
thread 'draws_the_hour_hand' panicked at tests/acceptance.rs:36:5:
at Time { hours: 6, minutes: 0, seconds: 0 }, expected to find the line Line { x1: 150.0, y1: 150.0, x2: 150.0, y2: 200.0 } in the SVG lines [Line { x1: 150.0, y1: 150.0, x2: 150.0, y2: 60.0 }, Line { x1: 150.0, y1: 150.0, x2: 150.0, y2: 70.0 }]
```

Into `#[ignore]` it goes, while we work on the maths underneath.

### Write the test first

```rust
#[test]
fn converts_hours_to_radians() {
    let cases = [(Time::new(6, 0, 0), PI)];

    for (time, want) in cases {
        let got = hours_in_radians(time);

        assert!(
            roughly_equal_float(got, want),
            "at {time:?}, wanted {want} radians, but got {got}"
        );
    }
}
```

### Make it compile, then watch it fail

After the compiler has told us `hours_in_radians` is missing:

```rust
// Only the tests use this so far. The hour hand will use it soon.
#[allow(dead_code)]
fn hours_in_radians(_t: Time) -> f64 {
    PI
}
```

This passes, of course.

### More test cases

```rust
(Time::new(0, 0, 0), 0.0),
```

```text
thread 'tests::converts_hours_to_radians' panicked at src/lib.rs:207:13:
at Time { hours: 0, minutes: 0, seconds: 0 }, wanted 0 radians, but got 3.141592653589793
```

### Write enough code to make it pass

Half a turn takes six hours:

```rust
fn hours_in_radians(t: Time) -> f64 {
    f64::from(t.hours) * (PI / 6.0)
}
```

### More test cases

```rust
(Time::new(21, 0, 0), PI * 1.5),
```

```text
thread 'tests::converts_hours_to_radians' panicked at src/lib.rs:206:13:
at Time { hours: 21, minutes: 0, seconds: 0 }, wanted 4.71238898038469 radians, but got 10.995574287564276
```

### Write enough code to make it pass

Our `Time` counts 24 hours, but a clock face only has 12. 21:00 is 9 o'clock on the clock. The
remainder operator `%` gives us the hour on the clock face:

```rust
fn hours_in_radians(t: Time) -> f64 {
    f64::from(t.hours % 12) * (PI / 6.0)
}
```

### More test cases

Like the minute hand, the hour hand should move a little with every minute and every second:

```rust
(Time::new(0, 1, 30), PI / ((6.0 * 60.0 * 60.0) / 90.0)),
```

Six hours make half a turn, which is 6 × 60 × 60 seconds, and 0:01:30 is 90 seconds in.

```text
thread 'tests::converts_hours_to_radians' panicked at src/lib.rs:206:13:
at Time { hours: 0, minutes: 1, seconds: 30 }, wanted 0.01308996938995747 radians, but got 0
```

### Write enough code to make it pass

Once again we can build on what we have. `minutes_in_radians` already includes the seconds. In the
time the minute hand goes round once, the hour hand goes round only 1/12 of the way:

```rust
fn hours_in_radians(t: Time) -> f64 {
    minutes_in_radians(t) / 12.0 + f64::from(t.hours % 12) * (PI / 6.0)
}
```

Green, thanks to the tolerance in `roughly_equal_float`.

The code so far is in [v9](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v9).

## The hour hand's point

### Write the test first

This time I'm going to write two cases at once:

```rust
#[test]
fn hour_hand_point_on_the_unit_circle() {
    let cases = [
        (Time::new(6, 0, 0), Point { x: 0.0, y: -1.0 }),
        (Time::new(21, 0, 0), Point { x: -1.0, y: 0.0 }),
    ];

    for (time, want) in cases {
        let got = hour_hand_point(time);

        assert!(
            roughly_equal_point(got, want),
            "at {time:?}, wanted {want:?}, but got {got:?}"
        );
    }
}
```

Two cases in one go, and in a moment the finished implementation too? Isn't that against the rules?

TDD isn't a set of rules you get marked on. It's a way to get feedback while you work out what code
to write. Small steps are valuable when you're unsure where you're going, because each one tells you
something. Here I'm not unsure at all: I've built this exact kind of function twice already, and
`angle_to_point` already does the hard part. Going through the tiny steps a third time wouldn't teach
me anything. So I take a bigger step. Notice that I still wrote the test first, though. If I'm wrong,
it'll tell me straight away.

### Try to run the test

The compiler can't find `hour_hand_point`.

### Write enough code to make it pass

```rust
fn hour_hand_point(t: Time) -> Point {
    angle_to_point(hours_in_radians(t))
}
```

Green.

## Drawing the hour hand

Remove the `#[ignore]` from `draws_the_hour_hand`, add `HOUR_HAND_LENGTH` and an `hour_hand` function
just like the other two, and call it from `svg_writer`:

```rust
const HOUR_HAND_LENGTH: f64 = 50.0;

pub fn svg_writer(w: &mut impl Write, t: Time) -> io::Result<()> {
    w.write_all(SVG_START.as_bytes())?;
    w.write_all(BEZEL.as_bytes())?;
    second_hand(w, t)?;
    minute_hand(w, t)?;
    hour_hand(w, t)?;
    w.write_all(SVG_END.as_bytes())
}

fn hour_hand(w: &mut impl Write, t: Time) -> io::Result<()> {
    let p = make_hand(hour_hand_point(t), HOUR_HAND_LENGTH);
    write!(
        w,
        r#"<line x1="150" y1="150" x2="{:.3}" y2="{:.3}" style="fill:none;stroke:#000;stroke-width:3px;"/>"#,
        p.x, p.y
    )
}
```

All tests pass, and `cargo run > clock.svg` finally draws the complete clock.

### Refactor

The maths is full of 30s, 60s, 6s and 12s. Each of them means something specific about a clock face,
so let's give them names that say so:

```rust
const SECONDS_IN_HALF_CLOCK: f64 = 30.0;
const MINUTES_IN_HALF_CLOCK: f64 = 30.0;
const MINUTES_IN_CLOCK: f64 = 2.0 * MINUTES_IN_HALF_CLOCK;
const HOURS_IN_HALF_CLOCK: f64 = 6.0;
const HOURS_IN_CLOCK: f64 = 2.0 * HOURS_IN_HALF_CLOCK;

fn seconds_in_radians(t: Time) -> f64 {
    f64::from(t.seconds) * (PI / SECONDS_IN_HALF_CLOCK)
}

fn minutes_in_radians(t: Time) -> f64 {
    seconds_in_radians(t) / MINUTES_IN_CLOCK + f64::from(t.minutes) * (PI / MINUTES_IN_HALF_CLOCK)
}

fn hours_in_radians(t: Time) -> f64 {
    minutes_in_radians(t) / HOURS_IN_CLOCK
        + (f64::from(t.hours) % HOURS_IN_CLOCK) * (PI / HOURS_IN_HALF_CLOCK)
}
```

Now each formula explains itself: "the minute hand moves the second hand's angle divided by the
minutes in a full turn, plus π for every half clock's worth of minutes". Without the names, a reader
has to rediscover what the 30 and the 12 stand for. `%` works on floats too, so `HOURS_IN_CLOCK` can
stay an `f64`.

As a bonus, if you ever want to build a really strange clock, say with a 20-second minute, these
constants are one step away from becoming parameters.

The code so far is in [v10](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/math/v10).

## Wrapping up

We set out to draw a clock, and we have a program that does exactly that. It only draws one kind of
clock, and that's fine: a program that solves one problem well is a perfectly good program.

### A program and a library

Look at what else we built along the way, though. Because we tested each part of the problem on its
own, the maths ended up in small functions with clear jobs: an angle for each hand, a point on the
unit circle for each hand, and turning a unit vector into SVG coordinates. Those make a useful little
library for anybody who wants to draw clocks in some other way.

At the moment they're private. Making them `pub`, writing doc comments for them, and perhaps moving
the SVG writing into its own module would turn our crate into both a program and a library. That's a
good habit in general: a library that comes with a small program is easier to try out, and a program
whose logic lives in a library is easier to reuse and to test. Try it as an exercise.

### The most valuable test

The code that knows the most about SVG in this whole chapter isn't the code that writes SVG. It's the
acceptance test. `svg_writer` just glues strings together, while the test parses the result as XML
and checks real coordinates.

That's how it should be. *What* a valid clock looks like is written down in the test. *How* we produce
it is up to the code. We could switch to a template engine or an SVG crate tomorrow, and the test would
tell us whether we still produce the right picture. Time spent on a test like that isn't wasted: it
will probably outlive several versions of the code it checks.

### Rust

- `f64` is a floating-point number, and float literals need a decimal point. `f64::from` converts
  integers without loss, and `u32::try_from` converts when the value might not fit.
- `std::f64::consts::PI`, `sin` and `cos` work in radians.
- Floats round on every operation. Compare them with a tolerance, not with `==`. Dividing a float by
  zero gives infinity, while dividing an integer by zero panics.
- `#[ignore = "reason"]` parks a test without hiding it, and `cargo test -- --ignored` runs it on
  demand.
- Unit tests in `src/` can see private functions. Tests in `tests/` see only the public API.
- The compiler warns about code that only tests use, and even about struct fields a test never reads.
- serde's `#[derive(Deserialize)]` plus quick-xml parse XML into plain structs.
- `&mut impl Write` lets one function write to standard output in the program and to a `Vec<u8>` in
  the tests.
- Raw strings, `r#"…"#`, save you from escaping quotes.
- `SystemTime` and `UNIX_EPOCH` give you the current time. For dates and time zones, reach for
  `jiff` or `chrono`.

### TDD

- Start with an acceptance test that says when the feature is done. Park it with `#[ignore]` while
  unit tests drive out the pieces, then bring it back.
- Test structured output by parsing it, not by comparing strings.
- Take small steps when you're learning, and bigger ones when you know the way. Either way, the test
  comes first.
