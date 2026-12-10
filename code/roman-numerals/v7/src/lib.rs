/// A Roman numeral symbol and the value it stands for.
struct RomanNumeral {
    value: u16,
    symbol: &'static str,
}

/// Every symbol we know about, from the largest value to the smallest.
#[rustfmt::skip]
const ALL_ROMAN_NUMERALS: [RomanNumeral; 5] = [
    RomanNumeral { value: 10, symbol: "X" },
    RomanNumeral { value: 9, symbol: "IX" },
    RomanNumeral { value: 5, symbol: "V" },
    RomanNumeral { value: 4, symbol: "IV" },
    RomanNumeral { value: 1, symbol: "I" },
];

/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(mut arabic: u16) -> String {
    let mut result = String::new();

    for numeral in &ALL_ROMAN_NUMERALS {
        while arabic >= numeral.value {
            result.push_str(numeral.symbol);
            arabic -= numeral.value;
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
            ("10 gets converted to X", 10, "X"),
            ("14 gets converted to XIV", 14, "XIV"),
            ("18 gets converted to XVIII", 18, "XVIII"),
            ("20 gets converted to XX", 20, "XX"),
            ("39 gets converted to XXXIX", 39, "XXXIX"),
        ];

        for (description, arabic, want) in cases {
            let got = convert_to_roman(arabic);

            assert_eq!(got, want, "{description}");
        }
    }
}
