//! A count for each kind of step.

use super::Step;

/// A count for each kind of step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub states: u64,
    pub pushes: u64,
    pub visits: u64,
    pub lines: u64,
}

impl Counts {
    /// All the steps of all the kinds, saturating.
    pub fn total(&self) -> u64 {
        self.states.saturating_add(self.pushes).saturating_add(self.visits).saturating_add(self.lines)
    }

    pub(super) fn add(&mut self, step: Step, n: u64) {
        let slot = match step {
            Step::State => &mut self.states,
            Step::Push => &mut self.pushes,
            Step::Visit => &mut self.visits,
            Step::Line => &mut self.lines,
        };
        *slot = slot.saturating_add(n);
    }
}
