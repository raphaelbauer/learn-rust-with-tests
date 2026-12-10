/// A Roman numeral symbol and the value it stands for.
struct RomanNumeral {
    value: u16,
    symbol: &'static str,
}

/// Every symbol we know about, from the largest value to the smallest.
#[rustfmt::skip]
const ALL_ROMAN_NUMERALS: [RomanNumeral; 13] = [
    RomanNumeral { value: 1000, symbol: "M" },
    RomanNumeral { value: 900, symbol: "CM" },
    RomanNumeral { value: 500, symbol: "D" },
    RomanNumeral { value: 400, symbol: "CD" },
    RomanNumeral { value: 100, symbol: "C" },
    RomanNumeral { value: 90, symbol: "XC" },
    RomanNumeral { value: 50, symbol: "L" },
    RomanNumeral { value: 40, symbol: "XL" },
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

/// Converts a Roman numeral into an Arabic number.
pub fn convert_to_arabic(mut roman: &str) -> u16 {
    let mut arabic = 0;

    for numeral in &ALL_ROMAN_NUMERALS {
        while let Some(rest) = roman.strip_prefix(numeral.symbol) {
            arabic += numeral.value;
            roman = rest;
        }
    }

    arabic
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const CASES: &[(u16, &str)] = &[
        (1, "I"),
        (2, "II"),
        (3, "III"),
        (4, "IV"),
        (5, "V"),
        (6, "VI"),
        (7, "VII"),
        (8, "VIII"),
        (9, "IX"),
        (10, "X"),
        (14, "XIV"),
        (18, "XVIII"),
        (20, "XX"),
        (39, "XXXIX"),
        (40, "XL"),
        (47, "XLVII"),
        (49, "XLIX"),
        (50, "L"),
        (100, "C"),
        (90, "XC"),
        (400, "CD"),
        (500, "D"),
        (900, "CM"),
        (1000, "M"),
        (1984, "MCMLXXXIV"),
        (3999, "MMMCMXCIX"),
        (2014, "MMXIV"),
        (1006, "MVI"),
        (798, "DCCXCVIII"),
    ];

    #[test]
    fn converts_arabic_numbers_to_roman_numerals() {
        for &(arabic, roman) in CASES {
            let got = convert_to_roman(arabic);

            assert_eq!(got, roman, "{arabic} gets converted to {roman}");
        }
    }

    #[test]
    fn converts_roman_numerals_to_arabic_numbers() {
        for &(arabic, roman) in CASES {
            let got = convert_to_arabic(roman);

            assert_eq!(got, arabic, "{roman} gets converted to {arabic}");
        }
    }

    proptest! {
        #[test]
        fn converting_to_roman_and_back_gives_the_original_number(arabic in 1..=3999u16) {
            let roman = convert_to_roman(arabic);
            let from_roman = convert_to_arabic(&roman);

            prop_assert_eq!(from_roman, arabic);
        }

        #[test]
        fn never_repeats_a_symbol_more_than_three_times(arabic in 1..=3999u16) {
            let roman = convert_to_roman(arabic);

            for symbol in ["I", "V", "X", "L", "C", "D", "M"] {
                let four_in_a_row = symbol.repeat(4);

                prop_assert!(
                    !roman.contains(&four_in_a_row),
                    "{roman} contains {four_in_a_row}"
                );
            }
        }
    }
}
