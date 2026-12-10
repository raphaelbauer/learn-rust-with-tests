use std::collections::HashMap;
use std::thread;

/// Checks every URL with `checker`, each one on its own thread, and returns the result for each one.
///
/// A URL whose check panics is reported as not up.
pub fn check_websites<F>(checker: F, urls: &[String]) -> HashMap<String, bool>
where
    F: Fn(&str) -> bool + Sync,
{
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for url in urls {
            handles.push((url, scope.spawn(|| checker(url))));
        }

        handles
            .into_iter()
            .map(|(url, handle)| (url.clone(), handle.join().unwrap_or(false)))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_website_checker(url: &str) -> bool {
        url != "waat://furhurterwe.geds"
    }

    fn websites() -> Vec<String> {
        vec![
            "http://google.com".to_string(),
            "http://blog.gypsydave5.com".to_string(),
            "waat://furhurterwe.geds".to_string(),
        ]
    }

    #[test]
    fn checks_every_website() {
        // given
        let websites = websites();

        // when
        let got = check_websites(mock_website_checker, &websites);

        // then
        let want = HashMap::from([
            ("http://google.com".to_string(), true),
            ("http://blog.gypsydave5.com".to_string(), true),
            ("waat://furhurterwe.geds".to_string(), false),
        ]);
        assert_eq!(got, want);
    }

    #[test]
    fn accepts_a_closure_that_captures_its_environment() {
        // given
        let websites = websites();
        let down = "http://google.com";

        // when
        let got = check_websites(|url| url != down, &websites);

        // then
        let want = HashMap::from([
            ("http://google.com".to_string(), false),
            ("http://blog.gypsydave5.com".to_string(), true),
            ("waat://furhurterwe.geds".to_string(), true),
        ]);
        assert_eq!(got, want);
    }
}
