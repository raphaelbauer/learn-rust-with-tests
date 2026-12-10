use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::routing::get;

/// Where the server gets its data from, for example a database.
pub trait Store: Send + Sync + 'static {
    /// Fetches the data.
    fn fetch(&self) -> impl Future<Output = String> + Send;
}

/// Builds the web server: `GET /` answers with whatever the store fetched.
pub fn server<S: Store>(store: Arc<S>) -> Router {
    Router::new()
        .route("/", get(handler::<S>))
        .with_state(store)
}

async fn handler<S: Store>(State(store): State<Arc<S>>) -> String {
    store.fetch().await
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    struct SpyStore {
        response: String,
    }

    impl Store for SpyStore {
        async fn fetch(&self) -> String {
            self.response.clone()
        }
    }

    #[tokio::test]
    async fn returns_data_from_store() {
        // given
        let data = "hello, world";
        let store = Arc::new(SpyStore {
            response: data.to_string(),
        });
        let app = server(store);

        // when
        let response = app.oneshot(request()).await.unwrap();

        // then
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, data);
    }

    fn request() -> Request<Body> {
        Request::get("/").body(Body::empty()).unwrap()
    }
}
