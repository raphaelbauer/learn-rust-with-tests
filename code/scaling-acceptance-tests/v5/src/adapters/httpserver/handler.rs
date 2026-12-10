//! The HTTP side of the greeter service.

use axum::extract::Query;
use axum::{Router, routing::get};
use serde::Deserialize;

use crate::domain::interactions;

pub(crate) const GREET_PATH: &str = "/greet";
pub(crate) const CURSE_PATH: &str = "/curse";

/// The routes of the greeter service.
pub fn router() -> Router {
    Router::new()
        .route(GREET_PATH, get(greet))
        .route(CURSE_PATH, get(curse))
}

#[derive(Deserialize)]
struct NameParams {
    #[serde(default)]
    name: String,
}

async fn greet(Query(params): Query<NameParams>) -> String {
    interactions::greet(&params.name)
}

async fn curse(Query(params): Query<NameParams>) -> String {
    interactions::curse(&params.name)
}
