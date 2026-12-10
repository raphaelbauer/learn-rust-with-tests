use std::fmt;
use std::io::{self, Read};

use tokio_util::sync::CancellationToken;

/// The error a [`CancellableReader`] gives back once its token is cancelled.
#[derive(Debug)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "read cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// Wraps another reader and stops reading once `token` is cancelled.
pub struct CancellableReader<R> {
    inner: R,
    token: CancellationToken,
}

impl<R> CancellableReader<R> {
    pub fn new(inner: R, token: CancellationToken) -> Self {
        CancellableReader { inner, token }
    }
}

impl<R: Read> Read for CancellableReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.token.is_cancelled() {
            return Err(io::Error::other(Cancelled));
        }

        self.inner.read(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behaves_like_a_normal_reader() {
        let mut reader = CancellableReader::new("123456".as_bytes(), CancellationToken::new());
        let mut buf = [0; 3];

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "123");

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "456");
    }

    #[test]
    fn stops_reading_when_cancelled() {
        // given
        let token = CancellationToken::new();
        let mut reader = CancellableReader::new("123456".as_bytes(), token.clone());
        let mut buf = [0; 3];

        let n = reader.read(&mut buf).unwrap();
        assert_buffer_has(&buf[..n], "123");

        // when
        token.cancel();
        let result = reader.read(&mut buf);

        // then
        let err = result.expect_err("reading after a cancel should fail");
        assert!(
            err.get_ref().is_some_and(|inner| inner.is::<Cancelled>()),
            "expected a Cancelled error, got {err:?}"
        );
    }

    #[track_caller]
    fn assert_buffer_has(got: &[u8], want: &str) {
        assert_eq!(String::from_utf8_lossy(got), want);
    }
}
