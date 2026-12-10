use std::io::{self, Write};

const FINAL_WORD: &str = "Go!";
const COUNTDOWN_START: u32 = 3;

/// Writes a countdown to `out`.
pub fn countdown(out: &mut impl Write) -> io::Result<()> {
    for i in (1..=COUNTDOWN_START).rev() {
        writeln!(out, "{i}")?;
    }

    write!(out, "{FINAL_WORD}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn prints_3_2_1_go() -> Result<(), Box<dyn Error>> {
        // given
        let mut buffer = Vec::new();

        // when
        countdown(&mut buffer)?;

        // then
        let got = String::from_utf8(buffer)?;
        assert_eq!(got, "3\n2\n1\nGo!");
        Ok(())
    }
}
