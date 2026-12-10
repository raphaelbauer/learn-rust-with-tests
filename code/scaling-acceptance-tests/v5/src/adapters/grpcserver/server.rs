//! Answers gRPC calls by asking our domain code.

use tonic::{Request, Response, Status};

use super::proto::greeter_server::{self, GreeterServer};
use super::proto::{CurseReply, CurseRequest, GreetReply, GreetRequest};
use crate::domain::interactions;

/// Our implementation of the `Greeter` service from `greet.proto`.
pub struct GreetServer;

impl GreetServer {
    /// Wraps the service so tonic can serve it.
    pub fn service() -> GreeterServer<GreetServer> {
        GreeterServer::new(GreetServer)
    }
}

#[tonic::async_trait]
impl greeter_server::Greeter for GreetServer {
    async fn greet(&self, request: Request<GreetRequest>) -> Result<Response<GreetReply>, Status> {
        let name = request.into_inner().name;
        Ok(Response::new(GreetReply {
            message: interactions::greet(&name),
        }))
    }

    async fn curse(&self, request: Request<CurseRequest>) -> Result<Response<CurseReply>, Status> {
        let name = request.into_inner().name;
        Ok(Response::new(CurseReply {
            message: interactions::curse(&name),
        }))
    }
}
