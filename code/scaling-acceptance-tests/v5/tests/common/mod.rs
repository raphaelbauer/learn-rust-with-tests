//! Runs our servers in Docker containers, so the acceptance tests can treat
//! them exactly like the images we would ship.

use testcontainers::core::{BuildImageOptions, IntoContainerPort, WaitFor};
use testcontainers::runners::{AsyncBuilder, AsyncRunner};
use testcontainers::{ContainerAsync, GenericBuildableImage, GenericImage};

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const WORKSPACE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

/// Builds an image for the binary `bin_to_build` (`"httpserver"` or
/// `"grpcserver"`), starts it and waits until the server inside is
/// listening. The container is removed when the value is dropped.
pub async fn start_docker_server(bin_to_build: &str, port: u16) -> ContainerAsync<GenericImage> {
    let image_name = format!("scaling-acceptance-tests-v5-{bin_to_build}");
    let options = BuildImageOptions::new().with_build_arg("bin_to_build", bin_to_build);

    GenericBuildableImage::new(image_name, "latest")
        .with_dockerfile(format!("{CRATE_DIR}/Dockerfile"))
        .with_file(format!("{WORKSPACE_DIR}/Cargo.toml"), "Cargo.toml")
        .with_file(format!("{WORKSPACE_DIR}/Cargo.lock"), "Cargo.lock")
        .with_file(CRATE_DIR, "code/scaling-acceptance-tests/v5")
        .build_image_with(options)
        .await
        .expect("could not build the image")
        .with_exposed_port(port.tcp())
        .with_wait_for(WaitFor::message_on_stdout("listening on"))
        .start()
        .await
        .expect("could not start the container")
}
