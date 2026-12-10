use mocking_v4::{DefaultSleeper, countdown};
use std::io;

fn main() -> io::Result<()> {
    countdown(&mut io::stdout(), &mut DefaultSleeper)
}
