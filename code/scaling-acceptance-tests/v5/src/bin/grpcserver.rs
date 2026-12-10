use scaling_acceptance_tests_v5::adapters::grpcserver::server::GreetServer;
use tokio::net::TcpListener;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:50051").await?;
    println!("listening on {}", listener.local_addr()?);

    Server::builder()
        .add_service(GreetServer::service())
        .serve_with_incoming(TcpIncoming::from(listener))
        .await?;
    Ok(())
}
