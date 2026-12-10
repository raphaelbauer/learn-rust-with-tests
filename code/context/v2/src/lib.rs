use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::routing::get;

/// Where the server gets its data from, for example a database.
pub trait Store: Send + Sync + 'static {
    /// Fetches the data.
    fn fetch(&self) -> impl Future<Output = String> + Send;

    /// Tells the store to stop any work it is doing for a fetch.
    fn cancel(&self);
}

/// Builds the web server: `GET /` answers with whatever the store fetched.
pub fn server<S: Store>(store: Arc<S>) -> Router {
    Router::new()
        .route("/", get(handler::<S>))
        .with_state(store)
}

async fn handler<S: Store>(State(store): State<Arc<S>>) -> String {
    let guard = CancelOnDrop::new(store.as_ref());
    let data = store.fetch().await;
    guard.disarm();
    data
}

/// Tells the store to cancel when dropped, unless it was disarmed first.
///
/// If the client goes away, axum drops the handler's future in the middle of
/// `fetch().await`, and with it this guard.
struct CancelOnDrop<'a, S: Store> {
    store: &'a S,
    armed: bool,
}

impl<'a, S: Store> CancelOnDrop<'a, S> {
    fn new(store: &'a S) -> Self {
        Self { store, armed: true }
    }

    fn disarm(mut self) {
        self.armed = false;
    }
}

impl<S: Store> Drop for CancelOnDrop<'_, S> {
    fn drop(&mut self) {
        if self.armed {
            self.store.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    struct SpyStore {
        response: String,
        cancelled: AtomicBool,
    }

    impl SpyStore {
        fn new(response: &str) -> Self {
            Self {
                response: response.to_string(),
                cancelled: AtomicBool::new(false),
            }
        }

        #[track_caller]
        fn assert_was_cancelled(&self) {
            assert!(
                self.cancelled.load(Ordering::SeqCst),
                "store was not told to cancel"
            );
        }

        #[track_caller]
        fn assert_was_not_cancelled(&self) {
            assert!(
                !self.cancelled.load(Ordering::SeqCst),
                "store was told to cancel"
            );
        }
    }

    impl Store for SpyStore {
        async fn fetch(&self) -> String {
            tokio::time::sleep(Duration::from_millis(100)).await;
            self.response.clone()
        }

        fn cancel(&self) {
            self.cancelled.store(true, Ordering::SeqCst);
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
        assert!(response.is_err(), "the request should have been cancelled");
        store.assert_was_cancelled();
    }

    fn request() -> Request<Body> {
        Request::get("/").body(Body::empty()).unwrap()
    }
}
