//! The clockface library: works out where the hands of an analogue clock point.

use std::f64::consts::PI;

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

fn seconds_in_radians(t: Time) -> f64 {
    f64::from(t.seconds) * (PI / 30.0)
}

fn second_hand_point(t: Time) -> Point {
    let angle = seconds_in_radians(t);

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

            assert_eq!(got, want, "at {time:?}");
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

    const EQUALITY_THRESHOLD: f64 = 1e-7;

    fn roughly_equal_float(a: f64, b: f64) -> bool {
        (a - b).abs() < EQUALITY_THRESHOLD
    }

    fn roughly_equal_point(a: Point, b: Point) -> bool {
        roughly_equal_float(a.x, b.x) && roughly_equal_float(a.y, b.y)
    }
}
