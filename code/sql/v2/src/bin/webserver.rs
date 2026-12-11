use std::io;
use std::sync::Arc;

use sql_v2::{FileSystemPlayerStore, TexasHoldem, alert_when_due, player_server};
use tokio::net::TcpListener;

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store, game)).await
}
