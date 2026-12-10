//! The HTTP side of the league: routes and handlers.

use std::sync::Arc;

use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, Response};
use axum::routing::get;
use axum::{Json, Router};

use crate::{League, PlayerStore};

/// Builds the routes of our player server.
pub fn player_server(store: Arc<dyn PlayerStore>) -> Router {
    Router::new()
        .route("/game", get(play_game))
        .route("/league", get(league))
        .route("/players/{name}", get(show_score).post(process_win))
        .route("/ws", get(web_socket))
        .with_state(store)
}

/// The web page for playing a game, built into the program at compile time.
const GAME_HTML: &str = include_str!("game.html");

async fn play_game() -> Html<&'static str> {
    Html(GAME_HTML)
}

async fn web_socket(ws: WebSocketUpgrade, State(store): State<Arc<dyn PlayerStore>>) -> Response {
    ws.on_upgrade(move |mut socket| async move {
        if let Some(Ok(Message::Text(winner))) = socket.recv().await {
            store.record_win(&winner);
        }
    })
}

async fn league(State(store): State<Arc<dyn PlayerStore>>) -> Json<League> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Player;
    use crate::testing::{StubPlayerStore, assert_player_win};
    use std::collections::HashMap;

    use axum::body::Body;
    use axum::http::header::CONTENT_TYPE;
    use axum::http::{Request, Response};
    use futures_util::SinkExt;
    use http_body_util::BodyExt;
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::{Duration, Instant};
    use tokio_tungstenite::tungstenite::Message as WsMessage;
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
    use tower::ServiceExt;

    const JSON_CONTENT_TYPE: &str = "application/json";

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
        assert_player_win(&store, "Pepper");
    }

    #[tokio::test]
    async fn returns_the_league_table_as_json() {
        // given
        let wanted_league = League(vec![
            Player::new("Cleo", 32),
            Player::new("Chris", 20),
            Player::new("Tiest", 14),
        ]);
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

    #[tokio::test]
    async fn get_game_returns_200() {
        let app = player_server(Arc::new(StubPlayerStore::default()));

        let response = send(app, new_game_request()).await;

        assert_status(&response, StatusCode::OK);
    }

    #[tokio::test]
    async fn records_the_winner_sent_over_a_websocket() {
        // given
        let store = Arc::new(StubPlayerStore::default());
        let url = start_server(player_server(store.clone())).await;
        let mut ws = dial_ws(&url).await;

        // when
        send_ws_message(&mut ws, "Ruth").await;

        // then
        wait_for(|| !store.win_calls().is_empty()).await;
        assert_player_win(&store, "Ruth");
    }

    fn new_game_request() -> Request<Body> {
        Request::get("/game").body(Body::empty()).unwrap()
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

    /// The client end of a WebSocket connection.
    type WsClient = WebSocketStream<MaybeTlsStream<TcpStream>>;

    /// Starts `app` on a free port, and returns the URL of its WebSocket endpoint.
    async fn start_server(app: Router) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}/ws", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await });
        url
    }

    async fn dial_ws(url: &str) -> WsClient {
        let (ws, _response) = tokio_tungstenite::connect_async(url)
            .await
            .unwrap_or_else(|err| panic!("could not open a ws connection on {url}: {err}"));
        ws
    }

    async fn send_ws_message(ws: &mut WsClient, message: &str) {
        ws.send(WsMessage::text(message))
            .await
            .unwrap_or_else(|err| {
                panic!("could not send {message:?} over the ws connection: {err}")
            });
    }

    /// Gives the server up to a second to make `condition` true, checking
    /// every millisecond. The assertions after it report what went wrong.
    async fn wait_for(condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(1);
        while !condition() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    async fn send(app: Router, request: Request<Body>) -> Response<Body> {
        app.oneshot(request).await.unwrap()
    }

    async fn body_text(response: Response<Body>) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[track_caller]
    fn league_from(body: &str) -> League {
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
