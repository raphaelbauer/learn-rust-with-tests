// Clippy suggests looping over the array directly. We do exactly that in v2.
#[allow(clippy::needless_range_loop)]
pub fn sum(numbers: [i32; 5]) -> i32 {
    let mut total = 0;
    for i in 0..5 {
        total += numbers[i];
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_5_numbers() {
        let numbers = [1, 2, 3, 4, 5];

        let got = sum(numbers);
        let want = 15;

        assert_eq!(got, want, "given {numbers:?}");
    }
}
