//! Translates the specifications' language into HTTP calls.

use crate::specifications::{DriverError, Greeter};

/// Drives our system through its HTTP API.
pub struct Driver {
    pub base_url: String,
    pub client: reqwest::Client,
}

impl Greeter for Driver {
    async fn greet(&self) -> Result<String, DriverError> {
        let url = format!("{}/greet", self.base_url);
        let response = self.client.get(url).send().await?;
        Ok(response.text().await?)
    }
}
