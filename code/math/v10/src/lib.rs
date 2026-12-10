//! The clockface library: works out where the hands of an analogue clock point.

use std::f64::consts::PI;
use std::io::{self, Write};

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

const SECOND_HAND_LENGTH: f64 = 90.0;
const MINUTE_HAND_LENGTH: f64 = 80.0;
const HOUR_HAND_LENGTH: f64 = 50.0;
const CLOCK_CENTRE_X: f64 = 150.0;
const CLOCK_CENTRE_Y: f64 = 150.0;

const SECONDS_IN_HALF_CLOCK: f64 = 30.0;
const MINUTES_IN_HALF_CLOCK: f64 = 30.0;
const MINUTES_IN_CLOCK: f64 = 2.0 * MINUTES_IN_HALF_CLOCK;
const HOURS_IN_HALF_CLOCK: f64 = 6.0;
const HOURS_IN_CLOCK: f64 = 2.0 * HOURS_IN_HALF_CLOCK;

/// Writes an SVG of an analogue clock showing the time `t` to `w`.
pub fn svg_writer(w: &mut impl Write, t: Time) -> io::Result<()> {
    w.write_all(SVG_START.as_bytes())?;
    w.write_all(BEZEL.as_bytes())?;
    second_hand(w, t)?;
    minute_hand(w, t)?;
    hour_hand(w, t)?;
    w.write_all(SVG_END.as_bytes())
}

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

fn hour_hand(w: &mut impl Write, t: Time) -> io::Result<()> {
    let p = make_hand(hour_hand_point(t), HOUR_HAND_LENGTH);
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

fn seconds_in_radians(t: Time) -> f64 {
    f64::from(t.seconds) * (PI / SECONDS_IN_HALF_CLOCK)
}

fn second_hand_point(t: Time) -> Point {
    angle_to_point(seconds_in_radians(t))
}

fn minutes_in_radians(t: Time) -> f64 {
    seconds_in_radians(t) / MINUTES_IN_CLOCK + f64::from(t.minutes) * (PI / MINUTES_IN_HALF_CLOCK)
}

fn minute_hand_point(t: Time) -> Point {
    angle_to_point(minutes_in_radians(t))
}

fn hours_in_radians(t: Time) -> f64 {
    minutes_in_radians(t) / HOURS_IN_CLOCK
        + (f64::from(t.hours) % HOURS_IN_CLOCK) * (PI / HOURS_IN_HALF_CLOCK)
}

fn hour_hand_point(t: Time) -> Point {
    angle_to_point(hours_in_radians(t))
}

fn angle_to_point(angle: f64) -> Point {
    Point {
        x: angle.sin(),
        y: angle.cos(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

            assert!(
                roughly_equal_float(got, want),
                "at {time:?}, wanted {want} radians, but got {got}"
            );
        }
    }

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

    #[test]
    fn converts_minutes_to_radians() {
        let cases = [
            (Time::new(0, 30, 0), PI),
            (Time::new(0, 0, 7), 7.0 * (PI / (30.0 * 60.0))),
        ];

        for (time, want) in cases {
            let got = minutes_in_radians(time);

            assert!(
                roughly_equal_float(got, want),
                "at {time:?}, wanted {want} radians, but got {got}"
            );
        }
    }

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

    #[test]
    fn converts_hours_to_radians() {
        let cases = [
            (Time::new(6, 0, 0), PI),
            (Time::new(0, 0, 0), 0.0),
            (Time::new(21, 0, 0), PI * 1.5),
            (Time::new(0, 1, 30), PI / ((6.0 * 60.0 * 60.0) / 90.0)),
        ];

        for (time, want) in cases {
            let got = hours_in_radians(time);

            assert!(
                roughly_equal_float(got, want),
                "at {time:?}, wanted {want} radians, but got {got}"
            );
        }
    }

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

    const EQUALITY_THRESHOLD: f64 = 1e-7;

    fn roughly_equal_float(a: f64, b: f64) -> bool {
        (a - b).abs() < EQUALITY_THRESHOLD
    }

    fn roughly_equal_point(a: Point, b: Point) -> bool {
        roughly_equal_float(a.x, b.x) && roughly_equal_float(a.y, b.y)
    }
}
