//! Translates the specifications' language into HTTP calls.

use reqwest::Url;

use crate::specifications::{DriverError, Greeter};

/// Drives our system through its HTTP API.
pub struct Driver {
    pub base_url: String,
    pub client: reqwest::Client,
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        let url = Url::parse_with_params(&format!("{}/greet", self.base_url), [("name", name)])?;
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}
