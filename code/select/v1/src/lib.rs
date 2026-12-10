use std::time::{Duration, Instant};

/// Returns whichever of the two URLs answers first.
pub async fn racer(a: &str, b: &str) -> String {
    let a_duration = measure_response_time(a).await;
    let b_duration = measure_response_time(b).await;

    if a_duration < b_duration {
        a.to_string()
    } else {
        b.to_string()
    }
}

async fn measure_response_time(url: &str) -> Duration {
    let start = Instant::now();
    let _ = reqwest::get(url).await;
    start.elapsed()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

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
        assert_eq!(got, fast_url);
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
