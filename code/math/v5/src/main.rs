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
