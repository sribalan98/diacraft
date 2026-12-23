//! The limits of a connection to the app.

use std::time::Duration;

/// The limits of a connection to the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientConfig {
    /// How long a connection may take to open, for each address a name stands for.
    pub connect: Duration,
    /// How long the app has to say who it is, once connected.
    pub probe: Duration,
    /// How long a request may take in all: sending it (a peer that takes its bytes slowly is waited for only this long, not
    /// for each write) and then waiting for the reply's newline. The app gives up on a request after 60 seconds of its own.
    pub reply: Duration,
    /// The longest reply line read, in bytes without its line ending. Longer, and the connection is dropped.
    pub max_reply: usize,
}

impl Default for ClientConfig {
    /// 0.8 seconds to connect, 5 to say who it is, 90 for a reply, and 16 MiB of reply.
    fn default() -> ClientConfig {
        ClientConfig {
            connect: Duration::from_millis(800),
            probe: Duration::from_secs(5),
            reply: Duration::from_secs(90),
            max_reply: 16 * 1024 * 1024,
        }
    }
}
