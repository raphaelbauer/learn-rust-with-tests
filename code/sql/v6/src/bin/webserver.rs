use std::error::Error;
use std::sync::Arc;
use std::{env, process};

use sql_v6::{PostgresPlayerStore, TexasHoldem, alert_when_due, player_server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let Ok(database_url) = env::var("DATABASE_URL") else {
        eprintln!("Please set DATABASE_URL to the PostgreSQL database of the league, like this:");
        eprintln!("DATABASE_URL=postgres://postgres:secret@localhost:5432/postgres");
        process::exit(1);
    };

    let store = Arc::new(PostgresPlayerStore::connect(&database_url).await?);
    let game = Arc::new(TexasHoldem::new(Arc::new(alert_when_due), store.clone()));

    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server(store, game)).await?;
    Ok(())
}
