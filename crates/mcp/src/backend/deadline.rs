//! A reader that stops waiting at a fixed time, however slowly bytes come: each read waits for what is left of the budget, so a peer that sends a byte a second cannot hold the caller for ever.

use std::io::{self, Read};
use std::net::TcpStream;
use std::time::Instant;

use super::Clock;

/// A reader that stops waiting at a fixed time, however slowly bytes come: each read waits for what is left of the
/// budget, so a peer that sends a byte a second cannot hold the caller for ever.
pub(super) struct Deadline {
    pub(super) stream: TcpStream,
    pub(super) until: Instant,
    pub(super) clock: Clock,
}

impl Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self
            .until
            .checked_duration_since(self.clock.now())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no answer in time"))?;
        self.stream.set_read_timeout(Some(left))?;
        match self.stream.read(buf) {
            // Unix reports the end of the read timeout as `WouldBlock`, Windows as `TimedOut`.
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                Err(io::Error::new(io::ErrorKind::TimedOut, "no answer in time"))
            }
            other => other,
        }
    }
}
