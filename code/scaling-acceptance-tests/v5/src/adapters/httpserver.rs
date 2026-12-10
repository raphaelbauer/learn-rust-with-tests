//! Greeting over HTTP: the server side (`handler`) and the client side (`driver`).

pub mod driver;
pub mod handler;

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::{driver::Driver, handler};
    use crate::specifications::{curse_specification, greet_specification};

    #[tokio::test]
    async fn greets_and_curses_people_over_http() {
        // given
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async { axum::serve(listener, handler::router()).await });
        let driver = Driver {
            base_url,
            client: reqwest::Client::new(),
        };

        // then
        greet_specification(&driver).await;
        curse_specification(&driver).await;
    }
}
