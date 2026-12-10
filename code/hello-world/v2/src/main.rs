fn hello() -> &'static str {
    "Hello, world"
}

fn main() {
    println!("{}", hello());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello() {
        let got = hello();
        let want = "Hello, world";

        assert_eq!(got, want);
    }
}
