use std::io;
use std::sync::Arc;

use time_paused_clock_v3::{FileSystemPlayerStore, player_server};
use tokio::net::TcpListener;

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
