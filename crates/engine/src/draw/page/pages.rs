//! The list of pages: delete a page and put pages in another order, copy a page, and the background pages ("Pages and page
//! tabs"). Background pages have no order among themselves and come before every foreground page in a file, so
//! the order a person sees and moves is that of the foreground pages, and a move leaves every background page where it is in the list.
//!
//! The rules are in `docs/commands/page.md`, "Adding, deleting, moving and copying pages" and "Background pages": a delete, which keeps one
//! foreground page; a move, whose renumbering leaves `NameU` as `page.rename` does (the inventory's V4); a copy
//! and its name; and the background pages (a page names only a background page,
//! never itself or one that names it back). A change of a page's `Background` or `BackPage` takes the attributes of its row that held them
//! out of `raw`, as a writer lets a kept spelling win.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{DocError, Document, Kept, MAX_PAGES, Page, RawAttrs, check_given_page_name, check_page_name, page_name_key};

use crate::draw::Problem;

/// What a move of a page did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The place the page had among the foreground pages, and the place it has.
    pub from: usize,
    pub to: usize,
    /// How many pages were renamed (`renumber`).
    pub renamed: usize,
}

/// What taking a page out did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deleted {
    /// The name the page had.
    pub name: String,
    /// How many pages named it as their background and name none now.
    pub unassigned: usize,
}

/// What a copy of a page made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicated {
    /// The `ID` and the name of the new page.
    pub id: u32,
    pub name: String,
}

/// What a change of a page's type did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retyped {
    /// Whether the page was not of the type already.
    pub changed: bool,
    /// How many pages named it as their background and name none now.
    pub unassigned: usize,
}

/// The number in a default page name, `Page-` and digits.
fn default_number(name: &str) -> Option<u64> {
    let digits = name.strip_prefix("Page-")?;
    (!digits.is_empty() && digits.len() <= 9 && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok()).flatten()
}

/// `attrs` without the attribute `name`: a field of the model that a change sets must not be masked by a spelling kept in `raw`.
fn without(attrs: &RawAttrs, name: &str) -> RawAttrs {
    RawAttrs::from_pairs(attrs.iter().filter(|(key, _)| *key != name))
}

/// Takes `id` off every page that names it as its background. → how many were let go of.
fn let_go_of(doc: &mut Document, id: u32) -> usize {
    let mut count = 0;
    for slot in 0..doc.pages.len() {
        if doc.pages.get(slot).is_some_and(|p| p.back_page == Some(id))
            && let Some(page) = doc.pages.get_mut(slot)
        {
            let page = Arc::make_mut(page);
            page.back_page = None;
            page.raw = without(&page.raw, "BackPage");
            count += 1;
        }
    }
    count
}

/// Takes page `id` out of the document.
pub(crate) fn delete_page(doc: &mut Document, id: u32) -> Result<Deleted, Problem> {
    let at = doc.pages.iter().position(|p| p.id == id).ok_or_else(|| Problem::bad(format!("there is no page {id}")))?;
    let page = doc.pages.get(at).ok_or_else(|| Problem::failed("the page went away"))?;
    let (name, background) = (page.name.to_string(), page.background);
    let others = doc.pages.iter().enumerate().filter(|(i, p)| *i != at && !p.background).count();
    if !background && others == 0 {
        return Err(Problem::failed("a drawing keeps at least one page that is not a background"));
    }
    doc.pages.remove(at);
    // The first page of an `ID` is the one a name finds, so a second page of the same `ID` that is still there keeps the pages that name it.
    let unassigned = if doc.pages.iter().any(|p| p.id == id) { 0 } else { let_go_of(doc, id) };
    // The comments of a page that is gone go with it, unless a page of the same `ID` is still there, and so do the links of its shapes to data.
    if !doc.pages.iter().any(|p| p.id == id) {
        if !doc.comments.is_empty() {
            doc.comments.remove_page(id);
        }
        if doc.data_sets.names_shapes(id, |_| true) {
            Arc::make_mut(&mut doc.data_sets).forget_page(id);
        }
    }
    Ok(Deleted { name, unassigned })
}

/// The error of a failure of the document model, as a command says it: a name that cannot be is the caller's.
fn from_doc(error: DocError) -> Problem {
    match error {
        DocError::EmptyName
        | DocError::NameTooLong
        | DocError::PageNameTooLong
        | DocError::PageNameReserved
        | DocError::PageNameTaken
        | DocError::ControlCharacter
        | DocError::NoSuchPage(_)
        | DocError::BadName(_) => Problem::bad(error.to_string()),
        other => Problem::failed(other.to_string()),
    }
}

/// The name a copy of `source` is given, the copy having the `ID` `id`. A page that is not a background: **the name a new page would take**, as
/// `page.add` names one, not the source's name and a number: `Page-N` ([`Document::default_page_name`]: `Page-5` when `Page-1` to `Page-4` exist). A background page: the
/// name [`background_copy_name`] gives. A background page copied along with its source is not named here.
fn copy_name(doc: &Document, source: &Page, id: u32) -> Option<String> {
    if source.background { background_copy_name(doc) } else { Some(doc.default_page_name(id)) }
}

/// The name a copy of a background page is given: `Background-N`, N the number of background pages plus one, or the next
/// number no page is called by.
fn background_copy_name(doc: &Document) -> Option<String> {
    let taken = taken_names(doc);
    let first = (doc.pages.iter().filter(|p| p.background).count() as u64).saturating_add(1);
    // There are at most `taken.len()` names to step over, so one of this many numbers is free.
    let last = first.saturating_add(taken.len() as u64);
    (first..=last).map(|n| format!("Background-{n}")).find(|name| !taken.contains(&page_name_key(name)))
}

/// The names the pages have, `Name` and `NameU`, as the keys names are compared by (without regard to case): a name given to a new page is none of these.
fn taken_names(doc: &Document) -> HashSet<String> {
    doc.pages.iter().flat_map(|p| std::iter::once(&p.name).chain(p.name_u.as_ref())).map(|n| page_name_key(n)).collect()
}

/// The next `ID` a page added has: one past the highest.
fn next_id(doc: &Document) -> Result<u32, Problem> {
    if doc.pages.len() >= MAX_PAGES {
        return Err(from_doc(DocError::TooManyPages));
    }
    doc.pages.iter().map(|p| p.id).max().map_or(Some(1), |highest| highest.checked_add(1)).ok_or_else(|| from_doc(DocError::IdsExhausted))
}

/// Puts a copy of page `from` right after it, or, for a background page, after the last background page. → the copy's `ID` and name.
pub fn duplicate_page(doc: &mut Document, from: u32) -> Result<Duplicated, Problem> {
    let at = doc.pages.iter().position(|p| p.id == from).ok_or_else(|| Problem::bad(format!("there is no page {from}")))?;
    let id = next_id(doc)?;
    let source = doc.pages.get(at).ok_or_else(|| Problem::failed("the page went away"))?;
    // A picture or an object of a file is copied with the shapes: a save gives the copy's part the rows its shapes name.
    let name = copy_name(doc, source, id).ok_or_else(|| Problem::failed("no name was left for the copy"))?;
    check_given_page_name(&name).map_err(from_doc)?;
    let mut copy = copied_page(source, id, &name);
    let background = source.back_page.and_then(|back| doc.page(back)).filter(|back| !source.background && size_tracks_page(doc, back, source));
    let background = if let Some(back) = background {
        if doc.pages.len().saturating_add(2) > MAX_PAGES {
            return Err(from_doc(DocError::TooManyPages));
        }
        let back_id = id.checked_add(1).ok_or_else(|| from_doc(DocError::IdsExhausted))?;
        let back_name = background_name(doc).ok_or_else(|| Problem::failed("no name was left for the background copy"))?;
        let mut back = copied_page(back, back_id, &back_name);
        let universal =
            doc.free_page_universal_name(&id.to_string()).ok_or_else(|| Problem::failed("no universal name was left for the page copy"))?;
        copy.name_u = Some(Arc::from(universal.as_str()));
        for key in ["PageWidth", "PageHeight"] {
            let cell = Arc::make_mut(&mut back.sheet).cells.get_mut(key).ok_or_else(|| Problem::failed("the background size cell went away"))?;
            // Numeric indices resolve only universal names, never mutable display aliases.
            let text = format!("Pages[{universal}]!{key}");
            cell.formula = diacraft_doc::Cell::with_formula(&text, None).formula;
        }
        copy.back_page = Some(back_id);
        copy.raw = without(&copy.raw, "BackPage");
        Some(back)
    } else {
        None
    };
    let place = copy_place(doc, at, copy.background);
    doc.pages.insert(place, Arc::new(copy)).map_err(|_| Problem::failed("the list of pages went away"))?;
    let copied_back = background.as_ref().map(|back| back.id);
    if let Some(back) = background {
        doc.pages.insert(background_place(doc), Arc::new(back)).map_err(|_| Problem::failed("the list of pages went away"))?;
    }
    // The copies of linked shapes are linked to the same rows, as the copies a paste makes are.
    if !doc.data_sets.is_empty() {
        let source_back = doc.page(from).and_then(|p| p.back_page);
        let sets = Arc::make_mut(&mut doc.data_sets);
        sets.copy_page_links(from, id);
        if let (Some(source_back), Some(copied_back)) = (source_back, copied_back) {
            sets.copy_page_links(source_back, copied_back);
        }
    }
    Ok(Duplicated { id, name })
}

/// The place the copy of the page at `at` is put: after the last background page when the copy is one, and right after its source otherwise.
fn copy_place(doc: &Document, at: usize, background: bool) -> usize {
    let after = if background { doc.pages.iter().rposition(|p| p.background).unwrap_or(at) } else { at };
    after.saturating_add(1)
}

/// Copy package-independent content without changing the source or its shared cells.
fn copied_page(source: &Page, id: u32, name: &str) -> Page {
    let mut copy = Page::clone(source);
    copy.id = id;
    copy.name = Arc::from(name);
    copy.name_u = Some(Arc::from(name));
    // What the page's part in its package held is not the copy's, and the unknown markup of an ODF page element names that element.
    crate::stencil::refs::leave_package_for_copy(&mut copy);
    if copy.ext.get().is_some_and(|data| !data.odf.kept.raw.is_empty() || !data.odf.kept.kept.is_empty()) {
        copy.ext.make_mut().odf.kept = Kept::default();
        copy.ext.tidy();
    }
    copy
}

/// A background explicitly sized by its foreground belongs to that page instance.
/// Ordinary shared backgrounds retain their existing duplication behavior.
fn size_tracks_page(doc: &Document, back: &Page, source: &Page) -> bool {
    use diacraft_doc::FormulaSlot;
    use diacraft_formula::{Expr, Index, Qualifier};
    ["PageWidth", "PageHeight"].iter().all(|key| {
        let Some(cell) = back.sheet.cells.get(*key) else {
            return false;
        };
        let FormulaSlot::Local(formula) = &cell.formula else {
            return false;
        };
        let Ok(Expr::Ref(reference)) = &formula.ast else {
            return false;
        };
        let [field] = reference.path.as_slice() else {
            return false;
        };
        let [Qualifier::Path(qualifier)] = reference.qualifiers.as_slice() else {
            return false;
        };
        let [page] = qualifier.as_slice() else {
            return false;
        };
        let tracks = match &page.index {
            Some(Index::Name(name)) => doc.page_a_formula_names(name).is_some_and(|p| p.id == source.id),
            Some(Index::Number(n)) => source.name_u.as_deref() == Some(n.to_string().as_str()),
            None => false,
        };
        field.name.eq_ignore_ascii_case(key) && field.index.is_none() && page.name.eq_ignore_ascii_case("Pages") && tracks
    })
}

/// The name a background page added without one is given: `VBackground-N` for the first number from 1 that no page has taken.
pub(in crate::draw) fn background_name(doc: &Document) -> Option<String> {
    let taken = taken_names(doc);
    (1..=MAX_PAGES as u64 + 1).map(|n| format!("VBackground-{n}")).find(|name| !taken.contains(&page_name_key(name)))
}

/// The place a background page is put at: before the first page that is not a background, or at the end.
fn background_place(doc: &Document) -> usize {
    doc.pages.iter().position(|p| !p.background).unwrap_or(doc.pages.len())
}

/// Puts page `id`, the last of the list, right after page `after`, a page that is not a background, and the foreground pages are numbered in the order of the list
/// (`Document::numbered_pages`), so the page takes the place after it in the tabs too. A page already there stays.
pub(crate) fn put_page_after(doc: &mut Document, id: u32, after: u32) -> Result<(), Problem> {
    let target = doc.pages.iter().position(|p| p.id == after).ok_or_else(|| Problem::bad(format!("there is no page {after}")))?;
    if doc.pages.get(target).is_some_and(|p| p.background) {
        return Err(Problem::bad(format!("page {after} is a background page, and a new page is put after a page that is not one")));
    }
    let last = doc.pages.len().saturating_sub(1);
    if doc.pages.get(last).map(|p| p.id) != Some(id) {
        return Err(Problem::failed("the page just added is not the last"));
    }
    let at = target.saturating_add(1);
    if at >= last {
        return Ok(());
    }
    let page = doc.pages.remove(last).ok_or_else(|| Problem::failed("the page just added is missing"))?;
    doc.pages.insert(at, page).map_err(|_| Problem::failed("the list of pages went away"))?;
    Ok(())
}

/// Adds a background page, named `name` or as [`background_name`] has it, before the first page that is not a background. → its `ID`.
pub(crate) fn add_background_page(doc: &mut Document, name: Option<&str>) -> Result<u32, Problem> {
    let name = match name {
        Some(name) => name.to_owned(),
        None => background_name(doc).ok_or_else(|| Problem::failed("no name was left for the page"))?,
    };
    // The document checks the name and the number of pages, and makes the page with the sheet a new page has; it is put in its place then.
    let id = doc.add_page(Some(&name)).map_err(from_doc)?;
    let last = doc.pages.len().saturating_sub(1);
    let mut page = doc.pages.remove(last).ok_or_else(|| Problem::failed("the page just added is missing"))?;
    Arc::make_mut(&mut page).background = true;
    let at = background_place(doc);
    doc.pages.insert(at, page).map_err(|_| Problem::failed("the list of pages went away"))?;
    Ok(id)
}

/// Makes page `id` a background page or a page that is not.
pub fn set_page_type(doc: &mut Document, id: u32, background: bool) -> Result<Retyped, Problem> {
    let at = doc.pages.iter().position(|p| p.id == id).ok_or_else(|| Problem::bad(format!("there is no page {id}")))?;
    let page = doc.pages.get(at).ok_or_else(|| Problem::failed("the page went away"))?;
    if page.background == background {
        return Ok(Retyped { changed: false, unassigned: 0 });
    }
    if background && doc.pages.iter().enumerate().all(|(i, p)| i == at || p.background) {
        return Err(Problem::failed("a drawing keeps at least one page that is not a background"));
    }
    let mut taken = doc.pages.remove(at).ok_or_else(|| Problem::failed("the page went away"))?;
    {
        let page = Arc::make_mut(&mut taken);
        page.background = background;
        page.raw = without(&page.raw, "Background");
    }
    let place = if background { background_place(doc) } else { doc.pages.len() };
    doc.pages.insert(place, taken).map_err(|_| Problem::failed("the list of pages went away"))?;
    // A page that is not a background is no one's background.
    let unassigned = if background { 0 } else { let_go_of(doc, id) };
    Ok(Retyped { changed: true, unassigned })
}

/// Gives page `id` the background page `back` (`None`: no background). → whether the page's background changed.
pub(crate) fn set_background(doc: &mut Document, id: u32, back: Option<u32>) -> Result<bool, Problem> {
    let at = doc.pages.iter().position(|p| p.id == id).ok_or_else(|| Problem::bad(format!("there is no page {id}")))?;
    if let Some(back) = back {
        let named = doc.page(back).ok_or_else(|| Problem::bad(format!("there is no page {back}")))?;
        if !named.background {
            return Err(Problem::bad(format!("page {back} is not a background page: only a page of Type Background may be a page's background")));
        }
        if back == id {
            return Err(Problem::bad("a page cannot be its own background"));
        }
        // A loop: the background's own backgrounds, nearest first, would reach the page.
        if doc.background_chain(back).iter().any(|p| p.id == id) {
            return Err(Problem::bad(format!(
                "page {back} has page {id} for its background, so page {id} cannot have it for its own: that would be a loop"
            )));
        }
    }
    let page = doc.pages.get(at).ok_or_else(|| Problem::failed("the page went away"))?;
    if page.back_page == back {
        return Ok(false);
    }
    let page = doc.pages.get_mut(at).ok_or_else(|| Problem::failed("the page went away"))?;
    let page = Arc::make_mut(page);
    page.back_page = back;
    page.raw = without(&page.raw, "BackPage");
    Ok(true)
}

/// Moves page `id` to the place `to` among the foreground pages. → what changed; a move to the place it has, with nothing to
/// rename, changes nothing.
pub(crate) fn move_page(doc: &mut Document, id: u32, to: usize, renumber: bool) -> Result<Moved, Problem> {
    let slots: Vec<usize> = doc.pages.iter().enumerate().filter(|(_, p)| !p.background).map(|(i, _)| i).collect();
    let Some(from) = slots.iter().position(|slot| doc.pages.get(*slot).is_some_and(|p| p.id == id)) else {
        return if doc.pages.iter().any(|p| p.id == id) {
            Err(Problem::failed("a background page has no place in the order of the pages"))
        } else {
            Err(Problem::bad(format!("there is no page {id}")))
        };
    };
    if to >= slots.len() {
        return Err(Problem::bad(format!("`to` must be a place from 0 to {} among the {} pages", slots.len() - 1, slots.len())));
    }
    let mut order: Vec<Arc<Page>> = slots.iter().filter_map(|slot| doc.pages.get(*slot).cloned()).collect();
    if order.len() != slots.len() {
        return Err(Problem::failed("the list of pages went away"));
    }
    let page = order.remove(from);
    order.insert(to, page);
    let mut renamed = 0;
    if renumber {
        // A renumbering gives no page the name of another: the pages it does not name keep theirs, and a name it would give that one of them has is refused.
        let kept: HashSet<String> =
            doc.pages.iter().filter(|p| p.background || default_number(&p.name).is_none()).map(|p| page_name_key(&p.name)).collect();
        for (place, page) in order.iter_mut().enumerate() {
            if default_number(&page.name).is_none() {
                continue;
            }
            let name = format!("Page-{}", place + 1);
            if *page.name != *name {
                check_page_name(&name)?;
                if kept.contains(&page_name_key(&name)) {
                    return Err(Problem::bad(format!(
                        "renumbering would give a page the name \"{name}\", which another page has: rename that page first"
                    )));
                }
                Arc::make_mut(page).name = Arc::from(name);
                renamed += 1;
            }
        }
    }
    if from != to || renamed > 0 {
        for (slot, page) in slots.iter().zip(order) {
            doc.pages.set(*slot, page).map_err(|_| Problem::failed("the list of pages went away"))?;
        }
    }
    Ok(Moved { from, to, renamed })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/pages/tests.rs"]
mod tests;
