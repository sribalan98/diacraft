//! A shape a command named that a lock made it pass over.

use super::{Lock, Why};

/// A shape a command named that a lock made it pass over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    pub id: u32,
    /// The name it is shown by (its name, else its universal name, else `Sheet.<ID>`).
    pub name: String,
    pub why: Why,
}

impl Passed {
    /// The words of why: "is locked against deletion", "holds Sheet.4, which is locked against deletion", "is in Sheet.2, whose members are locked (`LockGroup`)".
    pub(super) fn reason(&self) -> String {
        match &self.why {
            Why::Own(lock) => format!("is locked against {}", lock.against()),
            Why::Holds { member, lock } => format!("holds {member}, which is locked against {}", lock.against()),
            Why::InGroup { group } => format!("is in {group}, which is locked against {}", Lock::Group.against()),
        }
    }
}
