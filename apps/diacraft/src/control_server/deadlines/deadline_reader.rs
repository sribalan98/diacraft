//! Reads a socket with a time limit on each line: the first byte must come within `idle`, and once it has, the whole line within `line`, however slowly the bytes trickle.

use std::io::{self, Read};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use super::{Clock, deadline, remaining};

/// Reads a socket with a time limit on each line: the first byte must come within `idle`, and once it has,
/// the whole line within `line`, however slowly the bytes trickle.
pub(in crate::control_server) struct DeadlineReader {
    stream: TcpStream,
    idle: Duration,
    line: Duration,
    until: Option<Instant>,
    waiting_for_first_byte: bool,
    clock: Clock,
}

impl DeadlineReader {
    pub(in crate::control_server) fn new(stream: TcpStream, idle: Duration, line: Duration, clock: Clock) -> DeadlineReader {
        DeadlineReader { stream, idle, line, until: None, waiting_for_first_byte: false, clock }
    }

    /// Starts the budget of the next line. `buffered`: part of it has already been read, so only the line's
    /// budget applies, never a fresh idle one.
    pub(in crate::control_server) fn begin_line(&mut self, buffered: bool) -> io::Result<()> {
        self.waiting_for_first_byte = !buffered;
        self.until = Some(deadline(&self.clock, if buffered { self.line } else { self.idle })?);
        Ok(())
    }

    /// Reads and throws away what the peer is still sending, for at most `budget` and `at_most` bytes. A socket
    /// closed with the peer's bytes unread is reset, and the reset can take an answer already sent with it:
    /// draining a little first lets the answer arrive, and the end of stream after it.
    pub(in crate::control_server) fn drain(&mut self, budget: Duration, at_most: u64) {
        let Ok(until) = deadline(&self.clock, budget) else { return };
        let mut left = at_most;
        let mut sink = [0_u8; 16 * 1024];
        while left > 0 {
            let Ok(wait) = remaining(&self.clock, Some(until)) else { return };
            if self.stream.set_read_timeout(Some(wait)).is_err() {
                return;
            }
            match self.stream.read(&mut sink) {
                Ok(0) | Err(_) => return,
                Ok(n) => left = left.saturating_sub(u64::try_from(n).unwrap_or(u64::MAX)),
            }
        }
    }
}

impl Read for DeadlineReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        self.stream.set_read_timeout(Some(remaining(&self.clock, self.until)?))?;
        let n = self.stream.read(buf)?;
        if n > 0 && self.waiting_for_first_byte {
            self.until = Some(deadline(&self.clock, self.line)?);
            self.waiting_for_first_byte = false;
        }
        Ok(n)
    }
}
