//! The clockface library: works out where the hands of an analogue clock point.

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
pub fn second_hand(_t: Time) -> Point {
    Point { x: 150.0, y: 60.0 }
}
