//! Writes an SVG of a clock showing the current time (UTC) to standard output.

use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use math_v10::{Time, svg_writer};

fn main() -> io::Result<()> {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the system clock is set to a date after 1970");

    svg_writer(&mut io::stdout().lock(), time_of_day(since_epoch))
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
