/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(mut arabic: u16) -> String {
    let mut result = String::new();

    while arabic > 0 {
        match arabic {
            9.. => {
                result.push_str("IX");
                arabic -= 9;
            }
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
            ("6 gets converted to VI", 6, "VI"),
            ("7 gets converted to VII", 7, "VII"),
            ("8 gets converted to VIII", 8, "VIII"),
            ("9 gets converted to IX", 9, "IX"),
        ];

        for (description, arabic, want) in cases {
            let got = convert_to_roman(arabic);

            assert_eq!(got, want, "{description}");
        }
    }
}
