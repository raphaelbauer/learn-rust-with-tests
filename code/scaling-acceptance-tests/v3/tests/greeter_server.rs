mod common;

use std::time::Duration;

use common::start_docker_server;
use scaling_acceptance_tests_v3::adapters::httpserver::driver::Driver;
use scaling_acceptance_tests_v3::specifications::greet_specification;

const PORT: u16 = 8080;

#[tokio::test]
#[ignore = "needs Docker"]
async fn greeter_server_greets_people() {
    // given
    let server = start_docker_server("Dockerfile", PORT).await;
    let port = server.get_host_port_ipv4(PORT).await.unwrap();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .unwrap();
    let driver = Driver {
        base_url: format!("http://localhost:{port}"),
        client,
    };

    // then
    greet_specification(&driver).await;
}
