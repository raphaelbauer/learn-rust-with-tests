use std::io::{self, Write};

/// Writes a greeting for `name` to `writer`.
///
/// `writer` can be anything that implements [`Write`]: standard output, a file, a network
/// connection or, in tests, a `Vec<u8>`.
pub fn greet(writer: &mut impl Write, name: &str) -> io::Result<()> {
    write!(writer, "Hello, {name}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn greets_a_person() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();

        // when
        greet(&mut buffer, "Chris")?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "Hello, Chris");
        Ok(())
    }
}
