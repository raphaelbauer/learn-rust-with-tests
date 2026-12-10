use axum::{Router, routing::get};
use dependency_injection_v2::greet;
use tokio::net::TcpListener;

/// Answers every request with a greeting.
async fn greeter_handler() -> String {
    let mut body = Vec::new();
    // A Vec<u8> grows as needed, so writing into it can't fail.
    greet(&mut body, "world").expect("writing to a Vec<u8> never fails");
    // `greet` only writes text, and Rust text is always valid UTF-8.
    String::from_utf8(body).expect("a greeting is valid UTF-8")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/", get(greeter_handler));
    let listener = TcpListener::bind("127.0.0.1:5001").await?;

    println!("listening on http://127.0.0.1:5001");
    axum::serve(listener, app).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn greets_the_world() {
        assert_eq!(greeter_handler().await, "Hello, world");
    }
}
