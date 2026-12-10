//! The HTTP side of the greeter service.

use axum::{Router, routing::get};

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new().route("/greet", get(greet))
}

async fn greet() -> &'static str {
    "Hello, world"
}
