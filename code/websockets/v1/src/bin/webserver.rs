use std::io;
use std::sync::Arc;

use tokio::net::TcpListener;
use websockets_v1::{FileSystemPlayerStore, player_server};

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
