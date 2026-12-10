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
    use std::cell::RefCell;
    use std::error::Error;
    use std::rc::Rc;

    const WRITE: &str = "write";
    const SLEEP: &str = "sleep";

    #[derive(Clone, Default)]
    struct SpyCountdownOperations {
        calls: Rc<RefCell<Vec<&'static str>>>,
    }

    impl SpyCountdownOperations {
        fn calls(&self) -> Vec<&'static str> {
            self.calls.borrow().clone()
        }
    }

    impl Sleeper for SpyCountdownOperations {
        fn sleep(&mut self) {
            self.calls.borrow_mut().push(SLEEP);
        }
    }

    impl Write for SpyCountdownOperations {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut calls = self.calls.borrow_mut();
            // One printed line can arrive in several `write` calls, so a run of
            // writes counts as a single "write" operation.
            if calls.last() != Some(&WRITE) {
                calls.push(WRITE);
            }
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn sleeps_before_every_print() -> io::Result<()> {
        // given
        let spy = SpyCountdownOperations::default();
        let mut writer = spy.clone();
        let mut sleeper = spy.clone();

        // when
        countdown(&mut writer, &mut sleeper)?;

        // then
        assert_eq!(
            spy.calls(),
            vec![WRITE, SLEEP, WRITE, SLEEP, WRITE, SLEEP, WRITE]
        );
        Ok(())
    }

    #[test]
    fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();
        let mut sleeper = SpyCountdownOperations::default();

        // when
        countdown(&mut buffer, &mut sleeper)?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "3\n2\n1\nGo!");
        Ok(())
    }
}
