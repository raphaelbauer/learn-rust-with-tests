const SPANISH: &str = "Spanish";
const FRENCH: &str = "French";

const ENGLISH_HELLO_PREFIX: &str = "Hello, ";
const SPANISH_HELLO_PREFIX: &str = "Hola, ";
const FRENCH_HELLO_PREFIX: &str = "Bonjour, ";

/// Greets `name` in the given `language`.
///
/// An empty name greets the whole world. Unknown languages fall back to English.
pub fn hello(name: &str, language: &str) -> String {
    let name = if name.is_empty() { "World" } else { name };

    format!("{}{name}", greeting_prefix(language))
}

fn greeting_prefix(language: &str) -> &'static str {
    match language {
        SPANISH => SPANISH_HELLO_PREFIX,
        FRENCH => FRENCH_HELLO_PREFIX,
        _ => ENGLISH_HELLO_PREFIX,
    }
}

fn main() {
    println!("{}", hello("world", ""));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello_to_people() {
        let got = hello("Chris", "");

        assert_correct_message(&got, "Hello, Chris");
    }

    #[test]
    fn says_hello_world_when_an_empty_string_is_supplied() {
        let got = hello("", "");

        assert_correct_message(&got, "Hello, World");
    }

    #[test]
    fn says_hello_in_spanish() {
        let got = hello("Elodie", "Spanish");

        assert_correct_message(&got, "Hola, Elodie");
    }

    #[test]
    fn says_hello_in_french() {
        let got = hello("Lauren", "French");

        assert_correct_message(&got, "Bonjour, Lauren");
    }

    #[track_caller]
    fn assert_correct_message(got: &str, want: &str) {
        assert_eq!(got, want);
    }
}
