use mocking_v6::{ConfigurableSleeper, countdown};
use std::io;
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    let mut sleeper = ConfigurableSleeper::new(Duration::from_secs(1), thread::sleep);
    countdown(&mut io::stdout(), &mut sleeper)
}
