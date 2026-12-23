//! Where a quick import stands: taking the file, running, done or failed.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    /// The box that takes the file.
    Box,
    Running,
    Done,
    /// The file could not be imported.
    Failed,
}

impl Stage {
    pub(super) fn word(self) -> &'static str {
        match self {
            Stage::Box => "box",
            Stage::Running => "running",
            Stage::Done => "done",
            Stage::Failed => "failed",
        }
    }
}
