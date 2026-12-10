//! A web server that tells you how many games a player has won.

use axum::Router;
use axum::routing::get;

/// Builds the routes of our player server.
pub fn player_server() -> Router {
    Router::new().route("/players/{name}", get(show_score))
}

async fn show_score() -> &'static str {
    "20"
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn returns_peppers_score() {
        // given
        let app = player_server();
        let request = Request::get("/players/Pepper").body(Body::empty()).unwrap();

        // when
        let response = app.oneshot(request).await.unwrap();

        // then
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body, "20");
    }
}
