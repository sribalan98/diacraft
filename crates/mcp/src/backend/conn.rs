//! One open connection to something that may be the app.

use std::io::{self, BufReader, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use diacraft_container::line_read::{Next, read_line};
use diacraft_engine::shown;
use serde_json::Value;

use super::Clock;
use super::deadline::Deadline;

/// One open connection to something that may be the app.
pub(super) struct Conn {
    pub(super) reader: BufReader<Deadline>,
    pub(super) writer: TcpStream,
}

impl Conn {
    /// Sends `request`, a whole line with its newline, and reads the reply line, all within `within`: one budget for sending
    /// and waiting together. The reply is at most `max` bytes, its line ending not counted.
    pub(super) fn roundtrip(&mut self, request: &[u8], within: Duration, max: usize) -> io::Result<Value> {
        let clock = self.reader.get_ref().clock.clone();
        let until = after(&clock, within);
        write_by(&mut self.writer, request, until, &clock)?;
        self.reader.get_mut().until = until;
        let mut line = Vec::new();
        match read_line(&mut self.reader, &mut line, max)? {
            Next::End => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the connection was closed")),
            Next::TooLong { .. } => return Err(io::Error::new(io::ErrorKind::InvalidData, format!("a reply line longer than {max} bytes"))),
            Next::Line { ended: false } => {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the connection was closed in the middle of a reply"));
            }
            Next::Line { ended: true } => {}
        }
        // The app answers each request with one line. More is not the answer to anything asked.
        if !self.reader.buffer().is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "data after the reply that nobody asked for"));
        }
        serde_json::from_slice(&line)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("a reply that is not JSON ({})", shown(&e.to_string(), 200))))
    }

    /// Whether the connection is still open and quiet: the app closes one that has been idle for five minutes,
    /// without a word, and a connection that has bytes waiting that nobody asked for cannot be read from.
    pub(super) fn is_usable(&self) -> bool {
        if !self.reader.buffer().is_empty() {
            return false;
        }
        let stream = &self.reader.get_ref().stream;
        if stream.set_nonblocking(true).is_err() {
            return false;
        }
        let state = stream.peek(&mut [0_u8; 1]);
        let restored = stream.set_nonblocking(false).is_ok();
        // No bytes and not closed is `WouldBlock`; `Ok(0)` is a closed connection and `Ok(n)` is unasked-for data.
        restored && matches!(state, Err(ref e) if e.kind() == io::ErrorKind::WouldBlock)
    }
}

/// A time `within` from now. A span too long to add is a day.
fn after(clock: &Clock, within: Duration) -> Instant {
    let now = clock.now();
    now.checked_add(within).or_else(|| now.checked_add(Duration::from_secs(86_400))).unwrap_or(now)
}

/// Writes all of `bytes` to `stream` by `until`. The write timeout is set again before each write to what is left of the
/// budget: a timeout set once is for each write, and a peer that takes a few bytes at a time makes every write succeed, so
/// sending a request of megabytes could go on for as long as the peer likes.
fn write_by(stream: &mut TcpStream, bytes: &[u8], until: Instant, clock: &Clock) -> io::Result<()> {
    let too_slow = || io::Error::new(io::ErrorKind::TimedOut, "the app did not take the request in time");
    let mut sent = 0;
    while let Some(rest) = bytes.get(sent..).filter(|rest| !rest.is_empty()) {
        let left = until.checked_duration_since(clock.now()).filter(|left| !left.is_zero()).ok_or_else(too_slow)?;
        stream.set_write_timeout(Some(left))?;
        match stream.write(rest) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::WriteZero, "the connection was closed")),
            Ok(n) => sent += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // Unix reports the end of a write timeout as `WouldBlock`, Windows as `TimedOut`.
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => return Err(too_slow()),
            Err(e) => return Err(e),
        }
    }
    stream.flush()
}
