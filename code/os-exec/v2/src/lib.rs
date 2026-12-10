use std::io::{self, BufRead};
use std::process::Command;

use serde::Deserialize;

#[derive(Deserialize)]
struct Payload {
    message: String,
}

/// Reads an XML payload from `data` and returns its message in capitals.
pub fn get_data(data: impl BufRead) -> Result<String, quick_xml::DeError> {
    let payload: Payload = quick_xml::de::from_reader(data)?;

    Ok(payload.message.to_uppercase())
}

/// Runs `cat msg.xml` and returns everything the command printed.
pub fn get_xml_from_command() -> io::Result<Vec<u8>> {
    let output = Command::new("cat").arg("msg.xml").output()?;

    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts_the_message_from_the_command() {
        let xml = get_xml_from_command().unwrap();

        let got = get_data(xml.as_slice()).unwrap();

        assert_eq!(got, "HAPPY NEW YEAR!");
    }

    #[test]
    fn shouts_the_message_from_any_xml() {
        let input = "
<payload>
    <message>Cats are the best animal</message>
</payload>";

        let got = get_data(input.as_bytes()).unwrap();

        assert_eq!(got, "CATS ARE THE BEST ANIMAL");
    }
}
