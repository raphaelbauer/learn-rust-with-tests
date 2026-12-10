use std::sync::Arc;

use http_server_v5::{InMemoryPlayerStore, player_server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let store = Arc::new(InMemoryPlayerStore::new());
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
