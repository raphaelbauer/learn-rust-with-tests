use std::sync::{Mutex, PoisonError};

/// Counts how many times [`Counter::inc`] was called. Safe to share between threads.
#[derive(Debug, Default)]
pub struct Counter {
    value: Mutex<usize>,
}

impl Counter {
    /// Creates a counter that starts at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the counter.
    pub fn inc(&self) {
        let mut value = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        *value += 1;
    }

    /// Returns the current count.
    pub fn value(&self) -> usize {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    use super::*;

    #[test]
    fn incrementing_the_counter_3_times_leaves_it_at_3() {
        // given
        let counter = Counter::new();

        // when
        counter.inc();
        counter.inc();
        counter.inc();

        // then
        assert_counter(&counter, 3);
    }

    #[test]
    fn runs_safely_concurrently() {
        // given
        let wanted_count = 1000;
        let counter = Counter::new();

        // when
        thread::scope(|scope| {
            for _ in 0..wanted_count {
                scope.spawn(|| counter.inc());
            }
        });

        // then
        assert_counter(&counter, wanted_count);
    }

    #[test]
    fn can_be_shared_with_threads_that_own_it() {
        // given
        let wanted_count = 1000;
        let counter = Arc::new(Counter::new());

        // when
        let mut handles = Vec::new();
        for _ in 0..wanted_count {
            let counter = Arc::clone(&counter);
            handles.push(thread::spawn(move || counter.inc()));
        }
        for handle in handles {
            handle.join().unwrap();
        }

        // then
        assert_counter(&counter, wanted_count);
    }

    #[track_caller]
    fn assert_counter(got: &Counter, want: usize) {
        assert_eq!(got.value(), want);
    }
}
