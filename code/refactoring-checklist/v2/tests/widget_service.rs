//! Black-box tests: they see only the public API, so refactoring the
//! inside of `WidgetService` must never make them change.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use refactoring_checklist_v2::WidgetService;
use serde_json::{Value, json};

type Received = Arc<Mutex<Vec<Value>>>;

/// Serves `app` as a stand-in for the widget API and returns its base URL.
async fn start_widget_api(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

/// Remembers every widget the stand-in API was asked to create.
async fn record_widget(State(received): State<Received>, Json(widget): Json<Value>) {
    received.lock().unwrap().push(widget);
}

#[tokio::test]
async fn creates_a_widget_with_the_given_name() {
    // given
    let received = Received::default();
    let app = Router::new()
        .route("/widgets", post(record_widget))
        .with_state(received.clone());
    let service = WidgetService::new(&start_widget_api(app).await).unwrap();

    // when
    service.create_widget("sprocket").await.unwrap();

    // then
    assert_eq!(*received.lock().unwrap(), vec![json!({"name": "sprocket"})]);
}

#[tokio::test]
async fn reports_an_error_when_the_api_rejects_the_widget() {
    // given
    let api_without_widgets = Router::new();
    let service = WidgetService::new(&start_widget_api(api_without_widgets).await).unwrap();

    // when
    let result = service.create_widget("sprocket").await;

    // then
    assert!(result.is_err());
}
