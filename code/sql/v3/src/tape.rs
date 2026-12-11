//! A file that is always written from the start, like recording over a tape.

use std::fs::File;
use std::io::{self, Seek, Write};

/// Wraps a file so that every write replaces everything that was in it.
pub struct Tape {
    file: File,
}

impl Tape {
    pub fn new(file: File) -> Self {
        Tape { file }
    }

    /// Replaces the whole contents of the file with `contents`.
    pub fn rewrite(&mut self, contents: &[u8]) -> io::Result<()> {
        self.file.set_len(0)?;
        self.file.rewind()?;
        self.file.write_all(contents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    #[test]
    fn rewrite_replaces_everything_in_the_file() {
        // given
        let file = NamedTempFile::new().unwrap();
        fs::write(file.path(), "12345").unwrap();
        let mut tape = Tape::new(file.reopen().unwrap());

        // when
        tape.rewrite(b"abc").unwrap();

        // then
        assert_eq!(fs::read_to_string(file.path()).unwrap(), "abc");
    }
}
