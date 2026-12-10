//! Specifications describe what the system does, without saying how anyone
//! talks to it. Any driver that implements [`Greeter`] can run them.

/// Whatever goes wrong inside a driver: a network error, a bad response, ...
pub type DriverError = Box<dyn std::error::Error + Send + Sync>;

/// Something that can greet. Drivers implement this for one way of talking to the system.
pub trait Greeter {
    fn greet(&self) -> impl Future<Output = Result<String, DriverError>> + Send;
}

/// Checks that `greeter` says hello to the world.
///
/// This is test code: it panics when the system misbehaves.
pub async fn greet_specification(greeter: &impl Greeter) {
    let got = greeter.greet().await.expect("greeting failed");
    assert_eq!(got, "Hello, world");
}
