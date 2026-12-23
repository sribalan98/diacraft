//! The stack of stencil titles (and -22): the order the person gave the stencils, and the place
//! each title row stands.
//!
//! **Quick Shapes stays first**, and then the stencils: in the engine's order until the person moves one, and then in the order
//! they made, with a stencil opened later at the end. The results of a search have no title row: while a search is on they take the place of the whole
//! list (`shapes_window.rs`). The order is the window's; the drawing and the stencil files are not changed by it. The Quick Shapes stencil gathers the
//! groups in the same order.

use std::collections::HashMap;

use super::{Kind, StencilInfo};
use diacraft_sort::SharedSort as _;

/// The ids of the stencils of `list` that can be moved, in the order they stand: every stencil but the gathered ones.
pub fn movable(list: &[StencilInfo]) -> Vec<String> {
    list.iter().filter(|s| !s.is_gathered()).map(|s| s.id.clone()).collect()
}

/// `list` in the order the rows stand: the Quick Shapes stencil, then the stencils as the list has them. **The search results have no row**: while they last they take the place
/// of the title list.
pub fn rows(list: &[StencilInfo]) -> impl Iterator<Item = &StencilInfo> {
    let kind = |k: Kind| list.iter().filter(move |s| s.kind == k);
    kind(Kind::Quick).chain(kind(Kind::Normal))
}

/// Puts the stencils of `list` in the order `order` names, those it does not name after them in the order they had; and the masters of the
/// Quick Shapes stencil in the order of the stencils they are in. The gathered stencils stay where they are. The search results keep the order
/// the engine gives them, that of the names (and -4), whatever order the person gave the stencils.
pub fn put_in_order(list: &mut [StencilInfo], order: &[String]) {
    if order.is_empty() {
        return;
    }
    let ranks: HashMap<&str, usize> = order.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect();
    let (stencils, gathered) = {
        // The gathered stencils are after the others in the window's list: the cut between them is where the first one stands.
        let cut = list.iter().position(StencilInfo::is_gathered).unwrap_or(list.len());
        list.split_at_mut(cut)
    };
    stencils.shared_sort_by_key(|s| ranks.get(s.id.as_str()).copied().unwrap_or(usize::MAX));
    let places: HashMap<String, usize> = stencils.iter().enumerate().map(|(at, s)| (s.id.clone(), at)).collect();
    for s in gathered.iter_mut().filter(|s| s.kind == Kind::Quick) {
        // A stable sort: the masters of one stencil keep their order.
        s.masters.shared_sort_by_key(|m| m.home.as_ref().and_then(|h| places.get(&h.id)).copied().unwrap_or(usize::MAX));
    }
}

/// `order` with the stencil `id` moved to the place `to` (0 the first), clamped to the end; `None` when `id` is not in it.
pub fn moved(order: &[String], id: &str, to: usize) -> Option<Vec<String>> {
    let from = order.iter().position(|o| o == id)?;
    let mut out = order.to_vec();
    let item = out.remove(from);
    out.insert(to.min(out.len()), item);
    Some(out)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/stack/tests.rs"]
mod tests;
