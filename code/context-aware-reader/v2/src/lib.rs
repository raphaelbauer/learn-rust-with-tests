use std::io::{self, Read};

/// Wraps another reader. For now it only passes every read through.
pub struct CancellableReader<R> {
    inner: R,
}

impl<R> CancellableReader<R> {
    pub fn new(inner: R) -> Self {
        CancellableReader { inner }
    }
}

impl<R: Read> Read for CancellableReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behaves_like_a_normal_reader() {
        let mut reader = CancellableReader::new("123456".as_bytes());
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
