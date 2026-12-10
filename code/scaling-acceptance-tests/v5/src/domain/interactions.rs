//! The ways our service interacts with people.

/// Greets `name`, or the whole world if we don't know who is there.
pub fn greet(name: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };
    format!("Hello, {name}")
}

/// Tells `name` where to go.
pub fn curse(name: &str) -> String {
    format!("Go to hell, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specifications::{
        CurseAdapter, GreetAdapter, curse_specification, greet_specification,
    };

    #[tokio::test]
    async fn greets_people_by_name() {
        greet_specification(&GreetAdapter(greet)).await;
    }

    #[test]
    fn greets_the_world_when_the_name_is_empty() {
        assert_eq!(greet(""), "Hello, World");
    }

    #[tokio::test]
    async fn curses_people_by_name() {
        curse_specification(&CurseAdapter(curse)).await;
    }
}
