use std::io;
use std::sync::Arc;

use sql_v5::{Cli, FileSystemPlayerStore, TexasHoldem, alert_when_due};
use tokio::io::BufReader;
use tokio::sync::mpsc;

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

    let stdin = BufReader::new(tokio::io::stdin());
    Cli::new(stdin, io::stdout(), alerts_to, game)
        .play_poker()
        .await
}
