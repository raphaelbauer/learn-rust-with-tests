use std::time::Duration;

use scaling_acceptance_tests_v2::driver::Driver;
use scaling_acceptance_tests_v2::specifications::greet_specification;
use testcontainers::GenericBuildableImage;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::{AsyncBuilder, AsyncRunner};

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const WORKSPACE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

#[tokio::test]
#[ignore = "needs Docker"]
async fn greeter_server_greets_people() {
    // given
    let image = GenericBuildableImage::new("scaling-acceptance-tests-v2", "latest")
        .with_dockerfile(format!("{CRATE_DIR}/Dockerfile"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v2")
        .build_image()
        .await
        .expect("could not build the image");
    let container = image
        .with_exposed_port(8080.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container");
    let port = container.get_host_port_ipv4(8080).await.unwrap();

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
