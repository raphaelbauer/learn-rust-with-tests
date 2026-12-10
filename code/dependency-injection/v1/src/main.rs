use dependency_injection_v1::greet;
use std::io;

fn main() -> io::Result<()> {
    greet(&mut io::stdout(), "Elodie")
}
