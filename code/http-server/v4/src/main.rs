use std::sync::Arc;

use http_server_v4::{PlayerStore, player_server};
use tokio::net::TcpListener;

/// A placeholder store until we have a real one.
struct InMemoryPlayerStore;

impl PlayerStore for InMemoryPlayerStore {
    fn get_player_score(&self, _name: &str) -> Option<u32> {
        Some(123)
    }

    fn record_win(&self, _name: &str) {}
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let store = Arc::new(InMemoryPlayerStore);
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
