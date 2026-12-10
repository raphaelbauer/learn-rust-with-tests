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
