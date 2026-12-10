use std::io;
use std::sync::Arc;

use time_v1::{Cli, FileSystemPlayerStore, print_alerts_to};

const DB_FILE_NAME: &str = "game.db.json";

#[tokio::main]
async fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);
    let alerter = Arc::new(print_alerts_to(io::stdout()));

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    // Reading from the terminal blocks, so it runs on a thread made for blocking work.
    tokio::task::spawn_blocking(move || Cli::new(store, io::stdin().lock(), alerter).play_poker())
        .await?
}
