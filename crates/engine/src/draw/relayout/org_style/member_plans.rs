//! The members of a group position that a change writes, with the card whose words are fitted when they are Compact's members'.

use super::Fitted;
use super::Plan;
use diacraft_doc::ShapeRef;

/// The members of a group position that a change writes, with the card whose words are fitted when they are Compact's members'.
#[derive(Default)]
pub(super) struct MemberPlans {
    pub(super) plans: Vec<(ShapeRef, u32, Plan)>,
    pub(super) fitted: Option<Fitted>,
}

impl MemberPlans {
    /// The cells of members this change writes on one position, charged to the budgets of the command: those written and taken off, the user rows taken off, and the
    /// sizes written on the members' words once the card is fitted (each run's and the row that remembers it, [`fit_words`](super::fit_words)).
    pub(super) fn cells_written(&self) -> usize {
        let planned = self.plans.iter().fold(0_usize, |n, (_, _, plan)| {
            n.saturating_add(plan.puts.len()).saturating_add(plan.removes.len()).saturating_add(plan.user_removes.len())
        });
        let fitted = self.fitted.iter().flat_map(|card| &card.parts).filter(|(_, rows)| !rows.is_empty());
        fitted.fold(planned, |n, (_, rows)| n.saturating_add(rows.len()).saturating_add(1))
    }
}
