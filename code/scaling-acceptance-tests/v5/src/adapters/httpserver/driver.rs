//! Translates the specifications' language into HTTP calls.

use reqwest::Url;

use super::handler::{CURSE_PATH, GREET_PATH};
use crate::specifications::{DriverError, Greeter, MeanGreeter};

/// Drives our system through its HTTP API.
pub struct Driver {
    pub base_url: String,
    pub client: reqwest::Client,
}

impl Driver {
    async fn get_text(&self, path: &str, name: &str) -> Result<String, DriverError> {
        let url = Url::parse_with_params(&format!("{}{path}", self.base_url), [("name", name)])?;
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        self.get_text(GREET_PATH, name).await
    }
}

impl MeanGreeter for Driver {
    async fn curse(&self, name: &str) -> Result<String, DriverError> {
        self.get_text(CURSE_PATH, name).await
    }
}
