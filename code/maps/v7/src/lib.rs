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
    /// The word you tried to add is already in the dictionary.
    WordExists,
    /// The word you tried to change or delete is not in the dictionary.
    WordDoesNotExist,
}

impl fmt::Display for DictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            DictionaryError::NotFound => "the word is not in the dictionary",
            DictionaryError::WordExists => "the word is already in the dictionary",
            DictionaryError::WordDoesNotExist => {
                "cannot change a word that is not in the dictionary"
            }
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

    /// Adds a new `word` with its `definition`. Existing words are left alone.
    pub fn add(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
        if self.0.contains_key(word) {
            return Err(DictionaryError::WordExists);
        }

        self.0.insert(word.to_string(), definition.to_string());
        Ok(())
    }

    /// Changes the definition of a word that is already in the dictionary.
    pub fn update(&mut self, word: &str, definition: &str) -> Result<(), DictionaryError> {
        match self.0.get_mut(word) {
            Some(existing) => {
                *existing = definition.to_string();
                Ok(())
            }
            None => Err(DictionaryError::WordDoesNotExist),
        }
    }

    /// Removes `word` from the dictionary.
    pub fn delete(&mut self, word: &str) -> Result<(), DictionaryError> {
        match self.0.remove(word) {
            Some(_) => Ok(()),
            None => Err(DictionaryError::WordDoesNotExist),
        }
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
    fn adds_a_new_word() {
        // given
        let mut dictionary = Dictionary::default();
        let word = "test";
        let definition = "this is just a test";

        // when
        let result = dictionary.add(word, definition);

        // then
        assert_eq!(result, Ok(()));
        assert_definition(&dictionary, word, definition);
    }

    #[test]
    fn does_not_overwrite_an_existing_word() {
        // given
        let word = "test";
        let definition = "this is just a test";
        let mut dictionary = dictionary_with(word, definition);

        // when
        let result = dictionary.add(word, "new test");

        // then
        assert_eq!(result, Err(DictionaryError::WordExists));
        assert_definition(&dictionary, word, definition);
    }

    #[test]
    fn updates_an_existing_word() {
        // given
        let word = "test";
        let mut dictionary = dictionary_with(word, "this is just a test");
        let new_definition = "new definition";

        // when
        let result = dictionary.update(word, new_definition);

        // then
        assert_eq!(result, Ok(()));
        assert_definition(&dictionary, word, new_definition);
    }

    #[test]
    fn refuses_to_update_an_unknown_word() {
        // given
        let mut dictionary = Dictionary::default();

        // when
        let result = dictionary.update("test", "this is just a test");

        // then
        assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
    }

    #[test]
    fn deletes_an_existing_word() {
        // given
        let word = "test";
        let mut dictionary = dictionary_with(word, "test definition");

        // when
        let result = dictionary.delete(word);

        // then
        assert_eq!(result, Ok(()));
        assert_eq!(dictionary.search(word), Err(DictionaryError::NotFound));
    }

    #[test]
    fn refuses_to_delete_an_unknown_word() {
        // given
        let mut dictionary = Dictionary::default();

        // when
        let result = dictionary.delete("test");

        // then
        assert_eq!(result, Err(DictionaryError::WordDoesNotExist));
    }

    #[test]
    fn errors_explain_what_went_wrong() {
        assert_eq!(
            DictionaryError::NotFound.to_string(),
            "the word is not in the dictionary"
        );
        assert_eq!(
            DictionaryError::WordExists.to_string(),
            "the word is already in the dictionary"
        );
        assert_eq!(
            DictionaryError::WordDoesNotExist.to_string(),
            "cannot change a word that is not in the dictionary"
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
