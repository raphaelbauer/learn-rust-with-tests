//! A client for a widget API. This is the "before" version: it works, but
//! `create_widget` mixes what it does with how it does it.

use std::time::Duration;

use reqwest::header::CONTENT_TYPE;

/// Talks to the widget API at a base URL such as `http://localhost:8080`.
pub struct WidgetService {
    base_url: String,
    client: reqwest::Client,
}

impl WidgetService {
    pub fn new(base_url: &str) -> Result<WidgetService, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(WidgetService {
            base_url: base_url.to_string(),
            client,
        })
    }

    /// Asks the API to create a widget called `name`.
    pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
        let url = format!("{}/widgets", self.base_url);
        let payload = format!(r#"{{"name": "{name}"}}"#);
        self.client
            .post(url)
            .header(CONTENT_TYPE, "application/json")
            .body(payload)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
