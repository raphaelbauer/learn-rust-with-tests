//! The HTTP side of the greeter service.

use axum::extract::Query;
use axum::{Router, routing::get};
use serde::Deserialize;

use crate::domain::interactions;

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new().route("/greet", get(greet))
}

#[derive(Deserialize)]
struct GreetParams {
    #[serde(default)]
    name: String,
}

async fn greet(Query(params): Query<GreetParams>) -> String {
    interactions::greet(&params.name)
}
