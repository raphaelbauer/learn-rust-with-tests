/// Combines all items of `collection` into one value, starting from `initial`.
pub fn reduce<A>(collection: &[A], f: impl Fn(A, &A) -> A, initial: A) -> A {
    let mut result = initial;
    for item in collection {
        result = f(result, item);
    }
    result
}

/// Adds up all the numbers.
pub fn sum(numbers: &[i32]) -> i32 {
    let add = |total, number: &i32| total + number;
    reduce(numbers, add, 0)
}

/// Sums all numbers but the first of each collection.
pub fn sum_all_tails(numbers_to_sum: &[Vec<i32>]) -> Vec<i32> {
    let sum_tail = |mut sums: Vec<i32>, numbers: &Vec<i32>| {
        match numbers.split_first() {
            Some((_head, tail)) => sums.push(sum(tail)),
            None => sums.push(0),
        }
        sums
    };
    reduce(numbers_to_sum, sum_tail, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_collection_of_any_size() {
        assert_eq!(sum(&[1, 2, 3]), 6);
    }

    #[test]
    fn sums_the_tails_of_each_collection() {
        assert_eq!(sum_all_tails(&[vec![1, 2], vec![0, 9]]), vec![2, 9]);
    }

    #[test]
    fn safely_sums_empty_collections() {
        assert_eq!(sum_all_tails(&[vec![], vec![3, 4, 5]]), vec![0, 9]);
    }

    #[test]
    fn reduce_can_multiply_all_elements() {
        let multiply = |x: i32, y: &i32| x * y;

        assert_eq!(reduce(&[1, 2, 3], multiply, 1), 6);
    }

    #[test]
    fn reduce_can_concatenate_strings() {
        let concatenate = |x: String, y: &String| x + y;
        let words = ["a".to_string(), "b".to_string(), "c".to_string()];

        assert_eq!(reduce(&words, concatenate, String::new()), "abc");
    }
}
