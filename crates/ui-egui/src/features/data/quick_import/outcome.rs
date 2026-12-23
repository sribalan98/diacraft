//! How a phase of a quick import ended: waiting, done, skipped or failed.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Outcome {
    #[default]
    Waiting,
    Done,
    Skipped,
    Failed,
}

impl Outcome {
    pub(super) fn word(self) -> &'static str {
        match self {
            Outcome::Waiting => "waiting",
            Outcome::Done => "done",
            Outcome::Skipped => "skipped",
            Outcome::Failed => "failed",
        }
    }

    /// What the progress box shows beside the phase.
    pub(super) fn shown(self) -> &'static str {
        match self {
            Outcome::Waiting => "...",
            Outcome::Done => "Done",
            Outcome::Skipped => "Skipped",
            Outcome::Failed => "Failed",
        }
    }
}
