//! Greeting over gRPC: the server side (`server`) and the client side (`driver`).

pub mod driver;
pub mod server;

/// Code generated from `proto/greet.proto` by `build.rs`.
pub mod proto {
    tonic::include_proto!("greet");
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;
    use tonic::transport::Server;
    use tonic::transport::server::TcpIncoming;

    use super::{driver::Driver, server::GreetServer};
    use crate::specifications::{curse_specification, greet_specification};

    #[tokio::test]
    async fn greets_and_curses_people_over_grpc() {
        // given
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(
            Server::builder()
                .add_service(GreetServer::service())
                .serve_with_incoming(TcpIncoming::from(listener)),
        );
        let driver = Driver::new(addr).unwrap();

        // then
        greet_specification(&driver).await;
        curse_specification(&driver).await;
    }
}
