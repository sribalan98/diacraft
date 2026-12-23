//! The phases of a save spliced into a file: preparing the work, opening the package, reading the baseline, planning the changes and copying an unedited file.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::beside::Beside;
use crate::Form;
use crate::ReadReport;
use crate::index::{OriginalPackage, ReadCost};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::splice::package::media::Retype;
use crate::write::splice::package::parts::Source;
use crate::write::{
    WriteError, WriteOptions, WriteWork, Written, baseline_error, bookkeeping::meta, changes::compare, check_index, check_memory, dated,
    fingerprint_of, growth, read, save_limits, splice,
};
use crate::write::{changes, elements, elements::layers::NewLayer};

/// What reading the original again gives: the model it reads, the report, its cost and the figures of the caller's model.
pub(in crate::write) struct Baseline {
    pub(in crate::write) doc: Document,
    pub(in crate::write) report: ReadReport,
    pub(in crate::write) cost: ReadCost,
    pub(in crate::write) figures: crate::figures::Figures,
}

/// Prepares the work of a save from its options, and checks the thumbnail it asks to write.
pub(in crate::write) fn prepare_save(doc: &Document, options: &WriteOptions, work: &mut WriteWork) -> Result<(), WriteError> {
    let limits = &options.limits;
    work.member_positions = false;
    work.member_group_edits.clear();
    work.moved_pages.clear();
    work.stamped_groups.clear();
    work.step_cap = limits.max_write_steps;
    work.byte_cap = limits.max_write_bytes;
    work.figures = Arc::clone(&options.group_figures);
    work.hidden_text = Arc::clone(&options.hidden_text);
    work.sides = crate::ext::docfile::keyed_sides(doc, &options.group_sides, work)?;
    work.shown = Arc::clone(&options.shown_effects);
    work.shown_before = Arc::clone(&options.shown_effects_before);
    // A save into a file whose macro project of the other format the caller chose to leave out leaves it out of DiaCraft's document file (the file a model save made with
    // `drop_macros`, saved into again, is as that save made it).
    work.drop_macros = options.drop_macros;
    work.outline_rectangles = 0;
    if let Some(thumbnail) = &options.thumbnail {
        meta::check_thumbnail(thumbnail, limits)?;
    }
    Ok(())
}

/// The save of a flat drawing, or of a package as one flat document; `None` for a package saved as a package.
pub(in crate::write) fn flat_save(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Option<Written>, WriteError> {
    // A flat drawing has no package: its save is one document (`flat.rs`); so is the save of a package as a flat document.
    if Form::of(original.bytes) == Form::Flat || options.form == Some(Form::Flat) {
        return splice::package::flat::write(doc, original, options, work).map(Some);
    }
    Ok(None)
}

/// Opens the package, asks what a kind change writes and checks the index against the file before a byte of it is read again.
pub(in crate::write) fn open_package<'a>(
    doc: &Document,
    original: &OriginalPackage<'a>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<(Opened<'a>, Option<Retype>), WriteError> {
    let limits = &options.limits;
    // The package is opened first: its directory states the size of every part, which is what a save holds beside the models.
    let opened = crate::package::open(original.bytes, limits, &mut work.package).map_err(WriteError::Original)?;
    // What a save that asked for a kind writes of it, and a package that cannot state another kind is refused here, before a byte of the file is read again.
    let retype = splice::package::media::wanted(&opened, options.variant)?;
    // An index no read made, or one that is not the drawing's, is refused before a byte is read: the cost it carries is what the gate goes by.
    check_index(doc, original.index, limits)?;
    // An index a save made goes with the bytes that save made: the baseline it holds for the pages the save changed is the model as saved.
    if original.index.fingerprint().is_some_and(|f| *f != fingerprint_of(&opened)) {
        return Err(WriteError::Mismatch(
            "the index is the one a save made for other bytes than these: a save's index goes with the package that save gave",
        ));
    }
    Ok((opened, retype))
}

/// Reads the original again as the baseline, charges the model grown since its read and holds the read to the save's memory.
pub(in crate::write) fn read_baseline(
    doc: &Document,
    original: &OriginalPackage<'_>,
    opened: &Opened<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Baseline, WriteError> {
    let limits = &options.limits;
    // The caller's model as it is now, against the model the read made: what it has grown by since is memory the save holds beside it
    // (2 GB of text put into cells after the read was not charged by a gate that went by the read's cost alone).
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    work.model_shapes = figures.shapes;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    let beside = Beside::of(original.bytes, opened, original.index, grown);
    // The caller's model is alive while the file is read again, so the read is charged against what the model holds: a
    // save whose estimate is past the memory it may hold is refused here, before the read, and the read itself is held to what is left.
    work.estimated_memory = beside.holds(original.index.read_cost());
    work.memory_cap = limits.max_write_memory;
    let baseline_limits = save_limits(limits, original.index.read_cost(), &beside)?;
    let (baseline, report) = read(original.bytes, &baseline_limits).map_err(|e| baseline_error(e, &baseline_limits, limits))?;
    // The markers the file's data gave the drawing read are taken out of it as they are of the model.
    let (baseline, base_markers) = match crate::delmarkers::take(&baseline) {
        Some((without, markers)) => (without, Arc::new(markers)),
        None => (baseline, Arc::default()),
    };
    work.base_del_markers = base_markers;
    // And its groups are put under the names the file holds them by, as the model's are.
    let (renamed, given) = crate::given::take(&baseline, Some(&report.index), &Default::default());
    work.base_given = Arc::new(given);
    let baseline = crate::ext::connects::take_of_file(renamed.unwrap_or(baseline), work);
    let cost = report.work.cost();
    work.file_styles.clone_from(&report.native.styles);
    work.take_markup_layers(&report.native);
    // The index the caller passed may have said less than the file costs: what the read cost is checked again, now that it is known.
    work.estimated_memory = work.estimated_memory.max(beside.holds(&cost));
    check_memory(&cost, &beside, limits)?;
    work.memory_room = limits.max_write_memory.saturating_sub(work.estimated_memory);
    work.set_tree_room(&cost, limits);
    work.baseline_read = report.work;
    Ok(Baseline { doc: baseline, report, cost, figures })
}

/// Compares the model with the baseline and plans the pages, the document file and the style sheets of the save.
pub(in crate::write) fn compare_and_plan(
    doc: &Document,
    opened: &mut Opened<'_>,
    original: &OriginalPackage<'_>,
    baseline: &Document,
    report: &ReadReport,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<changes::compare::Diff, WriteError> {
    let mut diff = compare::compare(doc, baseline, original.index, &report.index, limits, work)?;
    // The master pages and layouts of the pages, and those of the background pages.
    diff.pages_plan = splice::styles::pages::plan(&mut Source::Package(opened), &diff, doc, (original.index, &report.masters.0), limits, work)?;
    // DiaCraft's document file: what the model holds of the document that the file lacks, or lacks now.
    let old_file = match opened.archive.position(crate::ext::docfile::PATH) {
        Some(at) => Some(opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?),
        None => None,
    };
    // A layer the save declares in the document's layer set is read on every page that reads that set: the document file is planned against the markup as it will be.
    // A page with a layer set of its own reads that set with the flags the save writes in it.
    let own_flags: HashMap<usize, &[NewLayer]> =
        diff.pages.iter().filter(|p| !p.layer_flags.is_empty()).filter_map(|p| Some((p.held_at?, p.layer_flags.as_slice()))).collect();
    let declared;
    let native = if diff.new_layers.is_empty() && diff.layer_flags.is_empty() && own_flags.is_empty() {
        &report.native
    } else {
        let own = |h| report.index.page(h).is_some_and(|p| p.own_layers());
        declared = elements::layers::native_with(&report.native, &diff.new_layers, &diff.layer_flags, own, &own_flags, work)?;
        &declared
    };
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held: original.index, fresh: &report.index };
    diff.docfile = crate::ext::docfile::plan(doc, baseline, native, (&elements, &diff.pages_plan.back.entries), old_file.as_deref(), limits, work)?;
    // The style sheets the file lacks: each is an empty common style of `styles.xml` (`newstyles.rs`), and the document file carries its sheet.
    diff.styles = splice::styles::newstyles::plan(doc, baseline, &work.file_styles, &mut work.cells_compared, work.model_path)
        .map_err(WriteError::Unsupported)?;
    Ok(diff)
}

/// Writes the names a shape's parent is written with, for the shapes whose links changed and for the new shapes that name a style sheet.
pub(in crate::write) fn name_parent_styles(doc: &Document, baseline: &Document, diff: &mut changes::compare::Diff, work: &mut WriteWork) {
    // The names a shape's parent is written with: for a shape of the file whose links changed, and for a new shape whose links name a style sheet.
    let named = |sheet: &diacraft_doc::Sheet| [sheet.links.line, sheet.links.fill, sheet.links.text].iter().any(|l| l.is_some_and(|id| id != 0));
    if diff
        .pages
        .iter()
        .any(|p| p.shapes.iter().any(|s| s.style.as_ref().is_some_and(|e| e.parent.is_some())) || p.new.iter().any(|n| named(&n.shape.sheet)))
    {
        work.cells_compared = work.cells_compared.saturating_add(doc.styles.len() as u64);
        let names = splice::styles::newstyles::names_by_id(doc, baseline, &work.file_styles, &diff.styles.new);
        diff.styles.names = names;
        work.cells_compared = work.cells_compared.saturating_add(doc.styles.len() as u64);
        diff.styles.paragraph = splice::styles::newstyles::paragraph_ids(doc, baseline);
    }
}

/// The save of a model that is not edited: the file copied, the kind stated when another was asked for, a first save's thumbnail and a Save As's time.
pub(in crate::write) fn unedited_save(
    opened: &mut Opened<'_>,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    version: Option<&str>,
    retype: Option<Retype>,
    copies: Vec<crate::write::SaveNote>,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    let limits = &options.limits;
    // The file copied, and the two statements of the media type changed when the other kind was asked for: the model is not edited either way. The first
    // save of a new drawing also gives a package that has none the thumbnail it was passed (`first.rs`).
    let first_thumbnail = options.thumbnail.as_deref().filter(|_| options.first_save && opened.archive.position(meta::THUMBNAIL).is_none());
    let (bytes, mut notes) = match (first_thumbnail, retype) {
        (Some(thumbnail), retype) => splice::package::first::copy_with_thumbnail(opened, thumbnail, retype, limits, work)?,
        (None, Some(retype)) => splice::package::media::retyped_copy(opened, retype, limits, work)?,
        (None, None) => (splice::package::archive::copy_all(opened, limits, work)?, Vec::new()),
    };
    // An unedited Save As writes the save's time all the same.
    let bytes = match options.modified.as_deref().filter(|_| options.save_as) {
        Some(date) => match dated(&bytes, date, version, limits, work)? {
            Some(dated) => dated,
            None => {
                notes.push(crate::write::SaveNote::MetaNotUpdated);
                bytes
            }
        },
        None => bytes,
    };
    notes.extend(copies);
    Ok(Written { bytes, index: original.index.clone(), notes, edited: false, work: work.clone() })
}
