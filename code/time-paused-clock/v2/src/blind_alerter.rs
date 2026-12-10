//! Telling the players when the blind goes up.

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Schedules an alert telling the players the blind is now `amount`.
pub trait BlindAlerter: Send + Sync {
    fn schedule_alert_at(&self, after: Duration, amount: u32);
}

/// Any function or closure that takes a duration and an amount can be used
/// as a `BlindAlerter`.
impl<F> BlindAlerter for F
where
    F: Fn(Duration, u32) + Send + Sync,
{
    fn schedule_alert_at(&self, after: Duration, amount: u32) {
        self(after, amount)
    }
}

/// A `BlindAlerter` that writes "Blind is now {amount}" to `out` when an
/// alert is due.
///
/// Each alert waits in a tokio task of its own, so this must be used inside a
/// tokio runtime.
pub fn print_alerts_to<W>(out: W) -> impl BlindAlerter
where
    W: Write + Send + 'static,
{
    let out = Arc::new(Mutex::new(out));

    move |after: Duration, amount: u32| {
        let out = Arc::clone(&out);
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            let mut out = out.lock().unwrap_or_else(PoisonError::into_inner);
            // Nobody waits for this task, so there's nobody to report a failed write to.
            let _ = writeln!(out, "Blind is now {amount}");
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[tokio::test(start_paused = true)]
    async fn prints_the_alert_when_it_is_due() {
        // given
        let out = SharedBuffer::default();
        let alerter = print_alerts_to(out.clone());

        // when
        alerter.schedule_alert_at(Duration::from_secs(5), 100);
        tokio::time::sleep(Duration::from_secs(6)).await;

        // then
        assert_eq!(out.contents(), "Blind is now 100\n");
    }

    /// A writer for tests. Its clones share one buffer, so the test can keep
    /// a clone and read what the code under test wrote into another one.
    #[derive(Clone, Default)]
    struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

    impl SharedBuffer {
        fn contents(&self) -> String {
            let bytes = self.0.lock().unwrap();
            String::from_utf8_lossy(&bytes).into_owned()
        }
    }

    impl Write for SharedBuffer {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
