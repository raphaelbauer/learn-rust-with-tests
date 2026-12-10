//! Specifications describe what the system does, without saying how anyone
//! talks to it. Any driver that implements [`Greeter`] can run them.

/// Whatever goes wrong inside a driver: a network error, a bad response, ...
pub type DriverError = Box<dyn std::error::Error + Send + Sync>;

/// Something that can greet. Drivers implement this for one way of talking to the system.
pub trait Greeter {
    fn greet(&self, name: &str) -> impl Future<Output = Result<String, DriverError>> + Send;
}

/// Checks that `greeter` greets people by name.
///
/// This is test code: it panics when the system misbehaves.
pub async fn greet_specification(greeter: &impl Greeter) {
    let got = greeter.greet("Mike").await.expect("greeting failed");
    assert_eq!(got, "Hello, Mike");
}

/// Turns a plain greeting function into a [`Greeter`], so the specifications
/// can run against our domain code directly.
pub struct GreetAdapter<F>(pub F);

impl<F> Greeter for GreetAdapter<F>
where
    F: Fn(&str) -> String + Sync,
{
    async fn greet(&self, name: &str) -> Result<String, DriverError> {
        Ok((self.0)(name))
    }
}
