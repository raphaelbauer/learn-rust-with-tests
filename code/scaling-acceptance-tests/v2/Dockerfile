# Build stage: compile the server with the full Rust toolchain.
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin scaling-acceptance-tests-v2-httpserver

# Final stage: a small image with nothing but the compiled program.
FROM debian:trixie-slim
COPY --from=builder /app/target/release/scaling-acceptance-tests-v2-httpserver /usr/local/bin/greeter
EXPOSE 8080
CMD ["greeter"]
