//! The ways our service interacts with people.

/// Greets `name`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specifications::{GreetAdapter, greet_specification};

    #[tokio::test]
    async fn greets_people_by_name() {
        greet_specification(&GreetAdapter(greet)).await;
    }
}
