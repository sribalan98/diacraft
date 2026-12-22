//! What the members an Update takes away take with them. A member that goes is a shape that goes, so it goes the way a deleted shape goes (`draw/shapes/forget.rs`): the connectors glued to it keep their
//! place and their end is a plain point, its comments and its links to data go, what is held to it is released, no `Connect` row names it, and the callouts and the data graphics
//! that show it go too. All of it is done before the instances' members are written, in the step of the Update.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::Document;

use super::refresh::Change;
use crate::draw::{Leaving, Problem, forget_members, refresh_jumps, take_out_found};

/// What the members taken away from the instances took with them, by page.
#[derive(Default)]
pub(super) struct Taken {
    pages: BTreeMap<u32, Leaving>,
}

impl Taken {
    /// Forgets what names the members `changes` take away, page by page, but not what names a member inside one of them that stays. The members stay where they are until the changes are written.
    pub(super) fn forget(doc: &mut Document, changes: &[Change]) -> Result<Taken, Problem> {
        let mut by_page: BTreeMap<u32, (Vec<Vec<u32>>, BTreeSet<u32>)> = BTreeMap::new();
        for change in changes {
            let (paths, stays) = by_page.entry(change.page()).or_default();
            paths.extend(change.takes_away());
            stays.extend(change.stays().iter().copied());
        }
        let mut taken = Taken::default();
        for (page, (paths, stays)) in by_page.into_iter().filter(|(_, (paths, _))| !paths.is_empty()) {
            let leaving = forget_members(doc, page, paths, &stays)?;
            taken.pages.insert(page, leaving);
        }
        Ok(taken)
    }

    /// The connectors of `page` that had an end glued to a member that went.
    pub(super) fn unglued(&self, page: u32) -> &[u32] {
        self.pages.get(&page).map_or(&[][..], |left| left.unglued.as_slice())
    }

    /// How many ends of connectors came off.
    pub(super) fn ends(&self) -> usize {
        self.pages.values().fold(0_usize, |ends, left| ends.saturating_add(left.ends))
    }

    /// Rebuilds the line jumps of the pages the members left: the connectors that crossed the lines of the members that went, and of the connectors that came off them (a connector with no
    /// glue and no route of DiaCraft's is no connector for jumps), are given their jumps again, as after a delete. `before` is the drawing as the Update found it.
    pub(super) fn refresh_jumps(&self, doc: &mut Document, before: &Document) -> Result<(), Problem> {
        for (page, left) in &self.pages {
            let ids: Vec<u32> = left.gone.iter().chain(&left.unglued).copied().collect();
            refresh_jumps(doc, before, *page, &ids, false)?;
        }
        Ok(())
    }

    /// Takes out the callouts and the data graphics that went with the members. The instances are written by now, so each is found by its `ID`.
    pub(super) fn take_out_extras(&self, doc: &mut Document) -> Result<(), Problem> {
        for (page, left) in &self.pages {
            take_out_found(doc, *page, &left.extra)?;
        }
        Ok(())
    }
}
