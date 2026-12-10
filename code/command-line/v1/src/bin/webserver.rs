use std::fs::OpenOptions;
use std::sync::Arc;

use command_line_v1::{FileSystemPlayerStore, player_server};
use tokio::net::TcpListener;

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let database = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(DB_FILE_NAME)?;
    let store = Arc::new(FileSystemPlayerStore::new(database)?);

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store)).await
}
