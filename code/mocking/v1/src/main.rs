use mocking_v1::countdown;
use std::io;

fn main() -> io::Result<()> {
    countdown(&mut io::stdout())
}
