//! The time limits of a connection.

use std::time::Duration;

/// The time limits of a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// How long a client may be silent between requests. The connection then closes without a word.
    pub idle: Duration,
    /// How long a line may take once its first byte has arrived, however slowly the bytes come.
    pub line: Duration,
    /// How long writing one reply may take.
    pub write: Duration,
    /// How long a request waits for the window's answer.
    pub reply: Duration,
}

impl Default for Limits {
    /// 5 minutes idle, 30 seconds a line, 60 seconds a reply written, 60 seconds for the window to answer.
    fn default() -> Limits {
        Limits { idle: Duration::from_secs(300), line: Duration::from_secs(30), write: Duration::from_secs(60), reply: Duration::from_secs(60) }
    }
}
