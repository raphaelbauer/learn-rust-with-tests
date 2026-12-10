/// Adds two integers and returns their sum.
///
/// # Examples
///
/// ```
/// use integers_v2::add;
///
/// let sum = add(1, 5);
/// assert_eq!(sum, 6);
/// ```
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        let sum = add(2, 2);
        let expected = 4;

        assert_eq!(sum, expected);
    }
}
