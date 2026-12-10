use std::fmt::Debug;

#[track_caller]
pub fn assert_equal<T: PartialEq + Debug>(got: T, want: T) {
    if got != want {
        panic!("got {got:?}, want {want:?}");
    }
}

#[track_caller]
pub fn assert_not_equal<T: PartialEq + Debug>(got: T, want: T) {
    if got == want {
        panic!("didn't want {got:?}");
    }
}

#[track_caller]
pub fn assert_true(got: bool) {
    if !got {
        panic!("got {got}, want true");
    }
}

#[track_caller]
pub fn assert_false(got: bool) {
    if got {
        panic!("got {got}, want false");
    }
}

#[derive(Debug, Default)]
pub struct StackOfInts {
    values: Vec<i32>,
}

impl StackOfInts {
    pub fn push(&mut self, value: i32) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.values.pop()
    }
}

#[derive(Debug, Default)]
pub struct StackOfStrings {
    values: Vec<String>,
}

impl StackOfStrings {
    pub fn push(&mut self, value: String) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<String> {
        self.values.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asserting_on_integers() {
        assert_equal(1, 1);
        assert_not_equal(1, 2);
    }

    #[test]
    fn asserting_on_strings() {
        assert_equal("hello", "hello");
        assert_not_equal("hello", "world");
    }

    #[test]
    #[should_panic(expected = r#"got "hello", want "world""#)]
    fn assert_equal_shows_both_values_when_they_differ() {
        assert_equal("hello", "world");
    }

    #[test]
    fn a_stack_of_integers_is_last_in_first_out() {
        let mut stack = StackOfInts::default();
        assert_true(stack.is_empty());

        stack.push(123);
        assert_false(stack.is_empty());

        stack.push(456);
        assert_equal(stack.pop(), Some(456));
        assert_equal(stack.pop(), Some(123));
        assert_true(stack.is_empty());
        assert_equal(stack.pop(), None);
    }

    #[test]
    fn a_stack_of_strings_is_last_in_first_out() {
        let mut stack = StackOfStrings::default();
        assert_true(stack.is_empty());

        stack.push("123".to_string());
        assert_false(stack.is_empty());

        stack.push("456".to_string());
        assert_equal(stack.pop(), Some("456".to_string()));
        assert_equal(stack.pop(), Some("123".to_string()));
        assert_true(stack.is_empty());
        assert_equal(stack.pop(), None);
    }
}
