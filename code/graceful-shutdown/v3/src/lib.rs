//! A tiny web server whose only handler is slow on purpose, so that there is
//! always a request "in flight" when we try to stop the server.

use std::time::Duration;

use axum::{Router, routing::get};
use tokio::net::TcpListener;

/// How long the slow handler takes to answer.
pub const SLOW_RESPONSE_DELAY: Duration = Duration::from_secs(1);

/// The routes of our application.
pub fn app() -> Router {
    Router::new().route("/", get(slow_handler))
}

/// Takes its time, then says hello.
async fn slow_handler() -> &'static str {
    tokio::time::sleep(SLOW_RESPONSE_DELAY).await;
    "Hello, world"
}

/// Serves [`app`] on `listener` until `shutdown` completes.
///
/// After that it stops accepting new connections, lets every request that is
/// already in flight finish, and only then returns.
pub async fn serve(
    listener: TcpListener,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, app())
        .with_graceful_shutdown(shutdown)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn finishes_in_flight_requests_before_shutting_down() {
        // given
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let shutdown = CancellationToken::new();
        let server = tokio::spawn(serve(listener, shutdown.clone().cancelled_owned()));

        // when
        let in_flight = tokio::spawn(reqwest::get(url.clone()));
        tokio::time::sleep(Duration::from_millis(50)).await;
        shutdown.cancel();

        // then
        let response = in_flight.await.unwrap().unwrap();
        assert_eq!(response.text().await.unwrap(), "Hello, world");
        server.await.unwrap().unwrap();
        assert!(
            reqwest::get(url).await.is_err(),
            "server still accepts requests"
        );
    }
}
