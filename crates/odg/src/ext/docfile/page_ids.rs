//! The `ID`s the pages' entries ask for and how many were ignored, resolved once every entry has been read so that pages may exchange or shift their `ID`s.

use crate::error::OdgError;
use crate::ext::docfile::Native;
use crate::ext::docfile::apply_to;
use crate::ext::docfile::counted;
use crate::read::Reader;
use diacraft_container::xml::El;
use diacraft_doc::Document;
use std::sync::Arc;

/// The `ID`s the pages' entries ask for and how many were ignored, resolved once every entry has been read so that pages may exchange or shift their `ID`s.
#[derive(Default)]
pub(super) struct PageIds {
    pending: Vec<(usize, u32)>,
    ignored: u64,
}

impl PageIds {
    /// Notes that the entry for the page at `at` asks for `id`.
    pub(super) fn record(&mut self, r: &mut Reader<'_>, at: usize, id: u32) -> Result<(), OdgError> {
        r.take_items(1)?;
        self.pending.push((at, id));
        Ok(())
    }

    /// Gives the pages the `ID`s their entries ask for: the first claim of an `ID` stands, and an entry asking for an `ID` another page keeps or an earlier entry
    /// claimed is ignored. Pages that all claim distinct `ID`s, or move to one another's, are accepted.
    pub(super) fn apply(&mut self, r: &mut Reader<'_>, doc: &mut Document) -> Result<(), OdgError> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let count = doc.pages.len();
        r.take_items(count.saturating_add(self.pending.len()))?;
        let initial: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
        let mut last: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        for (index, &(at, _)) in self.pending.iter().enumerate() {
            if at < count {
                last.insert(at, index);
            }
        }
        let mut movers: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
        let mut by_target: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        for (index, &(at, id)) in self.pending.iter().enumerate() {
            if at >= count || last.get(&at).copied() != Some(index) {
                continue;
            }
            let Some(&old) = initial.get(at) else { continue };
            if id == old {
                continue;
            }
            if by_target.contains_key(&id) {
                self.ignored = self.ignored.saturating_add(1);
                continue;
            }
            by_target.insert(id, at);
            movers.insert(at, id);
        }
        let mut keepers: std::collections::HashSet<u32> =
            initial.iter().enumerate().filter(|(at, _)| !movers.contains_key(at)).map(|(_, &id)| id).collect();
        let mut work: Vec<u32> = by_target.keys().copied().collect();
        while let Some(target) = work.pop() {
            if !keepers.contains(&target) {
                continue;
            }
            let Some(at) = by_target.remove(&target) else { continue };
            movers.remove(&at);
            self.ignored = self.ignored.saturating_add(1);
            if let Some(&old) = initial.get(at)
                && keepers.insert(old)
                && by_target.contains_key(&old)
            {
                work.push(old);
            }
        }
        for (at, id) in movers {
            if let Some(page) = doc.pages.get_mut(at) {
                Arc::make_mut(page).id = id;
            }
        }
        if self.ignored > 0 {
            r.warn_counted("diacraft_page_id_repeated", self.ignored, || {
                "DiaCraft's document file gives a page an ID that another page holds: it is ignored".to_owned()
            });
        }
        Ok(())
    }
}

/// Reads the document file over `doc` (what `root` holds, parsed by [`parse`]): and gives what the document was before (the native markup's own). The `group`
/// entries were read before the pages ([`read_groups`]) and are none of this.
pub(crate) fn apply(r: &mut Reader<'_>, doc: &mut Document, root: Option<&mut El>) -> Result<Native, OdgError> {
    counted(r, |r| apply_to(r, doc, root, true))
}
