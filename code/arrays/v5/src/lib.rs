pub fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

pub fn sum_all(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum.iter().map(|numbers| sum(numbers)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_any_size() {
        let numbers = vec![1, 2, 3];

        let got = sum(&numbers);
        let want = 6;

        assert_eq!(got, want, "given {numbers:?}");
    }

    #[test]
    fn sums_each_collection() {
        let got = sum_all(&[vec![1, 2], vec![0, 9]]);
        let want = vec![3, 9];

        assert_eq!(got, want);
    }
}
