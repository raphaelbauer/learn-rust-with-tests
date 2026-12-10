use std::collections::HashMap;

/// Maps words to their definitions.
#[derive(Debug)]
pub struct Dictionary(HashMap<String, String>);

impl Dictionary {
    /// Looks up the definition of `word`.
    pub fn search(&self, word: &str) -> &str {
        &self.0[word]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_word() {
        let dictionary = dictionary_with("test", "this is just a test");

        let got = dictionary.search("test");

        assert_eq!(got, "this is just a test");
    }

    fn dictionary_with(word: &str, definition: &str) -> Dictionary {
        Dictionary(HashMap::from([(word.to_string(), definition.to_string())]))
    }
}
