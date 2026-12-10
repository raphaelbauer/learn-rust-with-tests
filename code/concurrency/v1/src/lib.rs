use std::collections::HashMap;

/// Checks a single URL and reports whether the website is up.
pub type WebsiteChecker = fn(&str) -> bool;

/// Checks every URL with `checker` and returns the result for each one.
pub fn check_websites(checker: WebsiteChecker, urls: &[String]) -> HashMap<String, bool> {
    let mut results = HashMap::new();

    for url in urls {
        results.insert(url.clone(), checker(url));
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_website_checker(url: &str) -> bool {
        url != "waat://furhurterwe.geds"
    }

    #[test]
    fn checks_every_website() {
        // given
        let websites = vec![
            "http://google.com".to_string(),
            "http://blog.gypsydave5.com".to_string(),
            "waat://furhurterwe.geds".to_string(),
        ];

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
}
