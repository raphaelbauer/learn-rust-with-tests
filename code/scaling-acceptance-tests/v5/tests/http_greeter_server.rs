mod common;

use std::time::Duration;

use common::start_docker_server;
use scaling_acceptance_tests_v5::adapters::httpserver::driver::Driver;
use scaling_acceptance_tests_v5::specifications::{curse_specification, greet_specification};

const PORT: u16 = 8080;

#[tokio::test]
#[ignore = "needs Docker"]
async fn http_greeter_server_greets_and_curses_people() {
    // given
    let server = start_docker_server("httpserver", PORT).await;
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
    curse_specification(&driver).await;
}
