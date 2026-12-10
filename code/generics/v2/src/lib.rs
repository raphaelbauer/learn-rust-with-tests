use std::any::Any;

#[track_caller]
pub fn assert_equal(got: &dyn Any, want: &dyn Any) {
    if !equal(got, want) {
        panic!("got {got:?}, want {want:?}");
    }
}

#[track_caller]
pub fn assert_not_equal(got: &dyn Any, want: &dyn Any) {
    if equal(got, want) {
        panic!("didn't want {got:?}");
    }
}

/// Compares two values of the types we know about. Anything else counts as different.
fn equal(a: &dyn Any, b: &dyn Any) -> bool {
    if let (Some(a), Some(b)) = (a.downcast_ref::<i32>(), b.downcast_ref::<i32>()) {
        return a == b;
    }
    if let (Some(a), Some(b)) = (a.downcast_ref::<&str>(), b.downcast_ref::<&str>()) {
        return a == b;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asserting_on_integers() {
        assert_equal(&1, &1);
        assert_not_equal(&1, &2);
    }

    #[test]
    fn asserting_on_strings() {
        assert_equal(&"hello", &"hello");
        assert_not_equal(&"hello", &"world");
    }

    #[test]
    #[should_panic(expected = "got Any { .. }, want Any { .. }")]
    fn comparing_an_integer_with_a_string_compiles_but_fails_when_run() {
        assert_equal(&1, &"1");
    }

    #[test]
    #[should_panic(expected = "got Any { .. }, want Any { .. }")]
    fn equal_owned_strings_are_not_recognised() {
        assert_equal(&String::from("hello"), &String::from("hello"));
    }
}
