use std::collections::HashMap;
use std::sync::mpsc::Receiver;

/// A value whose strings can be visited one by one.
pub trait Walk {
    /// Calls `f` for every string inside `self`.
    fn walk(&self, f: &mut dyn FnMut(&str));
}

/// Calls `f` for every string inside `x`.
pub fn walk(x: &dyn Walk, f: &mut dyn FnMut(&str)) {
    x.walk(f);
}

impl Walk for str {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(self);
    }
}

impl Walk for String {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        f(self);
    }
}

impl Walk for u32 {
    fn walk(&self, _f: &mut dyn FnMut(&str)) {}
}

impl<T: Walk + ?Sized> Walk for Box<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}

impl<T: Walk + ?Sized> Walk for &T {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (**self).walk(f);
    }
}

impl<T: Walk> Walk for Option<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        if let Some(value) = self {
            value.walk(f);
        }
    }
}

impl<T: Walk> Walk for [T] {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for item in self {
            item.walk(f);
        }
    }
}

impl<T: Walk> Walk for Vec<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.as_slice().walk(f);
    }
}

impl<T: Walk, const N: usize> Walk for [T; N] {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.as_slice().walk(f);
    }
}

impl<K, V: Walk> Walk for HashMap<K, V> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for value in self.values() {
            value.walk(f);
        }
    }
}

impl<A: Walk, B: Walk> Walk for (A, B) {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        self.0.walk(f);
        self.1.walk(f);
    }
}

/// Walking a receiver takes every value out of the channel, until all senders are gone.
impl<T: Walk> Walk for Receiver<T> {
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        for item in self.iter() {
            item.walk(f);
        }
    }
}

/// Wraps a function so that walking it walks whatever the function returns.
pub struct Call<F>(pub F);

impl<F, R> Walk for Call<F>
where
    F: Fn() -> R,
    R: Walk,
{
    fn walk(&self, f: &mut dyn FnMut(&str)) {
        (self.0)().walk(f);
    }
}

/// Implements [`Walk`] for a struct by walking the listed fields, in order.
///
/// ```
/// use reflection_v8::{Walk, impl_walk_for_struct};
///
/// struct Pet {
///     name: String,
///     legs: u32,
/// }
///
/// impl_walk_for_struct!(Pet { name, legs });
///
/// let pet = Pet { name: "Rex".to_string(), legs: 4 };
/// let mut names = Vec::new();
/// pet.walk(&mut |s| names.push(s.to_string()));
/// assert_eq!(names, ["Rex"]);
/// ```
#[macro_export]
macro_rules! impl_walk_for_struct {
    ($type:ty { $($field:ident),* $(,)? }) => {
        impl $crate::Walk for $type {
            fn walk(&self, f: &mut dyn FnMut(&str)) {
                $( $crate::Walk::walk(&self.$field, f); )*
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    struct Named {
        name: String,
    }

    impl_walk_for_struct!(Named { name });

    struct NameAndCity {
        name: String,
        city: String,
    }

    impl_walk_for_struct!(NameAndCity { name, city });

    struct NameAndAge {
        name: String,
        age: u32,
    }

    impl_walk_for_struct!(NameAndAge { name, age });

    struct Person {
        name: String,
        profile: Profile,
    }

    impl_walk_for_struct!(Person { name, profile });

    struct Profile {
        age: u32,
        city: String,
    }

    impl_walk_for_struct!(Profile { age, city });

    struct Case {
        name: &'static str,
        input: Box<dyn Walk>,
        expected_calls: Vec<&'static str>,
    }

    #[test]
    fn walks_every_string() {
        let cases = vec![
            Case {
                name: "struct with one string field",
                input: Box::new(Named {
                    name: "Chris".to_string(),
                }),
                expected_calls: vec!["Chris"],
            },
            Case {
                name: "struct with two string fields",
                input: Box::new(NameAndCity {
                    name: "Chris".to_string(),
                    city: "London".to_string(),
                }),
                expected_calls: vec!["Chris", "London"],
            },
            Case {
                name: "struct with non string field",
                input: Box::new(NameAndAge {
                    name: "Chris".to_string(),
                    age: 33,
                }),
                expected_calls: vec!["Chris"],
            },
            Case {
                name: "nested fields",
                input: Box::new(Person {
                    name: "Chris".to_string(),
                    profile: Profile {
                        age: 33,
                        city: "London".to_string(),
                    },
                }),
                expected_calls: vec!["Chris", "London"],
            },
            Case {
                name: "pointers to things",
                input: Box::new(Box::new(Person {
                    name: "Chris".to_string(),
                    profile: Profile {
                        age: 33,
                        city: "London".to_string(),
                    },
                })),
                expected_calls: vec!["Chris", "London"],
            },
            Case {
                name: "references to things",
                input: Box::new("Chris"),
                expected_calls: vec!["Chris"],
            },
            Case {
                name: "option with a value",
                input: Box::new(Some(Profile {
                    age: 33,
                    city: "London".to_string(),
                })),
                expected_calls: vec!["London"],
            },
            Case {
                name: "option without a value",
                input: Box::new(None::<Profile>),
                expected_calls: vec![],
            },
            Case {
                name: "slices",
                input: Box::new(vec![
                    Profile {
                        age: 33,
                        city: "London".to_string(),
                    },
                    Profile {
                        age: 34,
                        city: "Reykjavík".to_string(),
                    },
                ]),
                expected_calls: vec!["London", "Reykjavík"],
            },
            Case {
                name: "arrays",
                input: Box::new([
                    Profile {
                        age: 33,
                        city: "London".to_string(),
                    },
                    Profile {
                        age: 34,
                        city: "Reykjavík".to_string(),
                    },
                ]),
                expected_calls: vec!["London", "Reykjavík"],
            },
        ];

        for case in cases {
            let got = strings_in(case.input.as_ref());

            assert_eq!(got, case.expected_calls, "{}", case.name);
        }
    }

    #[test]
    fn walks_every_value_of_a_map() {
        // given
        let a_map = HashMap::from([("Cow", "Moo"), ("Sheep", "Baa")]);

        // when
        let got = strings_in(&a_map);

        // then
        assert_length(&got, a_map.len());
        assert_contains(&got, "Moo");
        assert_contains(&got, "Baa");
    }

    #[test]
    fn walks_everything_sent_through_a_channel() {
        // given
        let (sender, receiver) = mpsc::channel();
        sender.send(profile(33, "Berlin")).unwrap();
        sender.send(profile(34, "Katowice")).unwrap();
        drop(sender);

        // when
        let got = strings_in(&receiver);

        // then
        assert_eq!(got, ["Berlin", "Katowice"]);
    }

    #[test]
    fn walks_whatever_a_function_returns() {
        // given
        let a_function = || (profile(33, "Berlin"), profile(34, "Katowice"));

        // when
        let got = strings_in(&Call(a_function));

        // then
        assert_eq!(got, ["Berlin", "Katowice"]);
    }

    fn profile(age: u32, city: &str) -> Profile {
        Profile {
            age,
            city: city.to_string(),
        }
    }

    /// Walks `x` and returns every string it was called with, in order.
    fn strings_in(x: &dyn Walk) -> Vec<String> {
        let mut got = Vec::new();
        walk(x, &mut |input| got.push(input.to_string()));
        got
    }

    #[track_caller]
    fn assert_contains(haystack: &[String], needle: &str) {
        assert!(
            haystack.iter().any(|item| item == needle),
            "expected {haystack:?} to contain {needle:?} but it didn't"
        );
    }

    #[track_caller]
    fn assert_length(got: &[String], want: usize) {
        assert_eq!(
            got.len(),
            want,
            "got {} values but expected {want}",
            got.len()
        );
    }
}
