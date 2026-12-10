//! Checks that the server and the file system store work together.

use std::io::Write;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use websockets_v2::testing::GameSpy;
use websockets_v2::{FileSystemPlayerStore, League, Player, player_server};

#[tokio::test]
async fn recording_wins_and_retrieving_the_score() {
    // given
    let app = server_with_three_wins_for("Pepper").await;

    // when
    let response = app.oneshot(get_score("Pepper")).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "3");
}

#[tokio::test]
async fn recording_wins_and_retrieving_the_league() {
    // given
    let app = server_with_three_wins_for("Pepper").await;

    // when
    let response = app.oneshot(get_league()).await.unwrap();

    // then
    assert_eq!(response.status(), StatusCode::OK);
    let league: League = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(league, League(vec![Player::new("Pepper", 3)]));
}

async fn server_with_three_wins_for(player: &str) -> Router {
    let mut database = tempfile::tempfile().unwrap();
    database.write_all(b"[]").unwrap();
    let store = Arc::new(FileSystemPlayerStore::new(database).unwrap());
    let app = player_server(store, Arc::new(GameSpy::default()));
    for _ in 0..3 {
        app.clone().oneshot(post_win(player)).await.unwrap();
    }
    app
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

fn get_league() -> Request<Body> {
    Request::get("/league").body(Body::empty()).unwrap()
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}
