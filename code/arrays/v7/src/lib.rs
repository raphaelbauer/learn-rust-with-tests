pub fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    numbers_to_sum
        .iter()
        .map(|numbers| sum_tail(numbers))
        .collect()
}

fn sum_tail(numbers: &[i32]) -> i32 {
    match numbers.split_first() {
        Some((_head, tail)) => sum(tail),
        None => 0,
    }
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

    mod sum_all_tails {
        use super::*;

        #[test]
        fn sums_the_tails_of_each_collection() {
            check_sums(&[vec![1, 2], vec![0, 9]], &[2, 9]);
        }

        #[test]
        fn safely_sums_empty_collections() {
            check_sums(&[vec![], vec![3, 4, 5]], &[0, 9]);
        }

        #[track_caller]
        fn check_sums(numbers_to_sum: &[Vec<i32>], want: &[i32]) {
            let got = sum_all_tails(numbers_to_sum);

            assert_eq!(got, want, "given {numbers_to_sum:?}");
        }
    }
}
