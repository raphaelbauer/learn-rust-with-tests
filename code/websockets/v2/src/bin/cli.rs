use std::io;
use std::sync::Arc;

use tokio::sync::mpsc;
use websockets_v2::{Cli, FileSystemPlayerStore, TexasHoldem, alert_when_due};

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store));
    let (alerts_to, mut alerts) = mpsc::unbounded_channel();

    tokio::spawn(async move {
        while let Some(alert) = alerts.recv().await {
            println!("{alert}");
        }
    });

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    // Reading from the terminal blocks, so it runs on a thread made for blocking work.
    tokio::task::spawn_blocking(move || {
        Cli::new(io::stdin().lock(), io::stdout(), alerts_to, game).play_poker()
    })
    .await?
}
