use mocking_v2::countdown;
use std::io;

fn main() -> io::Result<()> {
    countdown(&mut io::stdout())
}
