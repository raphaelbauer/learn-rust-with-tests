use std::error::Error;
use std::fmt;

use reqwest::StatusCode;

/// Everything that can go wrong in [`dumb_getter`].
#[derive(Debug)]
pub enum DumbGetterError {
    /// The request failed before we got a response: a bad URL, a refused
    /// connection, a broken body, …
    Fetch { url: String, source: reqwest::Error },
    /// The server answered, but not with 200 OK.
    BadStatus { url: String, status: StatusCode },
}

impl fmt::Display for DumbGetterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DumbGetterError::Fetch { url, .. } => write!(f, "problem fetching from {url}"),
            DumbGetterError::BadStatus { url, status } => {
                write!(f, "did not get 200 from {url}, got {status}")
            }
        }
    }
}

impl Error for DumbGetterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DumbGetterError::Fetch { source, .. } => Some(source),
            DumbGetterError::BadStatus { .. } => None,
        }
    }
}

/// Fetches `url` and returns the body, but only if the server answers 200 OK.
pub async fn dumb_getter(url: &str) -> Result<String, DumbGetterError> {
    let fetch_error = |source| DumbGetterError::Fetch {
        url: url.to_string(),
        source,
    };

    let response = reqwest::get(url).await.map_err(fetch_error)?;

    if response.status() != StatusCode::OK {
        return Err(DumbGetterError::BadStatus {
            url: url.to_string(),
            status: response.status(),
        });
    }

    response.text().await.map_err(fetch_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::routing::get;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn returns_an_error_when_the_status_is_not_200() {
        // given
        let url = spawn_server(StatusCode::IM_A_TEAPOT).await;

        // when
        let err = dumb_getter(&url).await.unwrap_err();

        // then
        match err {
            DumbGetterError::BadStatus {
                url: got_url,
                status,
            } => {
                assert_eq!(got_url, url);
                assert_eq!(status, StatusCode::IM_A_TEAPOT);
            }
            other => panic!("expected a BadStatus error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn returns_a_fetch_error_when_the_request_cannot_be_sent() {
        let err = dumb_getter("not a url").await.unwrap_err();

        assert!(
            matches!(err, DumbGetterError::Fetch { .. }),
            "expected a Fetch error, got {err:?}"
        );
    }

    #[tokio::test]
    async fn keeps_the_original_error_as_the_source() {
        let err = dumb_getter("not a url").await.unwrap_err();

        let source = err.source().expect("a Fetch error should have a source");
        assert!(source.is::<reqwest::Error>(), "got {source:?}");
    }

    /// Starts a server on a random free port that answers every request with
    /// `status`, and returns its URL.
    async fn spawn_server(status: StatusCode) -> String {
        let app = Router::new().route("/", get(move || async move { status }));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        format!("http://{address}")
    }
}
