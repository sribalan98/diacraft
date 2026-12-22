//! The passes of an edited flat save ([`super::edited()`]), each scanning what the one before made, and the checks of the document made.

use std::borrow::Cow;
use std::collections::BTreeSet;

use diacraft_doc::Document;

use super::super::super::super::changes::compare::Diff;
use super::super::super::super::markup::scan::{Fam, PartKind};
use super::super::super::super::{PartCtx, PartOut, PartSplice, SaveNote, WriteError, WriteWork, orphaned_markers, splice_part};
use super::super::super::styles::markers::Def;
use super::super::parts::Source;
use super::{THE_DOCUMENT, ensure_styles};
use crate::index::{OriginalPackage, PageSource};
use crate::limits::Limits;

/// The parts a flat save made, with the styles and markers each pass took over to the next.
pub(super) struct PassState {
    pub(super) outs: Vec<(PartKind, PartOut)>,
    pub(super) taken: Vec<(Fam, String)>,
    pub(super) needs: BTreeSet<Def>,
    pub(super) orphans: BTreeSet<Def>,
}

/// The markers of DiaCraft's name that a style named before the save and none names after it: the second pass takes them out of `office:styles`.
/// In a flat document the first pass looks at every style of the document, so what it finds named no more is named by none.
pub(super) fn orphan_markers() -> BTreeSet<Def> {
    BTreeSet::new()
}

/// Each pass scans what the one before made: the document is held as `current`, the original's bytes until a pass makes new ones.
pub(super) fn run_passes<'a>(
    doc: &Document,
    original: &OriginalPackage<'a>,
    diff: &Diff,
    limits: &Limits,
    work: &mut WriteWork,
    notes: &mut Vec<SaveNote>,
    state: &mut PassState,
) -> Result<Cow<'a, [u8]>, WriteError> {
    let by_part = |kind: PartKind| -> Vec<&super::super::super::super::changes::compare::PageDiff> {
        diff.pages
            .iter()
            .filter(|p| {
                p.any() && matches!((kind, p.source), (PartKind::Content, PageSource::Page(_)) | (PartKind::Styles, PageSource::MasterPage(_)))
            })
            .collect()
    };
    let pages_plan = &diff.pages_plan;
    let plans = &pages_plan.plans;
    let mut current: Cow<'a, [u8]> = Cow::Borrowed(original.bytes);
    for kind in [PartKind::Content, PartKind::Styles] {
        let pages = by_part(kind);
        let background = !pages_plan.back.layout_ops.is_empty();
        if pages.is_empty()
            && !(kind == PartKind::Styles && (!plans.is_empty() || background || !state.needs.is_empty() || !state.orphans.is_empty()))
        {
            continue;
        }
        // The markers of the line ends the first pass named go into `office:styles`, which a document that has none is given first, at its place.
        if kind == PartKind::Styles && !state.needs.is_empty() {
            current = ensure_styles(current, limits, work)?;
        }
        let ctx = PartCtx {
            plans: pages_plan,
            structure: &diff.structure,
            added: &[],
            doc,
            taken: &state.taken,
            markers: &state.needs,
            orphans: &state.orphans,
            styles: &super::super::super::styles::newstyles::Plan::default(),
            layers: &[],
            layer_flags: &[],
        };
        // A flat document is both parts: the name of the part is no one's here (`Source::Flat` gives the document for any).
        let made = splice_part(PartSplice {
            source: &mut Source::Flat(&current),
            name: "office:document",
            kind,
            pages: &pages,
            held: original.index,
            part_ctx: &ctx,
            pictures: None,
            limits,
            work,
            notes,
        })?;
        let (part, out) = made;
        state.taken.extend(out.styles.iter().map(|s| (s.family, s.name.clone())));
        if kind == PartKind::Content {
            state.needs.clone_from(&out.markers);
            state.orphans = orphaned_markers(&part, &out.marker_refs, limits, work)?;
        }
        current = Cow::Owned(part);
        state.outs.push((kind, out));
    }
    Ok(current)
}

/// Last, so that a refusal of the checks above says what is wrong with the document first: no start tag of the document made names an attribute twice.
pub(super) fn check_unique_document(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    super::super::super::unique::check_part(THE_DOCUMENT, bytes, limits, work)
}

/// First among the writer's notes: a caller shows the first of them, and there is one note for each rectangle.
pub(super) fn note_outlines(notes: &mut Vec<SaveNote>, work: &WriteWork) {
    if work.outline_rectangles > 0 {
        notes.insert(0, crate::SaveNote::OutlinesOverBudget { shapes: work.outline_rectangles });
    }
}
