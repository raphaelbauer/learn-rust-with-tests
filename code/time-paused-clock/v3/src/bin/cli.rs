use std::io;
use std::sync::Arc;

use time_paused_clock_v3::{Cli, FileSystemPlayerStore, TexasHoldem, blind_alerts};

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let (alerter, mut alerts) = blind_alerts();
    let game = Arc::new(TexasHoldem::new(Arc::new(alerter), store));

    tokio::spawn(async move {
        while let Some(alert) = alerts.recv().await {
            println!("{alert}");
        }
    });

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    // Reading from the terminal blocks, so it runs on a thread made for blocking work.
    tokio::task::spawn_blocking(move || {
        Cli::new(io::stdin().lock(), io::stdout(), game).play_poker()
    })
    .await?
}
