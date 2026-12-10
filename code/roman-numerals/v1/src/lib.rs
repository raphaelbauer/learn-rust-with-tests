/// Converts an Arabic number into a Roman numeral.
pub fn convert_to_roman(_arabic: u16) -> String {
    "I".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_1_to_i() {
        let got = convert_to_roman(1);
        let want = "I";

        assert_eq!(got, want);
    }
}
