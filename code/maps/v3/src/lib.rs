use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Maps words to their definitions.
#[derive(Debug, Default)]
pub struct Dictionary(HashMap<String, String>);

/// Everything that can go wrong when using a [`Dictionary`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryError {
    /// The word you searched for is not in the dictionary.
    NotFound,
}

impl fmt::Display for DictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            DictionaryError::NotFound => "the word is not in the dictionary",
        };
        f.write_str(message)
    }
}

impl Error for DictionaryError {}

impl Dictionary {
    /// Looks up the definition of `word`.
    pub fn search(&self, word: &str) -> Result<&str, DictionaryError> {
        match self.0.get(word) {
            Some(definition) => Ok(definition),
            None => Err(DictionaryError::NotFound),
        }
    }

    /// Adds `word` with its `definition`.
    pub fn add(&mut self, word: &str, definition: &str) {
        self.0.insert(word.to_string(), definition.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_known_word() {
        let dictionary = dictionary_with("test", "this is just a test");

        let got = dictionary.search("test");

        assert_eq!(got, Ok("this is just a test"));
    }

    #[test]
    fn reports_an_unknown_word() {
        let dictionary = dictionary_with("test", "this is just a test");

        let got = dictionary.search("unknown");

        assert_eq!(got, Err(DictionaryError::NotFound));
    }

    #[test]
    fn adds_a_word() {
        // given
        let mut dictionary = Dictionary::default();
        let word = "test";
        let definition = "this is just a test";

        // when
        dictionary.add(word, definition);

        // then
        assert_definition(&dictionary, word, definition);
    }

    #[test]
    fn errors_explain_what_went_wrong() {
        assert_eq!(
            DictionaryError::NotFound.to_string(),
            "the word is not in the dictionary"
        );
    }

    fn dictionary_with(word: &str, definition: &str) -> Dictionary {
        Dictionary(HashMap::from([(word.to_string(), definition.to_string())]))
    }

    #[track_caller]
    fn assert_definition(dictionary: &Dictionary, word: &str, definition: &str) {
        assert_eq!(dictionary.search(word), Ok(definition));
    }
}
