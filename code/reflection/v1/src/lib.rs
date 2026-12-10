/// A value whose strings can be visited one by one.
pub trait Walk {
    /// Calls `f` for every string inside `self`.
    fn walk(&self, f: &mut dyn FnMut(&str));
}

/// Calls `f` for every string inside `x`.
pub fn walk(x: &dyn Walk, f: &mut dyn FnMut(&str)) {
    x.walk(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Named {
        name: String,
    }

    impl Walk for Named {
        fn walk(&self, f: &mut dyn FnMut(&str)) {
            f(&self.name);
        }
    }

    struct Case {
        name: &'static str,
        input: Box<dyn Walk>,
        expected_calls: Vec<&'static str>,
    }

    #[test]
    fn walks_every_string() {
        let cases = vec![Case {
            name: "struct with one string field",
            input: Box::new(Named {
                name: "Chris".to_string(),
            }),
            expected_calls: vec!["Chris"],
        }];

        for case in cases {
            let mut got = Vec::new();

            walk(case.input.as_ref(), &mut |input| {
                got.push(input.to_string())
            });

            assert_eq!(got, case.expected_calls, "{}", case.name);
        }
    }
}
