#[track_caller]
pub fn assert_equal(got: i32, want: i32) {
    if got != want {
        panic!("got {got}, want {want}");
    }
}

#[track_caller]
pub fn assert_not_equal(got: i32, want: i32) {
    if got == want {
        panic!("didn't want {got}");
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
    #[should_panic(expected = "got 1, want 2")]
    fn assert_equal_panics_when_the_values_differ() {
        assert_equal(1, 2);
    }

    #[test]
    #[should_panic(expected = "didn't want 1")]
    fn assert_not_equal_panics_when_the_values_are_the_same() {
        assert_not_equal(1, 1);
    }
}
