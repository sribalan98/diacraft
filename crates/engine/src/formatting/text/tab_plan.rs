//! The shapes a command with `tabs` or `tabs_add` gives stops to, besides the shapes it formats otherwise.

use super::super::look::Reader;
use super::super::settings::{MAX_TAB_STOPS, TabSlots, TabStop, own_tabs, same_place, sorted_stops};
use super::{TabJob, TextFormat};
use crate::draw::Problem;
use diacraft_doc::{Document, ShapeRef};
use diacraft_sort::SharedSort as _;
use std::collections::HashMap;
use std::sync::Arc;

/// The shapes a command with `tabs` or `tabs_add` gives stops to, besides the shapes it formats otherwise.
pub(super) struct TabPlan {
    /// Every shape that takes stops, with the `ID` named that it was reached for and whether it is that shape itself, in the order of the walk (a group before its members).
    pub(super) nodes: Vec<(ShapeRef, u32, bool)>,
    /// The shapes among them that [`text_targets`](crate::formatting::text_targets) does not name: a group with no words of its own, and the groups inside it.
    pub(super) extra: Vec<ShapeRef>,
}

impl TabPlan {
    /// What each shape is to do, by its path. `tabs` goes to every shape as given. `tabs_add` goes to a shape named that holds no members as it
    /// always did, and to a **group named** as a whole list, **the group's own stops with the ones given at the places given taking the place of its
    /// own** (ours), which goes to the group and to every shape inside it. A list that would pass 60 stops refuses the command in words
    /// that name the group.
    pub(super) fn jobs(&self, reader: &Reader<'_, '_>, doc: &Document, format: &TextFormat) -> Result<HashMap<Vec<u32>, TabJob>, Problem> {
        let mut jobs: HashMap<Vec<u32>, TabJob> = HashMap::with_capacity(self.nodes.len());
        if let Some(stops) = &format.tabs {
            let whole: Arc<[TabStop]> = sorted_stops("tabs", stops)?.into();
            for (at, _, _) in &self.nodes {
                jobs.insert(at.path.clone(), TabJob::Whole(Arc::clone(&whole)));
            }
            return Ok(jobs);
        }
        if let Some(slots) = &format.tabs_slots {
            let law = TabSlots { from: sorted_stops("tabs_slots.from", &slots.from)?, to: sorted_stops("tabs_slots.to", &slots.to)? };
            // The list as it opened is the list at OK: no slot changed, and no shape is written (nor a text with several rows folded to one).
            if law.is_unchanged() {
                return Ok(jobs);
            }
            let law = Arc::new(law);
            for (at, _, _) in &self.nodes {
                jobs.insert(at.path.clone(), TabJob::Slots(Arc::clone(&law)));
            }
            return Ok(jobs);
        }
        let Some(stops) = &format.tabs_add else { return Ok(jobs) };
        let added: Arc<[TabStop]> = sorted_stops("tabs_add", stops)?.into();
        if added.is_empty() {
            return Ok(jobs);
        }
        // The whole list of each group named.
        let mut lists: HashMap<u32, Arc<[TabStop]>> = HashMap::new();
        for (at, named, top) in &self.nodes {
            if !*top || doc.shape(at).is_none_or(|shape| shape.children.is_empty()) {
                continue;
            }
            let (now, more) = own_tabs(reader, doc, at, None);
            let mut wanted: Vec<TabStop> =
                now.iter().copied().filter(|held| !added.iter().any(|new| same_place(new.position, held.position))).collect();
            wanted.extend_from_slice(&added);
            if more || wanted.len() > MAX_TAB_STOPS {
                let id = doc.shape(at).map_or(0, |shape| shape.id);
                return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
            }
            wanted.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
            lists.insert(*named, wanted.into());
        }
        for (at, named, _) in &self.nodes {
            let job = match lists.get(named) {
                Some(list) => TabJob::Whole(Arc::clone(list)),
                None => TabJob::Add(Arc::clone(&added)),
            };
            jobs.insert(at.path.clone(), job);
        }
        Ok(jobs)
    }
}
