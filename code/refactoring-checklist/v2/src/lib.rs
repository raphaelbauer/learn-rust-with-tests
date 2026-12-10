//! A client for a widget API. This is the "after" version: the same behaviour,
//! refactored so that `create_widget` reads as what it does.

use std::time::Duration;

use reqwest::header::CONTENT_TYPE;

/// Talks to the widget API at a base URL such as `http://localhost:8080`.
pub struct WidgetService {
    client: reqwest::Client,
    create_widget_url: String,
}

impl WidgetService {
    pub fn new(base_url: &str) -> Result<WidgetService, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(WidgetService {
            client,
            create_widget_url: format!("{base_url}/widgets"),
        })
    }

    /// Asks the API to create a widget called `name`.
    pub async fn create_widget(&self, name: &str) -> Result<(), reqwest::Error> {
        self.client
            .post(&self.create_widget_url)
            .header(CONTENT_TYPE, "application/json")
            .body(create_widget_payload(name))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}

fn create_widget_payload(name: &str) -> String {
    format!(r#"{{"name": "{name}"}}"#)
}
