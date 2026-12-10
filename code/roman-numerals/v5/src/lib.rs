/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(mut arabic: u16) -> String {
    let mut result = String::new();

    while arabic > 0 {
        match arabic {
            5.. => {
                result.push('V');
                arabic -= 5;
            }
            4 => {
                result.push_str("IV");
                arabic -= 4;
            }
            _ => {
                result.push('I');
                arabic -= 1;
            }
        }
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
            ("5 gets converted to V", 5, "V"),
        ];

        for (description, arabic, want) in cases {
            let got = convert_to_roman(arabic);

            assert_eq!(got, want, "{description}");
        }
    }
}
