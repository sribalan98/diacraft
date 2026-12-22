//! Writes a socket with a time limit on each reply.

use std::io::{self, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

use super::{Clock, deadline, remaining};

/// Writes a socket with a time limit on each reply.
pub(in crate::control_server) struct DeadlineWriter {
    stream: TcpStream,
    budget: Duration,
    until: Option<Instant>,
    clock: Clock,
}

impl DeadlineWriter {
    pub(in crate::control_server) fn new(stream: TcpStream, budget: Duration, clock: Clock) -> DeadlineWriter {
        DeadlineWriter { stream, budget, until: None, clock }
    }

    /// Starts the budget of the next reply.
    pub(in crate::control_server) fn begin_reply(&mut self) -> io::Result<()> {
        self.until = Some(deadline(&self.clock, self.budget)?);
        Ok(())
    }

    /// Ends the stream the peer reads: it sees what was written, then the end.
    pub(in crate::control_server) fn finish(&self) {
        // The peer may be gone already; then there is nothing to end.
        let _ = self.stream.shutdown(Shutdown::Write);
    }
}

impl Write for DeadlineWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        // Each partial write gets what is left of the budget, never a fresh full timeout.
        self.stream.set_write_timeout(Some(remaining(&self.clock, self.until)?))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.set_write_timeout(Some(remaining(&self.clock, self.until)?))?;
        self.stream.flush()
    }
}
