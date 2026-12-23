//! The phases of writing a drawing from the model alone: the save's checks, the carried objects, the package made, the splice and its notes.

use std::sync::Arc;

use diacraft_doc::Document;

use super::document;
use super::plan::Plan;
use super::strip_carried;
use crate::{Form, Limits, OriginalPackage, SaveNote, ShapeIndex, WriteError, WriteOptions, WriteWork, Written};

/// The model the objects carried in it gave, and that model without the VSDX relationships that named them.
pub(super) struct CarriedDocs {
    pub(super) carried: Option<super::objects::Carried>,
    pub(super) stripped: Option<Document>,
}

/// What the first splice pass left for the text stamp and the notes.
pub(super) struct Splice {
    pub(super) model: Document,
    pub(super) stamped: bool,
    pub(super) splice: WriteOptions,
    pub(super) first_work: WriteWork,
    pub(super) spliced: Result<Written, WriteError>,
}

/// The save's caps, the styles of the shapes that have moved to the other part, the forms of an earlier ODF version, the thumbnail check and the one refusal rule, before anything is made. Gives
/// the drawing to write when it is not `doc` itself ([`super::moved_shapes`]).
pub(super) fn prepare_save(doc: &Document, options: &WriteOptions, work: &mut WriteWork) -> Result<Option<Document>, WriteError> {
    let limits = &options.limits;
    work.step_cap = limits.max_write_steps;
    work.byte_cap = limits.max_write_bytes;
    let settled = super::moved_shapes::settled(doc, limits, work)?;
    let doc = settled.as_ref().unwrap_or(doc);
    // The forms of an earlier ODF version the save writes in 1.4's: worked out once, before anything is written.
    crate::ext::odf14::prepare(doc, work)?;
    if let Some(thumbnail) = &options.thumbnail {
        super::super::bookkeeping::meta::check_thumbnail(thumbnail, limits)?;
    }
    if options.form == Some(Form::Flat) {
        return Err(WriteError::Unsupported(super::WORDS_FLAT));
    }
    // The one rule a save across calls too: what this writer refuses of the drawing it is given, before anything is made.
    if let Some(words) = super::model_refusal(doc) {
        return Err(WriteError::Unsupported(words));
    }
    Ok(settled)
}

/// A VSDX OLE object is written as an ODF object frame: the model it is rewritten in is the one this save writes (objects.rs).
/// The relationships that named the objects the save wrote as object frames are no held data: the frames say them.
pub(super) fn carry_and_strip(doc: &Document, work: &mut WriteWork) -> Result<CarriedDocs, WriteError> {
    let carried = super::objects::carry(doc, work)?;
    let stripped = carried.as_ref().filter(|c| !c.rels.is_empty() && c.doc.vsdx.is_some()).map(|c| {
        let mut d = c.doc.clone();
        if let Some(held) = d.vsdx.as_mut() {
            Arc::make_mut(held).rels.retain(|r| !c.rels.contains(&(r.source.to_string(), r.id.to_string())));
        }
        d
    });
    Ok(CarriedDocs { carried, stripped })
}

/// The plan of the package and the package made from it, after the relationships of carried objects are no held data.
pub(super) fn plan_and_build<'a>(
    doc: &'a Document,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<(Plan<'a>, super::package::Built), WriteError> {
    work.drop_macros = options.drop_macros;
    let plan = super::plan::of(doc, options)?;
    let built = super::package::build(doc, &plan, options, work)?;
    Ok((plan, built))
}

/// The package is read as the file a drawing was opened from is, for the index the splice maps the model's shapes by.
pub(super) fn read_package(base: &[u8], limits: &Limits) -> Result<ShapeIndex, WriteError> {
    let (_, report) = crate::read(base, limits).map_err(super::made_error)?;
    Ok(report.index)
}

/// The page the package is made for is the model's first page: the splice matches pages by `ID`, and the package, which has no document file to say it, reads its page as number 0.
/// A model that holds pages the `.odg` reader made has the package made with those pages, in the model's order: each is given its `ID`.
pub(super) fn set_package_page(index: &mut ShapeIndex, doc: &Document, plan: &Plan<'_>) {
    let slots = document::slot_pages(doc);
    if slots.is_empty() {
        index.set_page_id(0, plan.first_page_id);
    } else {
        for (at, page) in slots.iter().enumerate() {
            index.set_page_id(at, page.id);
        }
    }
}

/// The model as a read of the package gives it back: the properties are the ones the package says, and the splice is handed the model with the VSDX data taken out of the document, its
/// pages and its styles. The first pass is made, and what it wrote is kept for the second pass when carried text asks for one.
pub(super) fn splice_model(
    doc: &Document,
    plan: &Plan<'_>,
    options: &WriteOptions,
    original: &OriginalPackage<'_>,
    work: &mut WriteWork,
) -> Result<Splice, WriteError> {
    // What the file carries of the VSDX data is made from the whole model, and the splice is handed the model with that data taken out of the document, its pages and its styles: it compares them with the
    // package it reads, which holds none of it (the shapes keep theirs: a new shape's tier 2 is made from them).
    work.built = Some(Arc::new(crate::ext::items::build(doc, options.drop_macros)?));
    let model = strip_carried(plan.model(doc));
    let stamped = options.content_unchanged;
    let splice = WriteOptions {
        // Held thumbnails are in the package already when the content is as it was read; otherwise the one passed is written, as an edited save does (a first save of a package that has none
        // writes it even when there is nothing to splice).
        thumbnail: if stamped { None } else { options.thumbnail.clone() },
        first_save: true,
        drop_macros: options.drop_macros,
        drop_objects: options.drop_objects,
        variant: None,
        form: None,
        content_unchanged: false,
        // The dates are the model's, which the caller sets: this splice makes a package of the model and is no save of a file.
        modified: None,
        save_as: false,
        limits: options.limits.clone(),
        pattern_tiles: options.pattern_tiles.clone(),
        group_figures: std::sync::Arc::clone(&options.group_figures),
        hidden_text: std::sync::Arc::clone(&options.hidden_text),
        group_sides: std::sync::Arc::clone(&options.group_sides),
        group_drawn: std::sync::Arc::clone(&options.group_drawn),
        shown_effects: std::sync::Arc::clone(&options.shown_effects),
        shown_effects_before: std::sync::Arc::clone(&options.shown_effects_before),
    };
    work.keep_meta = stamped;
    work.model_path = true;
    let first_work = work.clone();
    let spliced = super::super::write_taken(&model, Some(original), &splice, work);
    Ok(Splice { model, stamped, splice, first_work, spliced })
}

/// **A text carried in DiaCraft's data is stamped with the formatting its markup says**: what the first pass wrote is read as any file is, and the second pass writes the same file
/// with each such shape's `diacraft:fp-format` made from what the read gave. A read that cannot be made, and one that gives no text a formatting to stamp, leave the first pass's file.
pub(super) fn stamp_carried_texts(
    spliced: &mut Result<Written, WriteError>,
    model: &Document,
    limits: &Limits,
    splice: &WriteOptions,
    first_work: WriteWork,
    work: &mut WriteWork,
    original: &OriginalPackage<'_>,
) {
    if let Ok(first) = &*spliced
        && work.carried_texts > 0
        && let Some(formats) = super::formats_of(&first.bytes, model, limits, work)
        && !formats.is_empty()
    {
        // The second pass is of the same drawing: the shapes the first chose to write as rectangles are its too, with no second measure. It starts with what the first took of the caps,
        // may hold less memory by the first file held beside it, and one the caps no longer hold keeps the first pass's file, with what it took counted.
        let chosen = std::sync::Arc::clone(&work.outline_over);
        let second = super::super::beside_first(splice, first.bytes.len());
        let after_first = work.clone();
        *work = first_work;
        work.carry_consumed(&after_first);
        work.formats = formats;
        work.outline_known = Some(chosen);
        match super::super::write_taken(model, Some(original), &second, work) {
            Err(e) if super::super::save::budget::past_what_a_save_may_take(&e) => {
                let attempt = std::mem::replace(work, after_first);
                work.carry_consumed(&attempt);
            }
            result => *spliced = result,
        }
    }
}

/// Holds the caller's pages in the index, and writes the notes of what was left out, carried or stamped stale, and of the edited bookkeeping.
pub(super) fn finish_written(
    mut written: Written,
    given: &Document,
    doc: &Document,
    left: document::Left,
    signed: bool,
    stamped: bool,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    // **The next save is given the caller's drawing, not the copy spliced here**: the copy's pages lack what DiaCraft's document file carries of them, which a read of the file gives
    // back, so the index holds the caller's pages as the pages saved, and the caller's drawing saved again into the file is no edit.
    written.index.hold_pages_of(given);
    // What the model holds of the document that this save does not write: the pieces of the containers a part has no place for, the fill images, and the styles of the shapes' own families
    // (the shapes' own automatic styles are written with the shapes; the layers are written), and, by its kind, a piece whose prefixes nothing binds where it would go.
    if doc.ext.get().is_some() {
        let (images, own_styles) = document::unwritten(doc, work)?;
        let (definitions, styles) = (images.saturating_add(left.definitions), own_styles.saturating_add(left.styles));
        let (layers, containers) = (left.layers, left.containers);
        if definitions > 0 || layers > 0 || styles > 0 || containers > 0 {
            written.notes.push(SaveNote::DocumentDataUnwritten { definitions, layers, styles, containers });
        }
    }
    // What the file carries of the VSDX data, for the note: the classes of it, whether some is in the document file and the folder, and a macro project or objects that ride as bytes.
    if let Some(items) = work.built.take() {
        let shapes = work.carried_shapes > 0;
        let mut classes: Vec<&'static str> = Vec::new();
        if shapes {
            classes.push("shape data");
        }
        classes.extend(items.classes.iter().copied());
        if !classes.is_empty() {
            let document_level = items.classes.iter().any(|c| *c != "shape data");
            written.notes.push(SaveNote::Carried { classes, document_level, macros: items.macros, objects: items.objects });
        }
        if !items.macros_dropped.is_empty() {
            written.notes.push(SaveNote::MacroProjectLeftOut { parts: items.macros_dropped.len() });
        }
    }
    // The parts a signature covers always differ after a trip: the signature is kept, and no longer matches.
    if signed && !written.notes.contains(&SaveNote::SignatureStale) {
        written.notes.push(SaveNote::SignatureStale);
    }
    // The model writer has no file to compare with: the drawing is written whole, and `edited` says only that the bookkeeping is the edited save's.
    written.edited = !stamped;
    written.work = work.clone();
    Ok(written)
}
