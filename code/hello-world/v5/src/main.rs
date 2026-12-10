const ENGLISH_HELLO_PREFIX: &str = "Hello, ";

fn hello(name: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    format!("{ENGLISH_HELLO_PREFIX}{name}")
}

fn main() {
    println!("{}", hello("world"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello_to_people() {
        let got = hello("Chris");

        assert_correct_message(&got, "Hello, Chris");
    }

    #[test]
    fn says_hello_world_when_an_empty_string_is_supplied() {
        let got = hello("");

        assert_correct_message(&got, "Hello, World");
    }

    #[track_caller]
    fn assert_correct_message(got: &str, want: &str) {
        assert_eq!(got, want);
    }
}
