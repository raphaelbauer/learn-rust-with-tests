use std::error::Error;
use std::io::BufReader;
use std::process::{Command, Stdio};

use serde::Deserialize;

#[derive(Deserialize)]
struct Payload {
    message: String,
}

/// Runs `cat msg.xml` and returns the message inside it, in capitals.
pub fn get_data() -> Result<String, Box<dyn Error>> {
    let mut child = Command::new("cat")
        .arg("msg.xml")
        .stdout(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().ok_or("stdout was not captured")?;
    let payload: Payload = quick_xml::de::from_reader(BufReader::new(stdout))?;
    child.wait()?;

    Ok(payload.message.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts_the_message_from_the_command() {
        let got = get_data().unwrap();

        assert_eq!(got, "HAPPY NEW YEAR!");
    }
}
