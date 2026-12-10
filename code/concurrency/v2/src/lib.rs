use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

/// Checks a single URL and reports whether the website is up.
pub type WebsiteChecker = fn(&str) -> bool;

/// Checks every URL with `checker`, each one on its own thread, and returns the result for each one.
pub fn check_websites(checker: WebsiteChecker, urls: &[String]) -> HashMap<String, bool> {
    let (sender, receiver) = mpsc::channel();

    for url in urls {
        let url = url.clone();
        let sender = sender.clone();
        thread::spawn(move || {
            let is_up = checker(&url);
            // Sending fails only when the receiver is gone, and then nobody wants the result.
            let _ = sender.send((url, is_up));
        });
    }

    drop(sender);
    receiver.iter().collect()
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
