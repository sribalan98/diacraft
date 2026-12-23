//! The document-level phases of a comparison: its indexes, page layers and comments, and the pages.

use std::collections::HashSet;

use diacraft_doc::{Document, Page};

use super::args::ComparePage;
use super::{Diff, Fills, PageDiff, WORDS_FLAT_GROUP_ID, compare_page, page_edit, page_fields_carried, read_layers};
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::write::elements::layers::NewLayer;
use crate::write::splice::shapes::comments::{ByPage, Ties};
use crate::write::{WriteError, WriteWork, elements, splice};

/// What comparing the pages needs of the document-level pass.
pub(super) struct PagePass<'a, 'd> {
    pub(super) doc: &'d Document,
    pub(super) base: &'d Document,
    pub(super) held: &'d ShapeIndex,
    pub(super) fresh: &'d ShapeIndex,
    pub(super) flat: bool,
    pub(super) fills: &'a Fills<'d>,
    pub(super) doc_comments: &'a ByPage,
    pub(super) base_comments: &'a ByPage,
    pub(super) limits: &'a Limits,
}

/// Whether both indexes hold as many pages as the file has.
pub(super) fn check_page_indexes(held: &ShapeIndex, fresh: &ShapeIndex, base: &Document) -> Result<(), WriteError> {
    // The two indexes are of the file: as many entries as the file has pages.
    if held.pages() != base.pages.len() || fresh.pages() != base.pages.len() {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    }
    Ok(())
}

/// The layers the model's pages have that no page of the file reads, and the flags the model changed on the document's layer set.
pub(super) fn declare_layers(
    (doc, base): (&Document, &Document),
    (held, fresh): (&ShapeIndex, &ShapeIndex),
    flat: bool,
    diff: &mut Diff,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // The layers the model's pages have that no page of the file reads (a layer added in DiaCraft): the save declares them in the document's layer set, so that another
    // program sees them. A flat drawing carries no page's layers, and is given none.
    // Only a page whose rows are not the very rows its markup gives it can hold such a layer: a save that changed no page's layers looks at none of
    // them.
    if flat {
        return Ok(());
    }
    let key = diacraft_doc::SectionKey::new("Layer", None);
    let mut changed: Vec<&diacraft_doc::Section> = Vec::new();
    // The sections of the pages that read the document's layer set (a page of the file with no set of its own, and a page the save adds), in the model's order, each with
    // the section the page had when the drawing was read (a row is changed when it is not what the page had).
    let mut reading: Vec<(&diacraft_doc::Section, Option<&diacraft_doc::Section>)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(section) = page.sheet.section(&key) else { continue };
        let matched = diff.structure.matched.get(at).copied().flatten();
        let markup = match matched {
            Some(h) => work.file_layers.get(h).cloned().flatten(),
            None => work.new_page_layers.clone(),
        };
        if matched.is_none_or(|h| !fresh.page(h).is_some_and(|p| p.own_layers())) {
            reading.push((section, matched.and_then(|h| read_layers(base, held, h))));
        }
        // One step for each row compared; no copy is made.
        work.charge_steps(section.rows.len())?;
        if !markup.is_some_and(|m| std::sync::Arc::ptr_eq(&m, section) || *m == **section) {
            changed.push(section);
        }
    }
    if !changed.is_empty() {
        let mut declared: HashSet<String> = HashSet::new();
        elements::layers::names_of(work.new_page_layers.clone().as_deref(), &mut declared, work)?;
        for section in work.file_layers.clone().iter().flatten() {
            elements::layers::names_of(Some(section), &mut declared, work)?;
        }
        diff.new_layers = elements::layers::new_layers(&changed, &declared, work)?;
        // The layers the document's set declares whose flags the model changed: their `draw:display` and `draw:protected` are written, the row that changed
        // deciding. The model writer's package was made with the layer set the model asks for (`model/layer_set.rs` decided it, and no row of a drawing with no
        // file is a changed one): its splice writes none again.
        if !work.model_path {
            diff.layer_flags = elements::layers::reflagged(&reading, work.new_page_layers.clone().as_deref(), work)?;
        }
    }
    Ok(())
}

/// The comments of the model and of the file, by the page each is on, once.
pub(super) fn comments_by_page(doc: &Document, base: &Document, work: &mut WriteWork) -> Result<(ByPage, ByPage), WriteError> {
    Ok((ByPage::of(&doc.comments, work)?, ByPage::of(&base.comments, work)?))
}

/// Compares each page of the model with its page of the baseline, or as a new page.
pub(super) fn compare_pages(
    pass: &PagePass<'_, '_>,
    (matched, elements, new_layers): (&[Option<usize>], usize, &[NewLayer]),
    work: &mut WriteWork,
) -> Result<Vec<PageDiff>, WriteError> {
    let mut pages = Vec::new();
    let mut added = 0usize;
    for (at, d) in pass.doc.pages.iter().enumerate() {
        let Some(h) = matched.get(at).copied().flatten() else {
            let page =
                new_page_diff(pass.fills, at, d, (elements, new_layers), (pass.doc_comments, pass.base_comments), (pass.limits, work), &mut added)?;
            pages.push(page);
            continue;
        };
        let Some(b) = pass.base.pages.get(h) else { return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")) };
        pages.push(matched_page_diff(pass, at, h, (d, b), new_layers, work)?);
    }
    Ok(pages)
}

/// A page the file lacks: compared with a page of its own with no shapes, so that every shape of it is a new shape, written with the page. A background page is a master page,
/// which has no element among the pages.
fn new_page_diff(
    fills: &Fills<'_>,
    at: usize,
    d: &Page,
    (elements, new_layers): (usize, &[NewLayer]),
    (doc_comments, base_comments): (&ByPage, &ByPage),
    (limits, work): (&Limits, &mut WriteWork),
    added: &mut usize,
) -> Result<PageDiff, WriteError> {
    let blank = Page { sheet: std::sync::Arc::clone(&d.sheet), ..Page::new(d.id, &d.name) };
    let source = if d.background {
        PageSource::MasterPage(usize::MAX)
    } else {
        *added += 1;
        PageSource::Page(elements.saturating_add(*added - 1))
    };
    let none = PageShapes::new(source);
    // The layers the reader gives a shape on a page the save adds are the document's, with those the save adds to it.
    let markup = work.new_page_layers.clone();
    let mut page = compare_page(
        ComparePage { fills, at, doc: d, base: &blank, indexes: (&none, &none), tier2_in_file: &none, size: None, markup, added: new_layers, limits },
        work,
    )?;
    page.held_at = None;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let ties = Ties { held: &none, fresh: &none, new: &new_ids, deleted: &[], restructured: true };
    (page.comments, page.tied) = splice::shapes::comments::edit_for(doc_comments, d.id, base_comments, None, &ties, work)?;
    page.tied.extend(work.kept_glue.named(d.id));
    Ok(page)
}

/// A page the file has, compared with the page of the baseline as the index gives it.
fn matched_page_diff(
    pass: &PagePass<'_, '_>,
    at: usize,
    h: usize,
    (d, b): (&Page, &Page),
    new_layers: &[NewLayer],
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    // The page's `ID` in the file as it was read: its comments in the baseline are on it.
    let base_page_id = b.id;
    let (Some(held_page), Some(fresh_page)) = (pass.held.page(h), pass.fresh.page(h)) else {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    };
    // A page a save made or changed is compared with the model as that save had it, not with the file read again, which gives
    // back more than the save wrote of a new shape and the master page a resized page was moved to.
    let saved = held_page.saved();
    let b: &Page = saved.map_or(b, |p| &**p);
    if !page_fields_carried(d, b, pass.flat, &mut work.cells_compared) {
        return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
    }
    let size = page_edit(d, b, &mut work.cells_compared)?;
    if held_page.source != fresh_page.source {
        return Err(WriteError::Mismatch("the index does not say where the pages came from"));
    }
    // The index of a file holds as many shape elements, and kept ones, as reading the file again finds.
    if held_page.elements() != fresh_page.elements()
        || held_page.kept().len() != fresh_page.kept().len()
        || held_page.faces().len() != fresh_page.faces().len()
    {
        return Err(WriteError::Mismatch("the index is not the file's: it holds other shape elements than the file does"));
    }
    // A background page's size is its layout's, which the page that names its master page shares: the plan of the pages refuses an edit of it that
    // the page does not make with it (`pages::plan`).
    // The shapes of the saved page are the model's, by the `ID`s the held index knows; the file's own numbering is the same elements.
    let indexes = if saved.is_some() { (held_page, held_page) } else { (held_page, fresh_page) };
    // The layers the markup of the page gives it (its own layer set, else the document's, with those the save adds to it), which a shape's `draw:layer` is resolved against.
    let markup = work.file_layers.get(h).cloned().flatten();
    let added: &[NewLayer] = if fresh_page.own_layers() { &[] } else { new_layers };
    // A page with a layer set of its own has the flags the model changed written in that set, as the document's set has: its own rows against what it had.
    let own_flags = match (fresh_page.own_layers() && !pass.flat, d.sheet.section(&diacraft_doc::SectionKey::new("Layer", None))) {
        (true, Some(section)) if !markup.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, section) || **m == **section) => {
            elements::layers::reflagged(&[(&**section, read_layers(pass.base, pass.held, h))], markup.as_deref(), work)?
        }
        _ => Vec::new(),
    };
    let mut page = compare_page(
        ComparePage { fills: pass.fills, at, doc: d, base: b, indexes, tier2_in_file: fresh_page, size, markup, added, limits: pass.limits },
        work,
    )?;
    // A flat drawing has no document file to keep a group's `ID` in.
    if pass.flat && !page.stamped_groups.is_empty() {
        return Err(WriteError::Unsupported(WORDS_FLAT_GROUP_ID));
    }
    page.held_at = Some(h);
    page.layer_flags = own_flags;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let restructured = !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || page.regroup.is_some();
    let ties = Ties { held: held_page, fresh: fresh_page, new: &new_ids, deleted: &page.deleted, restructured };
    (page.comments, page.tied) = splice::shapes::comments::edit_for(pass.doc_comments, d.id, pass.base_comments, Some(base_page_id), &ties, work)?;
    page.tied.extend(work.kept_glue.named(d.id));
    Ok(page)
}
