pub mod bank;

/// Combines all items of `collection` into one value, starting from `initial`.
pub fn reduce<A, B>(collection: &[A], mut f: impl FnMut(B, &A) -> B, initial: B) -> B {
    let mut result = initial;
    for item in collection {
        result = f(result, item);
    }
    result
}

/// Returns the first item for which `predicate` is true.
// Clippy points out that the standard library already has this. We write it by hand to learn how.
#[allow(clippy::manual_find)]
pub fn find<A>(items: &[A], mut predicate: impl FnMut(&A) -> bool) -> Option<&A> {
    for item in items {
        if predicate(item) {
            return Some(item);
        }
    }
    None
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
        let concatenate = |text: String, word: &&str| text + word;

        assert_eq!(reduce(&["a", "b", "c"], concatenate, String::new()), "abc");
    }

    #[test]
    fn reduce_calls_the_function_once_per_item() {
        let mut calls = 0;
        let count_and_add = |total: i32, number: &i32| {
            calls += 1;
            total + number
        };

        let total = reduce(&[1, 2, 3], count_and_add, 0);

        assert_eq!(total, 6);
        assert_eq!(calls, 3);
    }

    #[test]
    fn find_returns_the_first_even_number() {
        let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

        let first_even_number = find(&numbers, |x| x % 2 == 0);

        assert_eq!(first_even_number, Some(&2));
    }

    #[test]
    fn find_returns_none_when_nothing_matches() {
        assert_eq!(find(&[1, 3, 5], |x| x % 2 == 0), None);
    }

    #[derive(Debug, PartialEq)]
    struct Person {
        name: String,
    }

    #[test]
    fn find_works_with_any_type() {
        // given
        let people = [
            Person {
                name: "Ada Lovelace".to_string(),
            },
            Person {
                name: "Alan Turing".to_string(),
            },
            Person {
                name: "Grace Hopper".to_string(),
            },
        ];

        // when
        let found = find(&people, |person| person.name.contains("Turing"));

        // then
        let want = Person {
            name: "Alan Turing".to_string(),
        };
        assert_eq!(found, Some(&want));
    }
}
