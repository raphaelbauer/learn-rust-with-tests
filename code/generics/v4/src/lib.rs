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

#[derive(Debug)]
pub struct Stack<T> {
    values: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { values: Vec::new() }
    }

    pub fn push(&mut self, value: T) {
        self.values.push(value);
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn pop(&mut self) -> Option<T> {
        self.values.pop()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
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
    fn a_stack_is_last_in_first_out() {
        let mut stack = Stack::new();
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
    fn values_come_back_with_their_own_type() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);

        let first = stack.pop().expect("stack should not be empty");
        let second = stack.pop().expect("stack should not be empty");

        assert_equal(first + second, 3);
    }

    #[test]
    fn a_new_stack_is_empty() {
        let stack = Stack::<String>::new();
        assert_true(stack.is_empty());
    }
}
