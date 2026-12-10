//! Runs our servers in Docker containers, so the acceptance tests can treat
//! them exactly like the images we would ship.

use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::{AsyncBuilder, AsyncRunner};
use testcontainers::{ContainerAsync, GenericBuildableImage, GenericImage};

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const WORKSPACE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

/// Builds an image from `dockerfile`, starts it and waits until the server
/// inside is listening. The container is removed when the value is dropped.
pub async fn start_docker_server(dockerfile: &str, port: u16) -> ContainerAsync<GenericImage> {
    GenericBuildableImage::new("scaling-acceptance-tests-v3", "latest")
        .with_dockerfile(format!("{CRATE_DIR}/{dockerfile}"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v3")
        .build_image()
        .await
        .expect("could not build the image")
        .with_exposed_port(port.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container")
}
