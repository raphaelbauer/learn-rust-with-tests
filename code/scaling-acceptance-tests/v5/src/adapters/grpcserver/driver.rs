//! Translates the specifications' language into gRPC calls.

use tonic::transport::Channel;

use super::proto::greeter_client::GreeterClient;
use super::proto::{CurseRequest, GreetRequest};
use crate::specifications::{DriverError, Greeter, MeanGreeter};

/// Drives our system through its gRPC API.
pub struct Driver {
    client: GreeterClient<Channel>,
}

impl Driver {
    /// Creates a driver for the server at `addr`, e.g. `http://localhost:50051`.
    ///
    /// It connects on first use and then keeps reusing the connection.
    /// Must be called from inside a tokio runtime.
    pub fn new(addr: String) -> Result<Driver, DriverError> {
        let channel = Channel::from_shared(addr)?.connect_lazy();
        Ok(Driver {
            client: GreeterClient::new(channel),
        })
    }
}

impl Greeter for Driver {
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        let request = GreetRequest {
            name: name.to_string(),
        };
        // Clients are cheap to clone, and they all share one connection.
        let reply = self.client.clone().greet(request).await?;
        Ok(reply.into_inner().message)
    }
}

impl MeanGreeter for Driver {
    async fn curse(&self, name: &str) -> Result<String, DriverError> {
        let request = CurseRequest {
            name: name.to_string(),
        };
        let reply = self.client.clone().curse(request).await?;
        Ok(reply.into_inner().message)
    }
}
