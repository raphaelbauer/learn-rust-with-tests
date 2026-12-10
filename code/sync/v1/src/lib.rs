/// Counts how many times [`Counter::inc`] was called.
#[derive(Debug, Default)]
pub struct Counter {
    value: usize,
}

impl Counter {
    /// Creates a counter that starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the counter.
    pub fn inc(&mut self) {
        self.value += 1;
    }

    /// Returns the current count.
    pub fn value(&self) -> usize {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incrementing_the_counter_3_times_leaves_it_at_3() {
        // given
        let mut counter = Counter::new();

        // when
        counter.inc();
        counter.inc();
        counter.inc();

        // then
        assert_counter(&counter, 3);
    }

    #[track_caller]
    fn assert_counter(got: &Counter, want: usize) {
        assert_eq!(got.value(), want);
    }
}
