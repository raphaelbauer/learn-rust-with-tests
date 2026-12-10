use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// Something that can pause the program for a while.
pub trait Sleeper {
    /// Pauses for whatever time this sleeper is configured for.
    fn sleep(&mut self);
}

/// Sleeps for one second, using the real clock.
pub struct DefaultSleeper;

impl Sleeper for DefaultSleeper {
    fn sleep(&mut self) {
        thread::sleep(Duration::from_secs(1));
    }
}

const FINAL_WORD: &str = "Go!";
const COUNTDOWN_START: u32 = 3;

/// Writes a countdown from 3 to "Go!" to `out`, sleeping between the numbers.
pub fn countdown(out: &mut impl Write, sleeper: &mut impl Sleeper) -> io::Result<()> {
    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
        sleeper.sleep();
    }

    write!(out, "{FINAL_WORD}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[derive(Default)]
    struct SpySleeper {
        calls: usize,
    }

    impl Sleeper for SpySleeper {
        fn sleep(&mut self) {
            self.calls += 1;
        }
    }

    #[test]
    fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();
        let mut spy_sleeper = SpySleeper::default();

        // when
        countdown(&mut buffer, &mut spy_sleeper)?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "3\n2\n1\nGo!");
        assert_eq!(
            spy_sleeper.calls, 3,
            "the sleeper should be called once per number"
        );
        Ok(())
    }
}
