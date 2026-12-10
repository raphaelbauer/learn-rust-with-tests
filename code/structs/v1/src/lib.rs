pub fn perimeter(width: f64, height: f64) -> f64 {
    2.0 * (width + height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perimeter_of_a_rectangle() {
        let got = perimeter(10.0, 10.0);
        let want = 40.0;

        assert_eq!(got, want);
    }
}
