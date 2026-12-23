//! The start of a flat save: the kind asked for, the baseline read and compared with the model, and what a flat drawing refuses of its own (a change
//! of master pages, a group's data).

use diacraft_doc::Document;

use super::super::super::super::changes::compare::{self, Diff};
use super::super::super::super::{
    Beside, SaveNote, WriteError, WriteOptions, WriteWork, baseline_error, check_index, check_memory, growth, save_limits,
};
use super::super::super::styles::pages;
use super::super::parts::Source;
use super::{WORDS_FLAT_BACKGROUND, flat_fingerprint, media_to_write};
use crate::package::flat::Head;
use crate::{Figures, OriginalPackage, ReadCost, ReadReport, ShapeIndex, Variant, read};

/// What a flat save began with: the kind asked for, the model's figures and the baseline read.
pub(super) struct Begun {
    pub(super) media: Option<Variant>,
    pub(super) figures: Figures,
    pub(super) grown: u64,
    pub(super) beside: Beside,
    pub(super) baseline: Document,
    pub(super) report: ReadReport,
}

/// The baseline compared with the model, its edit plan made and its read cost.
pub(super) struct Compared {
    pub(super) baseline: Document,
    pub(super) diff: Diff,
    pub(super) cost: ReadCost,
}

/// What a save that asked for a kind writes of it: refused before the file is read when the root cannot say it.
pub(super) fn begin(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
    head: Option<&Head>,
) -> Result<Begun, WriteError> {
    let limits = &options.limits;
    let media = media_to_write(head, options.variant)?;
    check_index(doc, original.index, limits)?;
    if original.index.fingerprint().is_some_and(|f| *f != flat_fingerprint(original.bytes)) {
        return Err(WriteError::Mismatch(
            "the index is the one a save made for other bytes than these: a save's index goes with the document that save gave",
        ));
    }
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    let beside = Beside::flat(original.bytes, original.index, grown);
    work.estimated_memory = beside.holds(original.index.read_cost());
    work.memory_cap = limits.max_write_memory;
    let baseline_limits = save_limits(limits, original.index.read_cost(), &beside)?;
    let (baseline, report) = read(original.bytes, &baseline_limits).map_err(|e| baseline_error(e, &baseline_limits, limits))?;
    Ok(Begun { media, figures, grown, beside, baseline, report })
}

/// The markers the file's data gave the drawing read are taken out of it as they are of the model.
pub(super) fn compare_flat(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
    baseline: Document,
    report: &ReadReport,
    beside: &Beside,
) -> Result<Compared, WriteError> {
    let limits = &options.limits;
    let (baseline, base_markers) = match crate::delmarkers::take(&baseline) {
        Some((without, markers)) => (without, std::sync::Arc::new(markers)),
        None => (baseline, std::sync::Arc::default()),
    };
    work.base_del_markers = base_markers;
    let baseline = crate::ext::connects::take_of_file(baseline, work);
    work.flat = true;
    let cost = report.work.cost();
    work.estimated_memory = work.estimated_memory.max(beside.holds(&cost));
    check_memory(&cost, beside, limits)?;
    work.memory_room = limits.max_write_memory.saturating_sub(work.estimated_memory);
    work.set_tree_room(&cost, limits);
    work.take_markup_layers(&report.native);
    work.baseline_read = report.work;
    let mut diff = compare::compare_with(doc, &baseline, original.index, &report.index, true, limits, work)?;
    diff.pages_plan = pages::plan(&mut Source::Flat(original.bytes), &diff, doc, (original.index, &report.masters.0), limits, work)?;
    Ok(Compared { baseline, diff, cost })
}

/// A flat drawing takes a layout of a background page edited where it is, and no other change of the master pages.
pub(super) fn check_background(diff: &Diff) -> Result<(), WriteError> {
    let back = &diff.pages_plan.back;
    if !(back.masters.is_empty() && back.removed.is_empty() && back.relayout.is_empty() && back.pages.is_empty() && back.layouts.is_empty()) {
        return Err(WriteError::Unsupported(WORDS_FLAT_BACKGROUND));
    }
    Ok(())
}

/// **A group's own data has no place in a flat file**: a package keeps it in the document file's `group` entries, which a flat drawing has none of, and the comparison above
/// leaves a group's data to them (`compare::classify`), so a change of it was no edit and was dropped without a word. Refused in words, edited or not, with nothing written.
pub(super) fn check_group_data(
    doc: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    baseline: &Document,
    diff: &Diff,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held, fresh };
    crate::ext::docfile::refuse_flat_group_data(doc, baseline, &elements, work)?;
    Ok(())
}

/// The shapes read as copies of another (their style carries a DiaCraft id an earlier shape carries): said on every save, edited or not.
pub(super) fn copy_notes(report: &ReadReport) -> Vec<SaveNote> {
    super::super::super::super::duplicate_notes(&report.index)
}

/// DiaCraft's extension is a model field of its own: it is written when the model has changed it from the document's.
pub(super) fn extension_differs(doc: &Document, baseline: Document) -> bool {
    doc.diacraft != baseline.diacraft
}
