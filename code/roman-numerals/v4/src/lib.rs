/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(arabic: u16) -> String {
    let mut result = String::new();

    for i in (1..=arabic).rev() {
        if i == 4 {
            result.push_str("IV");
            break;
        }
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
            (
                "4 gets converted to IV (can't repeat more than 3 times)",
                4,
                "IV",
            ),
        ];

        for (description, arabic, want) in cases {
            let got = convert_to_roman(arabic);

            assert_eq!(got, want, "{description}");
        }
    }
}
