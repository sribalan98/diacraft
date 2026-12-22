use super::facts_of;

/// The places (from 0) of the handles of the master `id` that are arms, as the family's tables have them: for the test that holds the hooks' table to them.
pub(in crate::stencil) fn arm_places(id: &str) -> Vec<usize> {
    let Some((facts, extra)) = facts_of(id) else { return Vec::new() };
    if extra.arms == 0 {
        return Vec::new();
    }
    facts.handles.iter().enumerate().filter(|(_, handle)| handle.glue && handle.name.is_none()).map(|(at, _)| at).collect()
}

/// The ids of the family's spec masters, in each stencil's order.
pub(in crate::stencil) fn own_ids() -> impl Iterator<Item = &'static str> {
    super::facts::FACTS.iter().map(|f| f.id)
}
