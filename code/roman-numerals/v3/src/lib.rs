/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(arabic: u16) -> String {
    let mut result = String::new();

    for _ in 0..arabic {
        result.push('I');
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_arabic_numbers_to_roman_numerals() {
        let cases = [
            ("1 gets converted to I", 1, "I"),
            ("2 gets converted to II", 2, "II"),
            ("3 gets converted to III", 3, "III"),
        ];

        for (description, arabic, want) in cases {
            let got = convert_to_roman(arabic);

            assert_eq!(got, want, "{description}");
        }
    }
}
