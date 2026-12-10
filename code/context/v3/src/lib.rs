use std::fmt;
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use tokio_util::sync::CancellationToken;

/// Why a store could not deliver its data.
#[derive(Debug, PartialEq)]
pub enum StoreError {
    /// The token passed to [`Store::fetch`] was cancelled before the data was ready.
    Cancelled,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Cancelled => write!(f, "the fetch was cancelled"),
        }
    }
}

impl std::error::Error for StoreError {}

/// Where the server gets its data from, for example a database.
pub trait Store: Send + Sync + 'static {
    /// Fetches the data, giving up with [`StoreError::Cancelled`] once `token` is cancelled.
    fn fetch(
        &self,
        token: CancellationToken,
    ) -> impl Future<Output = Result<String, StoreError>> + Send;
}

/// Builds the web server: `GET /` answers with whatever the store fetched.
pub fn server<S: Store>(store: Arc<S>) -> Router {
    Router::new()
        .route("/", get(handler::<S>))
        .with_state(store)
}

async fn handler<S: Store>(State(store): State<Arc<S>>) -> Result<String, StatusCode> {
    let token = CancellationToken::new();
    // If the client goes away, axum drops this future while it waits for the store,
    // and dropping the guard cancels the token.
    let guard = token.clone().drop_guard();
    let result = store.fetch(token).await;
    guard.disarm();

    result.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    /// A store that builds its response slowly, one character every 10ms,
    /// and remembers the token it was given.
    struct SpyStore {
        response: String,
        token: Mutex<Option<CancellationToken>>,
    }

    impl SpyStore {
        fn new(response: &str) -> Self {
            Self {
                response: response.to_string(),
                token: Mutex::new(None),
            }
        }

        fn was_cancelled(&self) -> bool {
            let token = self.token.lock().unwrap();
            token.as_ref().is_some_and(CancellationToken::is_cancelled)
        }

        #[track_caller]
        fn assert_was_cancelled(&self) {
            assert!(self.was_cancelled(), "store was not told to cancel");
        }

        #[track_caller]
        fn assert_was_not_cancelled(&self) {
            assert!(!self.was_cancelled(), "store was told to cancel");
        }
    }

    impl Store for SpyStore {
        async fn fetch(&self, token: CancellationToken) -> Result<String, StoreError> {
            *self.token.lock().unwrap() = Some(token.clone());

            let mut result = String::new();
            for c in self.response.chars() {
                tokio::select! {
                    _ = token.cancelled() => return Err(StoreError::Cancelled),
                    _ = tokio::time::sleep(Duration::from_millis(10)) => result.push(c),
                }
            }
            Ok(result)
        }
    }

    #[tokio::test]
    async fn returns_data_from_store() {
        // given
        let data = "hello, world";
        let store = Arc::new(SpyStore::new(data));
        let app = server(Arc::clone(&store));

        // when
        let response = app.oneshot(request()).await.unwrap();

        // then
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, data);
        store.assert_was_not_cancelled();
    }

    #[tokio::test]
    async fn tells_store_to_cancel_work_if_request_is_cancelled() {
        // given
        let store = Arc::new(SpyStore::new("hello, world"));
        let app = server(Arc::clone(&store));

        // when the client gives up after 5ms
        let response = tokio::time::timeout(Duration::from_millis(5), app.oneshot(request())).await;

        // then
        assert!(response.is_err(), "a response should not have been written");
        store.assert_was_cancelled();
    }

    fn request() -> Request<Body> {
        Request::get("/").body(Body::empty()).unwrap()
    }
}
