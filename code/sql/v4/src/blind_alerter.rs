//! Telling the players when the blind goes up.

use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;
use tokio::time::Instant;

/// Schedules an alert telling the players the blind is now `amount`. The
/// alert's message is sent `to` the channel when it is due.
pub trait BlindAlerter: Send + Sync {
    fn schedule_alert_at(&self, after: Duration, amount: u32, to: UnboundedSender<String>);
}

/// Any function or closure with the same parameters can be used as a
/// `BlindAlerter`.
impl<F> BlindAlerter for F
where
    F: Fn(Duration, u32, UnboundedSender<String>) + Send + Sync,
{
    fn schedule_alert_at(&self, after: Duration, amount: u32, to: UnboundedSender<String>) {
        self(after, amount, to)
    }
}

/// Sends "Blind is now {amount}" `to` the channel once `after` has passed.
///
/// The alert waits in a tokio task of its own, so this must be called inside
/// a tokio runtime.
pub fn alert_when_due(after: Duration, amount: u32, to: UnboundedSender<String>) {
    // The clock starts now, not whenever the task first gets to run.
    let due = Instant::now() + after;
    tokio::spawn(async move {
        tokio::time::sleep_until(due).await;
        // If nobody is listening any more, there's nobody left to alert.
        let _ = to.send(format!("Blind is now {amount}"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::{self, error::TryRecvError};

    #[tokio::test(start_paused = true)]
    async fn sends_the_alert_when_it_is_due_and_not_before() {
        // given
        let (alerts_to, mut alerts) = mpsc::unbounded_channel();
        let start = Instant::now();

        // when
        alert_when_due(Duration::from_secs(5), 100, alerts_to);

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
