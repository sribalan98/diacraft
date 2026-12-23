//! The phases of matching the model's pages against the file's, and of writing their order.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::super::compare::{PageDiff, same_page_markup};
use crate::PageSource;
use crate::index::ShapeIndex;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::ScanPage;
use crate::write::{PageOutputs, PartCtx, WriteError};

use super::{AFTER_BACKGROUND, FLAT_PAGES, NO_PAGE, Slot, Structure, by_id, check_new, filled, refuse};

type Order<'a> = (Vec<&'a Arc<Page>>, HashSet<usize>, Option<usize>);

/// The pages of the model are the index's, in its order: matched by place.
pub(super) fn of_matched(doc: &Document, held: &ShapeIndex, flat: bool) -> Result<(Vec<Option<usize>>, bool), WriteError> {
    let n = doc.pages.len();
    let by_place = n == held.pages() && doc.pages.iter().enumerate().all(|(at, p)| held.page(at).and_then(|e| e.page_id()) == Some(p.id));
    let matched: Vec<Option<usize>> = if by_place {
        (0..n).map(Some).collect()
    } else {
        if flat {
            // The same pages in another order are a move, and another number of pages an addition or a deletion: a flat drawing has no way to write either. The same number of
            // pages under other `ID`s is a change of the pages' own fields, which it refuses as it refuses the document file's data.
            let moved = n == held.pages() && by_id(doc, held).is_ok_and(|m| m.iter().all(Option::is_some));
            return Err(if n == held.pages() && !moved { refuse("a change of a page's own fields, size or layers") } else { refuse(FLAT_PAGES) });
        }
        by_id(doc, held)?
    };
    Ok((matched, by_place))
}

/// A page of the model that has the `ID` of a page of the file but not its markup is not that page: the engine gives a page added after the last page was taken away the `ID` the
/// last had, and a model of another file has other pages under the same `ID`s. The file's is taken away and the model's is added, which writes the page the model has (and refuses
/// one that holds markup, as every page added is). A flat drawing keeps the pages it has: a change of their own fields is refused as it was.
pub(super) fn of_replaced(doc: &Document, base: &Document, held: &ShapeIndex, matched: &mut [Option<usize>], flat: bool) -> bool {
    let mut replaced = false;
    if !flat {
        for (page, slot) in doc.pages.iter().zip(matched.iter_mut()) {
            let Some(h) = *slot else { continue };
            let saved = held.page(h).and_then(|e| e.saved());
            let Some(was) = saved.map(|p| &**p).or_else(|| base.pages.get(h).map(|p| &**p)) else { continue };
            if !same_page_markup(page, was) {
                *slot = None;
                replaced = true;
            }
        }
    }
    replaced
}

/// What each entry of the file is: its place among the elements, from the sources the two indexes agree on.
pub(super) fn of_elements(doc: &Document, held: &ShapeIndex, fresh: &ShapeIndex, st: &mut Structure, slow: bool) -> Result<Vec<usize>, WriteError> {
    let mut foreground = 0usize;
    // The `ID`s of the pages the file holds as background pages.
    let mut was_background: HashSet<u32> = HashSet::new();
    was_background
        .try_reserve(held.pages())
        .map_err(|_| WriteError::Limit { what: "memory for the pages of the index", max: held.pages() as u64 })?;
    for at in 0..held.pages() {
        let (Some(h), Some(f)) = (held.page(at), fresh.page(at)) else {
            return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
        };
        if h.source != f.source {
            return Err(WriteError::Mismatch("the index does not say where the pages came from"));
        }
        match h.source {
            PageSource::Page(_) => foreground += 1,
            PageSource::MasterPage(_) => was_background.extend(h.page_id()),
        }
    }
    st.elements = foreground;
    st.template = (0..held.pages()).find(|at| matches!(held.page(*at).map(|e| e.source), Some(PageSource::Page(_))));
    let mut seen_background = false;
    let mut last_background: Option<usize> = None;
    let mut kept_places: Vec<usize> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let entry = st.matched.get(at).copied().flatten();
        let source = entry.and_then(|h| held.page(h)).map(|e| e.source);
        match source {
            Some(PageSource::Page(k)) => {
                if seen_background && slow {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                if page.background {
                    return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
                }
                st.order.push(Slot::Old(k));
                kept_places.push(k);
            }
            Some(PageSource::MasterPage(m)) => {
                seen_background = true;
                if !page.background {
                    return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
                }
                if slow && last_background.is_some_and(|l| l >= m) {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                last_background = Some(m);
            }
            None => {
                // A new background page is a new master page (`backgrounds.rs`), not an element among the pages.
                if page.background {
                    seen_background = true;
                    continue;
                }
                if seen_background {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                // A page the file holds as a background page has no `draw:page` element (the save that made it one took that out), so none of the markup the model holds
                // of one is lost by writing a new element.
                if !was_background.contains(&page.id) {
                    check_new(page)?;
                }
                st.order.push(Slot::New(at));
            }
        }
    }
    Ok(kept_places)
}

/// The file's elements the model has no page for: those of the entries nothing matched.
pub(super) fn of_deleted(held: &ShapeIndex, st: &mut Structure) -> Result<(), WriteError> {
    let mut used: HashSet<usize> = HashSet::new();
    for h in st.matched.iter().flatten() {
        used.insert(*h);
    }
    let mut gone: Vec<(usize, usize)> = Vec::new();
    for at in 0..held.pages() {
        if used.contains(&at) {
            continue;
        }
        match held.page(at).map(|e| e.source) {
            Some(PageSource::Page(k)) => {
                gone.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the pages taken away", max: gone.len() as u64 })?;
                gone.push((k, at));
            }
            // A background page taken away takes its master page out (`backgrounds.rs`).
            Some(PageSource::MasterPage(_)) => {}
            None => return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")),
        }
    }
    gone.sort_unstable();
    (st.deleted, st.deleted_held) = gone.into_iter().unzip();
    Ok(())
}

/// The elements the model keeps stand in the order the file has them, or move.
pub(super) fn of_reordered(st: &mut Structure, kept_places: &[usize]) {
    st.reordered = kept_places.windows(2).any(|w| w.first() >= w.get(1));
}

/// A page under another name than the file's: the model's name against the name **the file reads the page under** (`base`, the file read just now), and not against the
/// name of the page as an earlier save had the model (`PageShapes::saved`): a save that only renamed the page leaves that page as it was, with the name it had before, so
/// the rename back to it would be taken for no change, and a page saved again after a rename would be said to be renamed.
pub(super) fn of_renamed(doc: &Document, base: &Document, st: &mut Structure) -> Result<(), WriteError> {
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(h) = st.matched.get(at).copied().flatten() else { continue };
        let was = base.pages.get(h).map(|p| &p.name);
        if was.is_some_and(|w| **w != *page.name) {
            // A background page is a master page, named by its display name: this save does not rename one.
            if page.background {
                return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
            }
            st.renamed.push(at);
        }
    }
    Ok(())
}

/// A drawing keeps a page that is not a background: a file with none has no page for the reader to find, and none to put a page by.
pub(super) fn of_finish(base: &Document, st: &mut Structure) -> Result<(), WriteError> {
    if st.order.is_empty() && st.any() {
        return Err(refuse(NO_PAGE));
    }
    if st.order.iter().any(|s| matches!(s, Slot::New(_))) {
        st.base_sheets = base.pages.iter().map(|p| Arc::clone(&p.sheet)).collect();
    }
    Ok(())
}

/// The pages taken away, with everything inside them: the styles and the files only they named go by the shapes' rules.
pub(super) fn apply_deleted(ed: &mut Editor<'_, '_>, out: &mut PageOutputs, scan_pages: &[ScanPage], st: &Structure) -> Result<(), WriteError> {
    for &k in &st.deleted {
        let page = scan_pages.get(k).ok_or(WriteError::Mismatch("a page taken away is not in the part"))?;
        ed.splicer.remove(page.lead, page.end);
        if let Some(book) = ed.book.as_mut() {
            book.unit_removed(page.lead, page.end, ed.work);
        }
        out.gone.insert(u32::try_from(k).unwrap_or(u32::MAX), filled(page.shapes.len().saturating_add(1), true)?);
    }
    Ok(())
}

/// The pages of the model that are not backgrounds, with the element each is.
pub(super) fn apply_foreground<'a>(ctx: &'a PartCtx<'_>, st: &Structure, scan_pages: &[ScanPage]) -> Result<Order<'a>, WriteError> {
    let foreground: Vec<&Arc<Page>> = ctx.doc.pages.iter().filter(|p| !p.background).collect();
    if foreground.len() != st.order.len() {
        return Err(WriteError::Mismatch("the pages of the drawing are not the pages the save leaves"));
    }
    let old: Vec<usize> = st
        .order
        .iter()
        .filter_map(|s| match s {
            Slot::Old(k) => Some(*k),
            Slot::New(_) => None,
        })
        .collect();
    let stay: HashSet<usize> = super::super::plan::longest_run(&old).into_iter().collect();
    let first_stay = old.iter().find(|k| stay.contains(k)).and_then(|k| scan_pages.get(*k)).map(|p| p.lead);
    let front = first_stay.or_else(|| scan_pages.first().map(|p| p.lead));
    Ok((foreground, stay, front))
}

/// The white space the file puts before a page, which a new page is given too.
pub(super) fn apply_indent(ed: &Editor<'_, '_>, scan_pages: &[ScanPage]) -> String {
    scan_pages
        .first()
        .and_then(|p| ed.bytes.get(p.lead..p.open.0))
        .filter(|b| b.len() <= 64 && b.iter().all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')))
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or_default()
        .to_owned()
}

/// The pages the model added, by their place in the model: found once, and each page one look.
pub(super) fn added_pages<'b>(ctx: &PartCtx<'b>) -> HashMap<usize, &'b PageDiff> {
    ctx.added.iter().map(|d| (d.page_at, *d)).collect()
}
