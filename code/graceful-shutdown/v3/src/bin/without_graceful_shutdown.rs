//! The same server, minus the graceful shutdown. Kept around so the
//! acceptance tests can show what goes wrong without it.

use std::env;

use graceful_shutdown_v3::app;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    println!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app()).await
}
