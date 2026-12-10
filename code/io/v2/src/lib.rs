//! A web server that keeps a league table of poker players.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

mod file_system_store;

pub use file_system_store::FileSystemPlayerStore;

/// A player and the number of games they have won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub wins: u32,
}

impl Player {
    pub fn new(name: &str, wins: u32) -> Self {
        Player {
            name: name.to_string(),
            wins,
        }
    }
}

/// Stores score information about players.
///
/// The server shares one store between many requests running on different
/// threads, so every store must be `Send + Sync`.
pub trait PlayerStore: Send + Sync {
    fn get_player_score(&self, name: &str) -> Option<u32>;
    fn record_win(&self, name: &str);
    fn get_league(&self) -> Vec<Player>;
}

/// Builds the routes of our player server.
pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/league", get(league))
        .route("/players/{name}", get(show_score).post(process_win))
        .with_state(store)
}

async fn league(State(store): State<Arc<dyn PlayerStore>>) -> Json<Vec<Player>> {
    Json(store.get_league())
}

async fn show_score(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> Result<String, StatusCode> {
    store
        .get_player_score(&name)
        .map(|score| score.to_string())
        .ok_or(StatusCode::NOT_FOUND)
}

async fn process_win(
    State(store): State<Arc<dyn PlayerStore>>,
    Path(name): Path<String>,
) -> StatusCode {
    store.record_win(&name);
    StatusCode::ACCEPTED
}

/// Keeps the scores in memory, so they are lost when the program stops.
#[derive(Default)]
pub struct InMemoryPlayerStore {
    scores: RwLock<HashMap<String, u32>>,
}

impl InMemoryPlayerStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PlayerStore for InMemoryPlayerStore {
    fn get_player_score(&self, name: &str) -> Option<u32> {
        let scores = self.scores.read().unwrap_or_else(PoisonError::into_inner);
        scores.get(name).copied()
    }

    fn record_win(&self, name: &str) {
        let mut scores = self.scores.write().unwrap_or_else(PoisonError::into_inner);
        *scores.entry(name.to_string()).or_insert(0) += 1;
    }

    fn get_league(&self) -> Vec<Player> {
        let scores = self.scores.read().unwrap_or_else(PoisonError::into_inner);
        scores
            .iter()
            .map(|(name, wins)| Player::new(name, *wins))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    use axum::body::Body;
    use axum::http::header::CONTENT_TYPE;
    use axum::http::{Request, Response};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const JSON_CONTENT_TYPE: &str = "application/json";

    #[derive(Default)]
    struct StubPlayerStore {
        scores: HashMap<String, u32>,
        win_calls: Mutex<Vec<String>>,
        league: Vec<Player>,
    }

    impl StubPlayerStore {
        fn win_calls(&self) -> Vec<String> {
            self.win_calls.lock().unwrap().clone()
        }
    }

    impl PlayerStore for StubPlayerStore {
        fn get_player_score(&self, name: &str) -> Option<u32> {
            self.scores.get(name).copied()
        }

        fn record_win(&self, name: &str) {
            self.win_calls.lock().unwrap().push(name.to_string());
        }

        fn get_league(&self) -> Vec<Player> {
            self.league.clone()
        }
    }

    fn stub_store() -> Arc<StubPlayerStore> {
        Arc::new(StubPlayerStore {
            scores: HashMap::from([("Pepper".to_string(), 20), ("Floyd".to_string(), 10)]),
            ..Default::default()
        })
    }

    #[tokio::test]
    async fn returns_peppers_score() {
        let app = player_server(stub_store());

        let response = send(app, new_get_score_request("Pepper")).await;

        assert_status(&response, StatusCode::OK);
        assert_eq!(body_text(response).await, "20");
    }

    #[tokio::test]
    async fn returns_floyds_score() {
        let app = player_server(stub_store());

        let response = send(app, new_get_score_request("Floyd")).await;

        assert_status(&response, StatusCode::OK);
        assert_eq!(body_text(response).await, "10");
    }

    #[tokio::test]
    async fn returns_404_on_missing_players() {
        let app = player_server(stub_store());

        let response = send(app, new_get_score_request("Apollo")).await;

        assert_status(&response, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn records_wins_on_post() {
        // given
        let store = Arc::new(StubPlayerStore::default());
        let app = player_server(store.clone());

        // when
        let response = send(app, new_post_win_request("Pepper")).await;

        // then
        assert_status(&response, StatusCode::ACCEPTED);
        assert_eq!(store.win_calls(), vec!["Pepper"]);
    }

    #[tokio::test]
    async fn returns_the_league_table_as_json() {
        // given
        let wanted_league = vec![
            Player::new("Cleo", 32),
            Player::new("Chris", 20),
            Player::new("Tiest", 14),
        ];
        let store = Arc::new(StubPlayerStore {
            league: wanted_league.clone(),
            ..Default::default()
        });
        let app = player_server(store);

        // when
        let response = send(app, new_league_request()).await;

        // then
        assert_status(&response, StatusCode::OK);
        assert_content_type(&response, JSON_CONTENT_TYPE);
        assert_eq!(league_from(&body_text(response).await), wanted_league);
    }

    fn new_league_request() -> Request<Body> {
        Request::get("/league").body(Body::empty()).unwrap()
    }

    fn new_get_score_request(name: &str) -> Request<Body> {
        Request::get(format!("/players/{name}"))
            .body(Body::empty())
            .unwrap()
    }

    fn new_post_win_request(name: &str) -> Request<Body> {
        Request::post(format!("/players/{name}"))
            .body(Body::empty())
            .unwrap()
    }

    async fn send(app: Router, request: Request<Body>) -> Response<Body> {
        app.oneshot(request).await.unwrap()
    }

    async fn body_text(response: Response<Body>) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[track_caller]
    fn league_from(body: &str) -> Vec<Player> {
        serde_json::from_str(body).unwrap_or_else(|err| {
            panic!("unable to parse response from server {body:?} into a list of players: {err}")
        })
    }

    #[track_caller]
    fn assert_content_type(response: &Response<Body>, want: &str) {
        assert_eq!(
            response.headers()[CONTENT_TYPE],
            want,
            "response did not have the right content-type"
        );
    }

    #[track_caller]
    fn assert_status(response: &Response<Body>, want: StatusCode) {
        assert_eq!(response.status(), want, "did not get correct status");
    }
}
