use std::fmt;
use std::time::Duration;

const TEN_SECOND_TIMEOUT: Duration = Duration::from_secs(10);

/// Why a race could not produce a winner.
#[derive(Debug, PartialEq)]
pub enum RacerError {
    /// Neither URL answered in time.
    Timeout,
}

impl fmt::Display for RacerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RacerError::Timeout => write!(f, "timed out waiting for either URL to answer"),
        }
    }
}

impl std::error::Error for RacerError {}

/// Returns whichever of the two URLs answers first, giving up after ten seconds.
pub async fn racer(a: &str, b: &str) -> Result<String, RacerError> {
    configurable_racer(a, b, TEN_SECOND_TIMEOUT).await
}

/// Returns whichever of the two URLs answers first, giving up after `timeout`.
pub async fn configurable_racer(a: &str, b: &str, timeout: Duration) -> Result<String, RacerError> {
    tokio::select! {
        _ = ping(a) => Ok(a.to_string()),
        _ = ping(b) => Ok(b.to_string()),
        _ = tokio::time::sleep(timeout) => Err(RacerError::Timeout),
    }
}

/// Completes once `url` has answered, whatever the answer was.
async fn ping(url: &str) {
    let _ = reqwest::get(url).await;
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::routing::get;
    use tokio::net::TcpListener;

    use super::*;

    #[tokio::test]
    async fn returns_the_url_of_the_faster_server() {
        // given
        let slow_url = make_delayed_server(Duration::from_millis(20)).await;
        let fast_url = make_delayed_server(Duration::ZERO).await;

        // when
        let got = racer(&slow_url, &fast_url).await;

        // then
        assert_eq!(got, Ok(fast_url));
    }

    #[tokio::test]
    async fn returns_an_error_if_no_server_answers_within_the_timeout() {
        // given
        let url = make_delayed_server(Duration::from_millis(25)).await;

        // when
        let got = configurable_racer(&url, &url, Duration::from_millis(20)).await;

        // then
        assert_eq!(got, Err(RacerError::Timeout));
    }

    /// Starts an HTTP server on a free port that answers every request after `delay`.
    /// Returns the server's URL. The server stops when the test's runtime shuts down.
    async fn make_delayed_server(delay: Duration) -> String {
        let app = Router::new().route(
            "/",
            get(move || async move {
                tokio::time::sleep(delay).await;
            }),
        );

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        format!("http://{address}")
    }
}
