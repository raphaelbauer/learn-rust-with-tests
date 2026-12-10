//! Checks that the server and the in-memory store work together.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use http_server_v5::{InMemoryPlayerStore, player_server};
use tower::ServiceExt;

#[tokio::test]
async fn recording_wins_and_retrieving_them() {
    // given
    let store = Arc::new(InMemoryPlayerStore::new());
    let app = player_server(store);
    let player = "Pepper";

    // when
    for _ in 0..3 {
        app.clone().oneshot(post_win(player)).await.unwrap();
    }
    let response = app.oneshot(get_score(player)).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "3");
}

fn post_win(name: &str) -> Request<Body> {
    Request::post(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}

fn get_score(name: &str) -> Request<Body> {
    Request::get(format!("/players/{name}"))
        .body(Body::empty())
        .unwrap()
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}
