mod common;

use common::start_docker_server;
use scaling_acceptance_tests_v4::adapters::grpcserver::driver::Driver;
use scaling_acceptance_tests_v4::specifications::greet_specification;

const PORT: u16 = 50051;

#[tokio::test]
#[ignore = "needs Docker"]
async fn grpc_greeter_server_greets_people() {
    // given
    let server = start_docker_server("grpcserver", PORT).await;
    let port = server.get_host_port_ipv4(PORT).await.unwrap();
    let driver = Driver::new(format!("http://localhost:{port}")).unwrap();

    // then
    greet_specification(&driver).await;
}
