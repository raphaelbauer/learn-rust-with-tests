use std::sync::Arc;

use http_handlers_revisited_v3::{InMemoryUserService, app};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let service = Arc::new(InMemoryUserService::default());
    let listener = TcpListener::bind("127.0.0.1:8000").await?;

    axum::serve(listener, app(service)).await
}
