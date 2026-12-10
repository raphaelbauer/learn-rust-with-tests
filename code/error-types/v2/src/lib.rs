use std::error::Error;
use std::fmt;

use reqwest::StatusCode;

/// The server answered, but not with 200 OK.
#[derive(Debug, PartialEq)]
pub struct BadStatusError {
    pub url: String,
    pub status: StatusCode,
}

impl fmt::Display for BadStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "did not get 200 from {}, got {}", self.url, self.status)
    }
}

impl Error for BadStatusError {}

/// Fetches `url` and returns the body, but only if the server answers 200 OK.
pub async fn dumb_getter(url: &str) -> Result<String, Box<dyn Error>> {
    let response = reqwest::get(url)
        .await
        .map_err(|err| format!("problem fetching from {url}: {err}"))?;

    if response.status() != StatusCode::OK {
        return Err(Box::new(BadStatusError {
            url: url.to_string(),
            status: response.status(),
        }));
    }

    let body = response.text().await?;

    Ok(body)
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
        let got = err
            .downcast_ref::<BadStatusError>()
            .unwrap_or_else(|| panic!("expected a BadStatusError, got {err:?}"));
        let want = BadStatusError {
            url,
            status: StatusCode::IM_A_TEAPOT,
        };
        assert_eq!(got, &want);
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
