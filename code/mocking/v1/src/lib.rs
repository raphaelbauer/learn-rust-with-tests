use std::io::{self, Write};

/// Writes a countdown to `out`.
pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    write!(out, "3")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn prints_3() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();

        // when
        countdown(&mut buffer)?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "3");
        Ok(())
    }
}
