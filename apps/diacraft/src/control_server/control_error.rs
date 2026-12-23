//! Why the server did not start.

/// Why the server did not start.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    /// Something else is listening on the port.
    #[error(
        "control port {port} is already in use: another program, perhaps another craft app (they default to port 7979), is listening on it; give --control another port"
    )]
    PortInUse { port: u16 },
    /// The port could not be bound for another reason.
    #[error("the control server cannot listen on 127.0.0.1:{port}: {reason}")]
    Bind { port: u16, reason: String },
    /// No thread could be started for it.
    #[error("the control server cannot start a thread: {0}")]
    Thread(String),
}

impl ControlError {
    /// What the window's status bar says: that the channel is off, and why.
    pub fn notice(&self) -> String {
        match self {
            ControlError::PortInUse { port } => format!(
                "The control channel is off: port {port} is already in use. Another app, perhaps another craft app, may be listening there; start DiaCraft with --control and another port."
            ),
            other => format!("The control channel is off: {other}."),
        }
    }
}
