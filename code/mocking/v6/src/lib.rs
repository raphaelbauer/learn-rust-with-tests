use std::io::{self, Write};
use std::time::Duration;

/// Something that can pause the program for a while.
pub trait Sleeper {
    /// Pauses for whatever time this sleeper is configured for.
    fn sleep(&mut self);
}

/// Sleeps for `duration` by calling `sleep_fn`.
///
/// In a program, `sleep_fn` is `std::thread::sleep`. In tests it can be a closure that only
/// records how long it was asked to sleep.
pub struct ConfigurableSleeper<F> {
    duration: Duration,
    sleep_fn: F,
}

impl<F: FnMut(Duration)> ConfigurableSleeper<F> {
    /// Creates a sleeper that calls `sleep_fn(duration)` on every `sleep`.
    pub fn new(duration: Duration, sleep_fn: F) -> Self {
        Self { duration, sleep_fn }
    }
}

impl<F: FnMut(Duration)> Sleeper for ConfigurableSleeper<F> {
    fn sleep(&mut self) {
        (self.sleep_fn)(self.duration);
    }
}

const FINAL_WORD: &str = "Go!";
const COUNTDOWN_START: u32 = 3;

/// Writes a countdown from 3 to "Go!" to `out`, sleeping between the numbers.
pub fn countdown(out: &mut impl Write, sleeper: &mut impl Sleeper) -> io::Result<()> {
    for i in count_down_from(COUNTDOWN_START) {
        writeln!(out, "{i}")?;
        sleeper.sleep();
    }

    write!(out, "{FINAL_WORD}")
}

/// An iterator that yields `next`, `next - 1`, …, `1`.
struct CountDown {
    next: u32,
}

impl Iterator for CountDown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.next == 0 {
            return None;
        }

        let current = self.next;
        self.next -= 1;
        Some(current)
    }
}

/// Counts down from `from` to 1.
pub fn count_down_from(from: u32) -> impl Iterator<Item = u32> {
    CountDown { next: from }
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
    fn counts_down_from_a_number() {
        let got: Vec<u32> = count_down_from(3).collect();

        assert_eq!(got, vec![3, 2, 1]);
    }

    #[derive(Default)]
    struct SpyTime {
        duration_slept: Duration,
    }

    impl SpyTime {
        fn set_duration_slept(&mut self, duration: Duration) {
            self.duration_slept = duration;
        }
    }

    #[test]
    fn configurable_sleeper_sleeps_for_the_configured_time() {
        // given
        let sleep_time = Duration::from_secs(5);
        let mut spy_time = SpyTime::default();
        let mut sleeper =
            ConfigurableSleeper::new(sleep_time, |duration| spy_time.set_duration_slept(duration));

        // when
        sleeper.sleep();

        // then
        assert_eq!(spy_time.duration_slept, sleep_time);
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
