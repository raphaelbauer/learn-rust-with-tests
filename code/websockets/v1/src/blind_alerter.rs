//! Telling the players when the blind goes up.

use std::time::Duration;

use tokio::sync::mpsc::{self, UnboundedReceiver};
use tokio::time::Instant;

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

/// Creates a `BlindAlerter`, and the receiver its alerts arrive on.
///
/// When an alert is due, its message ("Blind is now 100") is sent to the
/// receiver. Each alert waits in a tokio task of its own, so the alerter must
/// be used inside a tokio runtime.
pub fn blind_alerts() -> (impl BlindAlerter, UnboundedReceiver<String>) {
    let (sender, receiver) = mpsc::unbounded_channel();

    let alerter = move |after: Duration, amount: u32| {
        // The clock starts now, not whenever the task first gets to run.
        let due = Instant::now() + after;
        let sender = sender.clone();
        tokio::spawn(async move {
            tokio::time::sleep_until(due).await;
            // If nobody is listening any more, there's nobody left to alert.
            let _ = sender.send(format!("Blind is now {amount}"));
        });
    };

    (alerter, receiver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::error::TryRecvError;

    #[tokio::test(start_paused = true)]
    async fn sends_the_alert_when_it_is_due_and_not_before() {
        // given
        let (alerter, mut alerts) = blind_alerts();
        let start = Instant::now();

        // when
        alerter.schedule_alert_at(Duration::from_secs(5), 100);

        // then
        tokio::time::advance(Duration::from_millis(4999)).await;
        assert_eq!(
            alerts.try_recv(),
            Err(TryRecvError::Empty),
            "did not expect an alert yet"
        );

        assert_eq!(alerts.recv().await.as_deref(), Some("Blind is now 100"));
        assert_eq!(
            start.elapsed(),
            Duration::from_secs(5),
            "the alert came at the wrong time"
        );
    }
}
