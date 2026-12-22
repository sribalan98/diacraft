//! The masters index: the prologue and epilogue it shares with the pages index, and its child loop.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master};
use diacraft_opc::xml::Node;
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price;
use diacraft_sheetxml::price::arc_str;

use super::InsertFirst;
use crate::error::{LimitKind, VsdxError};
use crate::ns::ScopeExt;
use crate::read::held::Derived;
use crate::read::part_open::{OpenedPart, PartKind};
use crate::read::reader::{Reader, RelMap};

/// The index part that is opened: the masters or the pages.
#[derive(Clone, Copy)]
pub(super) enum IndexKind {
    Masters,
    Pages,
}

/// An index part opened: its name, its root and scope, its relationships and the rows planned ahead.
pub(super) struct IndexPart {
    pub kind: IndexKind,
    pub part: String,
    pub opened: OpenedPart,
    pub rels: RelMap,
    pub derived: Derived,
}

impl Reader<'_> {
    /// Opens the index part of `doc_rels`: the target of its relationship, checked and held, with its relationships and rows planned ahead.
    pub(super) fn open_index_part(&mut self, doc_rels: &diacraft_opc::Rels, kind: IndexKind) -> Result<Option<IndexPart>, VsdxError> {
        let (rel_word, row, row_rel) = index_words(kind);
        let Some(part) = self.target_of(doc_rels, &super::rel_type(super::VIS, rel_word)) else {
            return Ok(None);
        };
        let Some(opened) = self.open_part(&part, part_kind(kind))? else {
            return Ok(None);
        };
        self.rebuild(&part)?;
        let rels = RelMap::new(self.rels_of(&part)?);
        let derived = Derived::default();
        self.plan_ahead(&opened.root, &opened.sc, &rels, row, &super::rel_type(super::VIS, row_rel));
        Ok(Some(IndexPart { kind, part, opened, rels, derived }))
    }

    /// Ends an index part's read: its rows are filled into the document, its rest kept, its rows held and its trees let go.
    pub(super) fn close_index_part(&mut self, index: IndexPart, doc: &mut Document, assign: impl FnOnce(&mut Document)) -> Result<(), VsdxError> {
        let IndexPart { kind, part, opened, rels, derived } = index;
        let OpenedPart { root, held, sc, kept } = opened;
        self.end_ahead();
        assign(doc);
        let key = match kind {
            IndexKind::Masters => "Masters",
            IndexKind::Pages => "Pages",
        };
        self.put_rest(&mut doc.ext, key, kept)?;
        self.hold_rows(&part, rels.rows(), &derived.ids)?;
        self.finish_derived(derived);
        drop(sc);
        drop(root);
        self.give_bytes(held);
        Ok(())
    }

    /// The child loop of the masters index: every `Master` row read and its part parsed, with the rows that are no master kept in place.
    pub(super) fn master_row(&mut self, index: &mut IndexPart) -> Result<Vec<Arc<Master>>, VsdxError> {
        let IndexPart { part, opened, rels, derived, .. } = index;
        let OpenedPart { root, sc, kept, .. } = opened;
        let mut unique_ids: HashSet<String> = HashSet::new();
        let mut masters: Vec<Arc<Master>> = Vec::new();
        for node in &root.children {
            let Node::El(child) = node else {
                self.pass_other(&mut kept.kept, masters.len(), node)?;
                continue;
            };
            let csc = sc.enter(child);
            // A child that is no master (another element, a `MasterShortcut`, whose `ShortcutURL` is never fetched) is held in place.
            if !csc.ns_of(child).is_ours() || !child.is("Master") {
                self.pass_element(&mut kept.kept, masters.len(), child)?;
                continue;
            }
            if masters.len() >= self.caps.masters {
                return Err(VsdxError::Limit { kind: LimitKind::Masters, max: self.caps.masters as u64 });
            }
            let Some(mut master) = self.read_master_row(child, &csc, part)? else {
                self.pass_element(&mut kept.kept, masters.len(), child)?;
                continue;
            };
            if let Some(unique) = &master.unique_id
                && !unique_ids.insert(unique.to_string())
            {
                self.notes
                    .warn("duplicate_master_unique_id", || format!("two masters have one UniqueID (master {}); they are not merged", master.id));
            }
            let at = masters.len();
            if self.master_index.insert_first(master.id, at) {
                self.notes.warn("duplicate_master_id", || format!("two masters have ID {}; the first is the one found", master.id));
            }
            let parsed = match master.rel_id.clone().as_deref() {
                None => None,
                Some(id) => match self.row_part(rels, id, &super::rel_type(super::VIS, "master"), "master", master.id, part) {
                    Some((target, whole)) => {
                        let parsed = self.parse_content_part(&target, true)?;
                        if parsed.is_some() {
                            // The part was read as this master's: its name is the master's, and the row is the master's too when it says no more than the
                            // master's fields do.
                            self.take_bytes(arc_str(target.len()))?;
                            master.part_name = Some(Arc::from(target.as_str()));
                            if whole {
                                self.derive(derived, id)?;
                            }
                        }
                        parsed
                    }
                    None => None,
                },
            };
            if let Some(parsed) = &parsed {
                master.shapes = parsed.shapes.clone();
                master.connects = parsed.connects.clone();
                self.attach_rest(&mut master.ext, &parsed.ext)?;
                self.notes.report.stats.max_shapes_in_a_master =
                    self.notes.report.stats.max_shapes_in_a_master.max(parsed.shape_count.saturating_sub(parsed.markers));
            }
            self.masters_parsed.push(parsed);
            self.masters_read += 1;
            self.take_bytes(push_bytes(masters.len(), price::POINTER_BYTES))?;
            masters.push(Arc::new(master));
        }
        Ok(masters)
    }
}

fn index_words(kind: IndexKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        IndexKind::Masters => ("masters", "Master", "master"),
        IndexKind::Pages => ("pages", "Page", "page"),
    }
}

fn part_kind(kind: IndexKind) -> PartKind {
    match kind {
        IndexKind::Masters => PartKind::Masters,
        IndexKind::Pages => PartKind::Pages,
    }
}
