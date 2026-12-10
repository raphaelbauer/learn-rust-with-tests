use std::fs::OpenOptions;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Write};

use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

pub fn app() -> Router {
    Router::new()
        .route("/teapot", get(teapot))
        .route("/register", post(register))
}

/// The simplest handler there is.
pub async fn teapot() -> StatusCode {
    StatusCode::IM_A_TEAPOT
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct User {
    pub name: String,
    pub password: String,
}

#[derive(Default, Serialize)]
pub struct ResponseResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Registers a new user. It works, but it does everything by itself.
pub async fn register(body: String) -> (StatusCode, Json<ResponseResult>) {
    // decode the request body into a user
    let mut user: User = match serde_json::from_str(&body) {
        Ok(user) => user,
        Err(err) => return bad_request(err.to_string()),
    };

    // "connect to the database": a file with one JSON user per line
    let file = match OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open("users.jsonl")
    {
        Ok(file) => file,
        Err(err) => return bad_request(err.to_string()),
    };

    // query: is the name already taken?
    let mut existing_users = 0;
    for line in BufReader::new(&file).lines() {
        let Ok(line) = line else {
            return bad_request("could not read the users file".to_string());
        };
        let Ok(existing) = serde_json::from_str::<User>(&line) else {
            return bad_request("the users file is corrupt".to_string());
        };
        if existing.name == user.name {
            return bad_request("user already exists".to_string());
        }
        existing_users += 1;
    }

    // "hash" the password (a stand-in: never store real passwords like this)
    let mut hasher = DefaultHasher::new();
    user.password.hash(&mut hasher);
    user.password = hasher.finish().to_string();

    // insert the new record
    let record = match serde_json::to_string(&user) {
        Ok(record) => record,
        Err(err) => return bad_request(err.to_string()),
    };
    if let Err(err) = writeln!(&file, "{record}") {
        return bad_request(err.to_string());
    }

    let result = ResponseResult {
        result: Some(format!("user created: {}", existing_users + 1)),
        ..ResponseResult::default()
    };
    (StatusCode::OK, Json(result))
}

fn bad_request(error: String) -> (StatusCode, Json<ResponseResult>) {
    let result = ResponseResult {
        error: Some(error),
        ..ResponseResult::default()
    };
    (StatusCode::BAD_REQUEST, Json(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn teapot_is_a_teapot() {
        assert_eq!(teapot().await, StatusCode::IM_A_TEAPOT);
    }

    #[tokio::test]
    async fn teapot_is_a_teapot_through_the_router() {
        let request = Request::get("/teapot").body(Body::empty()).unwrap();

        let response = app().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::IM_A_TEAPOT);
    }
}
