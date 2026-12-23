//! What the MCP crate's tests use that a program does not: a clock of their own for a connection's deadlines.

pub use crate::backend::Clock;

use crate::{ClientConfig, ConnectError, ControlClient};

impl ControlClient {
    /// [`ControlClient::connect_with`], with the time of the deadlines read from `clock`. The tests step their own.
    pub fn connect_with_clock(addr: &str, config: ClientConfig, clock: Clock) -> Result<ControlClient, ConnectError> {
        ControlClient::connect_clocked(addr, config, clock)
    }
}
