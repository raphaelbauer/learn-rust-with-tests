# Build stage: compile one of our servers with the full Rust toolchain.
FROM rust:1-slim-trixie AS builder
ARG bin_to_build
WORKDIR /app
COPY . .
RUN cargo build --release --bin scaling-acceptance-tests-v5-${bin_to_build} \
    && cp target/release/scaling-acceptance-tests-v5-${bin_to_build} /app/server

# Final stage: a small image with nothing but the compiled program.
FROM debian:trixie-slim
COPY --from=builder /app/server /usr/local/bin/server
CMD ["server"]
