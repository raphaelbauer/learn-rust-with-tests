use http_server_v1::player_server;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:5000").await?;
    axum::serve(listener, player_server()).await
}
