//! Generates the gRPC client and server code from `proto/greet.proto`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Use the protoc binary that ships with protoc-bin-vendored, so nobody
    // has to install the Protocol Buffers compiler.
    let mut config = tonic_prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path()?);

    tonic_prost_build::configure().compile_with_config(
        config,
        &["proto/greet.proto"],
        &["proto"],
    )?;
    Ok(())
}
