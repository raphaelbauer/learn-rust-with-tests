//! The HTTP side of the greeter service.

use axum::extract::Query;
use axum::{Router, routing::get};
use serde::Deserialize;

use crate::greet;

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new().route("/greet", get(greet_handler))
}

#[derive(Deserialize)]
struct GreetParams {
    #[serde(default)]
    name: String,
}

async fn greet_handler(Query(params): Query<GreetParams>) -> String {
    greet::greet(&params.name)
}
