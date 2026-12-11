use std::error::Error;
use std::sync::Arc;
use std::{env, io, process};

use sql_v6::{Cli, PostgresPlayerStore, TexasHoldem, alert_when_due};
use tokio::io::BufReader;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let Ok(database_url) = env::var("DATABASE_URL") else {
        eprintln!("Please set DATABASE_URL to the PostgreSQL database of the league, like this:");
        eprintln!("DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres");
        process::exit(1);
    };

    let store = Arc::new(PostgresPlayerStore::connect(&database_url).await?);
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
        .await?;
    Ok(())
}
