mod common;

use common::start_docker_server;
use scaling_acceptance_tests_v5::adapters::grpcserver::driver::Driver;
use scaling_acceptance_tests_v5::specifications::{curse_specification, greet_specification};

const PORT: u16 = 50051;

#[tokio::test]
#[ignore = "needs Docker"]
async fn grpc_greeter_server_greets_and_curses_people() {
    // given
    let server = start_docker_server("grpcserver", PORT).await;
    let port = server.get_host_port_ipv4(PORT).await.unwrap();
    let driver = Driver::new(format!("http://localhost:{port}")).unwrap();

    // then
    greet_specification(&driver).await;
    curse_specification(&driver).await;
}
