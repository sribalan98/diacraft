//! How long the protocol waits for another client between steps.

use std::time::Duration;

/// How long the protocol waits for another client between steps.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// How long a transfer in pieces waits for the paster to read one before it is forgotten.
    pub transfer_idle: Duration,
    /// How long a read waits for the owner's next piece.
    pub chunk_idle: Duration,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing { transfer_idle: Duration::from_secs(5), chunk_idle: Duration::from_secs(2) }
    }
}
