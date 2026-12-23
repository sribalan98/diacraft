//! What the splice of a part keeps of each page it applies (the new shapes of a page the save adds included), for the checks of the bytes made and the new index.

use super::compare;
use super::compare::PageDiff;
use crate::index::PageShapes;
use crate::write::EditedTag;
use crate::write::GluedBack;
use crate::write::PagedAttrs;
use crate::write::PagedParas;
use crate::write::PagedStyles;
use crate::write::PagedZero;
use crate::write::ReadBack;
use crate::write::changes::plan;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::PartKind;
use std::collections::HashMap;
use std::sync::Arc;

/// What the splice of a part keeps of each page it applies (the new shapes of a page the save adds included), for the checks of the bytes made and the new index.
#[derive(Default)]
pub(crate) struct PageOutputs {
    /// Each page changed: its place in the model and its new index.
    pub(in crate::write) applied: Vec<(usize, PageShapes)>,
    /// Which elements are gone, by the page's place in the part's scan.
    pub(in crate::write) gone: HashMap<u32, Vec<bool>>,
    /// The ordinal each element of a page has after the save, by the page's place in the part's scan.
    pub(in crate::write) new_ords: HashMap<usize, Vec<u32>>,
    pub(in crate::write) texts: Vec<PagedParas>,
    pub(in crate::write) inserted: Vec<PagedStyles>,
    pub(in crate::write) zero: Vec<PagedZero>,
    pub(in crate::write) read_back: Vec<ReadBack>,
    pub(in crate::write) kid_edits: Vec<PagedAttrs>,
    pub(in crate::write) tier2: Vec<(usize, u32, Arc<crate::ext::payload::Tier2>)>,
    pub(in crate::write) new_tags: Vec<EditedTag>,
    pub(in crate::write) glued: Vec<GluedBack>,
}

impl PageOutputs {
    /// Takes what the application of one page's changes left: `at` is the page's place in the part's scan and its place among the part's pages after the save,
    /// `original` says the page is one the file has (a page the save adds has no element to say what is gone of).
    pub(in crate::write) fn record(
        &mut self,
        editor: &mut Editor<'_, '_>,
        kind: PartKind,
        diff: &PageDiff,
        at: (usize, usize),
        original: bool,
        mut done: plan::Applied,
    ) {
        let (scan_at, now_at) = at;
        self.record_edits(editor, diff, now_at, &done);
        self.record_edited_tier2(editor, diff, &done);
        self.record_new_shapes(diff, now_at, &mut done);
        self.record_glued_ends(diff, &done);
        for (ordinal, attrs) in &done.new_tags {
            self.new_tags.extend(attrs.iter().filter(|_| *ordinal != 0).map(|(ns, local)| EditedTag {
                kind,
                page: now_at,
                ordinal: *ordinal,
                ns: *ns,
                local,
            }));
        }
        if original {
            self.gone.insert(u32::try_from(scan_at).unwrap_or(u32::MAX), done.gone);
            self.new_ords.insert(scan_at, done.new_ord);
        }
        self.applied.push((diff.page_at, done.shapes));
    }

    /// The ids of a new connector's targets and the edits written on the page's shapes.
    fn record_edits(&mut self, editor: &mut Editor<'_, '_>, diff: &PageDiff, now_at: usize, done: &plan::Applied) {
        // A new connector's targets are given ids of the form `id` and a number above the largest the part holds; a page's shapes take as many as there are connections
        // at most, and the next page's go on from there, so that no id is given twice in a part that several pages changed.
        editor.max_id = editor.max_id.saturating_add(diff.new_connects.len() as u64).saturating_add(diff.glue.len() as u64);
        for change in diff.shapes.iter().filter(|c| c.text.is_some()) {
            let now = done.new_ord.get(change.ord as usize).copied().unwrap_or(0);
            let paras: Vec<(usize, String)> = change.text.iter().flat_map(|t| t.written()).collect();
            if now != 0 {
                if let Some(t) = &change.text {
                    self.read_back.push(ReadBack {
                        page_at: diff.page_at,
                        ordinal: now,
                        paragraphs: t.new.len().saturating_add(usize::from(t.in_data)),
                        written: paras.clone(),
                    });
                }
                self.texts.push((now_at, now, paras));
            }
        }
        for (ord, styles) in std::mem::take(&mut editor.inserted) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.inserted.push((now_at, now, styles));
            }
        }
        for (ord, expect) in std::mem::take(&mut editor.zero) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.zero.push((now_at, now, expect));
            }
        }
        for (ord, attrs) in std::mem::take(&mut editor.kid_edits) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.kid_edits.push((now_at, now, attrs));
            }
        }
    }

    /// The shapes of the file an edit gave a tier 2.
    fn record_edited_tier2(&mut self, editor: &mut Editor<'_, '_>, diff: &PageDiff, done: &plan::Applied) {
        // The shapes of the file an edit gave a tier 2 are read back as the new shapes are (a duplicate `ID` written by an edit reads the shape as a copy, and is
        // refused, never saved).
        for (ord, carried) in std::mem::take(&mut editor.tier2_edited) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.tier2.push((diff.page_at, now, carried));
            }
        }
    }

    /// What was written on the new shapes.
    fn record_new_shapes(&mut self, diff: &PageDiff, now_at: usize, done: &mut plan::Applied) {
        // What was written on the new shapes is read back as what was written on the others is: their paragraphs and their geometry elements.
        for (ordinal, paras) in std::mem::take(&mut done.new_texts) {
            if ordinal != 0 {
                self.texts.push((now_at, ordinal, paras));
            }
        }
        for (ordinal, attrs) in std::mem::take(&mut done.new_kids) {
            if ordinal != 0 {
                self.kid_edits.push((now_at, ordinal, attrs));
            }
        }
        for (ordinal, carried) in std::mem::take(&mut done.new_tier2) {
            self.tier2.push((diff.page_at, ordinal, carried));
        }
    }

    /// The ends of connectors of the file that were glued or taken off their shapes.
    fn record_glued_ends(&mut self, diff: &PageDiff, done: &plan::Applied) {
        // The ends of connectors of the file that were glued or taken off their shapes: where each connector and each shape it is glued to stands after the save (a shape the model made
        // stands after the elements of the file, at the place its number among the new shapes gives).
        if !diff.glue.is_empty() {
            // Not `new_ord.len() - diff.new.len()`: the figures of groups are numbered after the new shapes.
            let pseudo = done.first_new;
            let new_at: HashMap<u32, usize> = diff.new.iter().enumerate().map(|(k, n)| (n.shape.id, k)).collect();
            for edit in &diff.glue {
                let Some(connector) = done.new_ord.get(edit.ord as usize).copied().filter(|o| *o != 0) else { continue };
                let to = match edit.to {
                    None => None,
                    Some(to) => {
                        let after = match to.at {
                            compare::Joined::Ord(o) => done.new_ord.get(o as usize).copied(),
                            compare::Joined::New(id) => new_at.get(&id).and_then(|k| done.new_ord.get(pseudo.saturating_add(*k))).copied(),
                        };
                        match after.filter(|o| *o != 0) {
                            Some(o) => Some((o, to.part)),
                            None => continue,
                        }
                    }
                };
                self.glued.push(GluedBack { page_at: diff.page_at, connector, start: edit.start, to });
            }
            // The ends of a group whose side ids the save changed are read back too: they stand as the model has them.
            let after = |o: u32| done.new_ord.get(o as usize).copied().filter(|n| *n != 0);
            for end in diff.renumber.iter().filter(|end| end.id.is_some()) {
                let (Some(connector), Some(target)) = (after(end.ord), after(end.target)) else { continue };
                self.glued.push(GluedBack { page_at: diff.page_at, connector, start: end.start, to: Some((target, end.row.saturating_add(100))) });
            }
        }
    }
}
