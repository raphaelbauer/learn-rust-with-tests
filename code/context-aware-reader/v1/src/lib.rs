#[cfg(test)]
mod tests {
    use std::io::Read;

    #[test]
    fn a_normal_reader_fills_the_buffer_bit_by_bit() {
        let mut reader = "123456".as_bytes();
        let mut buf = [0; 3];

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "123");

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "456");
    }

    #[track_caller]
    fn assert_buffer_has(got: &[u8], want: &str) {
        assert_eq!(String::from_utf8_lossy(got), want);
    }
}
