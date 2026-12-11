//! Checks that the server and the PostgreSQL store work together, the way
//! the web server program puts them together.

mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use common::TestDb;
use http_body_util::BodyExt;
use sql_v6::{League, Player, PostgresPlayerStore, TexasHoldem, alert_when_due, player_server};
use tower::ServiceExt;

#[tokio::test]
#[ignore = "needs Docker"]
async fn records_wins_and_shows_them_in_the_score_and_the_league() {
    // given
    let db = TestDb::start().await;
    let app = server_on(&db.url).await;

    // when
    for name in ["Pepper", "Floyd", "Pepper"] {
        let response = send(&app, post_win(name)).await;
        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }

    // then
    let response = send(&app, get_score("Pepper")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "2");

    let response = send(&app, get_league()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let league: League = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(
        league,
        League(vec![Player::new("Pepper", 2), Player::new("Floyd", 1)])
    );
}

#[tokio::test]
#[ignore = "needs Docker"]
async fn remembers_the_wins_after_a_restart() {
    // given
    let db = TestDb::start().await;
    let first_run = server_on(&db.url).await;
    send(&first_run, post_win("Pepper")).await;
    drop(first_run);

    // when
    let second_run = server_on(&db.url).await;
    let response = send(&second_run, get_score("Pepper")).await;

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "1");
}

/// The server, wired up like the web server program does it, with its
/// league in the database at `database_url`.
async fn server_on(database_url: &str) -> Router {
    let store = Arc::new(PostgresPlayerStore::connect(database_url).await.unwrap());
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));
    player_server(store, game)
}

async fn send(app: &Router, request: Request<Body>) -> Response<Body> {
    app.clone().oneshot(request).await.unwrap()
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
