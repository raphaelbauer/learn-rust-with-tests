use std::fmt;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

mod in_memory;

pub use in_memory::InMemoryUserService;

/// Someone who wants an account.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct User {
    pub name: String,
}

/// Why registering a user failed.
#[derive(Debug, Clone, PartialEq)]
pub enum ServiceError {
    /// The user could not be stored, e.g. because the database is down.
    Unavailable(String),
    /// Somebody already registered with this name.
    NameTaken(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Unavailable(reason) => write!(f, "service unavailable: {reason}"),
            ServiceError::NameTaken(name) => write!(f, "the name {name} is already taken"),
        }
    }
}

impl std::error::Error for ServiceError {}

/// Registers users. How it does that is none of the HTTP layer's business.
pub trait UserService: Send + Sync {
    /// Stores `user` and returns the ID it was stored under.
    fn register(&self, user: User) -> Result<String, ServiceError>;
}

/// Turns a failed registration into an HTTP response.
impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let body = format!("problem registering new user: {self}");
        (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
    }
}

pub fn app(service: Arc<dyn UserService>) -> Router {
    Router::new()
        .route("/register", post(register_user))
        .with_state(service)
}

/// Decodes a user, asks the service to register it and reports the result.
pub async fn register_user(
    State(service): State<Arc<dyn UserService>>,
    Json(user): Json<User>,
) -> Result<(StatusCode, String), ServiceError> {
    let id = service.register(user)?;

    Ok((StatusCode::CREATED, id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, header};
    use std::sync::Mutex;
    use tower::ServiceExt;

    /// A hand-written test double: it remembers every user it was asked to
    /// register and answers with a canned result.
    struct MockUserService {
        result: Result<String, ServiceError>,
        registered: Mutex<Vec<User>>,
    }

    impl MockUserService {
        fn returning(result: Result<String, ServiceError>) -> Arc<Self> {
            Arc::new(MockUserService {
                result,
                registered: Mutex::new(Vec::new()),
            })
        }

        fn registered(&self) -> Vec<User> {
            self.registered.lock().unwrap().clone()
        }
    }

    impl UserService for MockUserService {
        fn register(&self, user: User) -> Result<String, ServiceError> {
            self.registered.lock().unwrap().push(user);
            self.result.clone()
        }
    }

    #[tokio::test]
    async fn registers_valid_users() {
        // given
        let user = User {
            name: "CJ".to_string(),
        };
        let service = MockUserService::returning(Ok("whatever".to_string()));

        // when
        let response = app(service.clone())
            .oneshot(register_request(user_to_json(&user)))
            .await
            .unwrap();

        // then
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(body_text(response).await, "whatever");
        assert_eq!(service.registered(), vec![user]);
    }

    #[tokio::test]
    async fn returns_400_if_the_body_is_not_a_valid_user() {
        // given
        let service = MockUserService::returning(Ok("whatever".to_string()));

        // when
        let response = app(service.clone())
            .oneshot(register_request("trouble will find me".to_string()))
            .await
            .unwrap();

        // then
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(service.registered().is_empty());
    }

    #[tokio::test]
    async fn returns_500_if_the_service_fails() {
        // given
        let user = User {
            name: "CJ".to_string(),
        };
        let service = MockUserService::returning(Err(ServiceError::Unavailable(
            "couldn't add new user".to_string(),
        )));

        // when
        let response = app(service)
            .oneshot(register_request(user_to_json(&user)))
            .await
            .unwrap();

        // then
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    fn register_request(body: String) -> Request<Body> {
        Request::post("/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap()
    }

    fn user_to_json(user: &User) -> String {
        serde_json::to_string(user).unwrap()
    }

    async fn body_text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}
