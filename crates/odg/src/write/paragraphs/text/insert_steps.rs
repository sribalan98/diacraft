//! The phases of putting a model paragraph into the text beside the file's paragraphs.
//!
//! An inserted paragraph is a `text:p` put after the paragraph of the file before it (before the one after it when none is), and **a list item when
//! it follows or precedes one whose row is its own**: `text:list-item` holds it, and the style is the neighbour's. Where no neighbour has its row it
//! is put outside any list (after the list the paragraph before it is in, or before the one after it is in: the reader skips a `text:p` that is a
//! child of a `text:list`); between two items of one list it is refused in words. One with a list's row there is the item of a `text:list` this
//! makes, with an automatic list style, the paragraphs of a row at one place being the items of one list. **The paragraphs put in at one place are
//! written in the model's order**: one that would fall before a paragraph already written outside a list is written after it, outside the list too,
//! and one that would fall between two items of one list is refused. A paragraph taken out takes its list item with it when it is the item's only
//! child.

use std::collections::HashMap;
use std::rc::Rc;

use super::super::runs::View;
use super::super::zero::{self, Zero};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::{WriteError, splice};

use super::{NearCache, ParaAt, PendingList, TextEdit, WORDS_BETWEEN, WORDS_ITEM};

/// Where the new paragraph goes, what it is written with, and whether it is an item of a new list.
pub(super) struct Placed {
    pub(super) style: Option<String>,
    pub(super) wrapped: bool,
    pub(super) near: (ParaAt, usize),
    pub(super) as_list: bool,
}

/// The paragraph being written and the state it writes with.
pub(super) struct Inserted<'a> {
    pub(super) new: &'a View,
    pub(super) zeros: &'a mut Vec<Zero>,
    pub(super) cache: &'a mut NearCache,
    pub(super) pending: &'a mut Option<PendingList>,
    pub(super) new_ix: usize,
    pub(super) pfx: &'a Pfx,
    pub(super) refs: &'a [&'a HashMap<String, String>],
    pub(super) style: &'a Option<String>,
    pub(super) wrapped: bool,
    pub(super) as_list: bool,
    pub(super) place: usize,
    pub(super) at: &'a ParaAt,
}

/// The neighbour with the paragraph's row that the new paragraph goes beside, unless that would put it before a paragraph already put in there.
pub(super) fn neighbour_for(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    edit: &TextEdit,
    new: &View,
    (prev, next): (Option<usize>, Option<usize>),
    last: Option<(usize, bool)>,
) -> Result<Option<(usize, bool)>, WriteError> {
    let mut neighbour = [(prev, true), (next, false)]
        .into_iter()
        .filter_map(|(k, after)| k.map(|k| (k, after)))
        .find(|(k, _)| edit.old.get(*k).is_some_and(|o| o.pp_same(new)));
    if let (Some((k, after)), Some((last, outside))) = (neighbour, last) {
        let at = ed.para_at(paras, k)?;
        let (lead, end) = at.unit().unwrap_or((at.lead, at.end));
        if (if after {
            end
        } else if at.item.is_none() {
            at.before(lead)
        } else {
            lead
        }) < last
        {
            if !outside {
                return Err(WriteError::Unsupported(WORDS_BETWEEN));
            }
            neighbour = None;
        }
    }
    Ok(neighbour)
}

/// The style, wrapping, place and list nature the new paragraph has beside its neighbour.
pub(super) fn placed_paragraph(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    new: &View,
    neighbour: Option<(usize, bool)>,
    (prev, next): (Option<usize>, Option<usize>),
    cache: &mut NearCache,
) -> Result<Placed, WriteError> {
    let anchor = prev
        .map(|k| (k, true))
        .or(next.map(|k| (k, false)))
        .ok_or(WriteError::Mismatch("a paragraph is inserted where no paragraph of the file is"))?;
    let bullet = new.pp.as_deref().is_some_and(|p| p.bullet);
    let (style, wrapped, near, as_list) = match neighbour {
        Some((k, after)) => {
            let at = ed.para_at(paras, k)?;
            // The neighbour's own style and its own place in a list, whatever its row is: they are what its row says.
            let name = match cache.names.get(&k) {
                Some(found) => found.clone(),
                None => {
                    let found = ed.style_name_of(&at)?;
                    cache.names.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: k as u64 })?;
                    cache.names.insert(k, found.clone());
                    found
                }
            };
            // The neighbour's style is named once more, by the paragraph put beside it.
            if let (Some(n), Some(book)) = (&name, ed.book.as_mut())
                && let Some(i) = book.find_def(n, Fam::Paragraph)
            {
                book.add_reference(i);
            }
            let wrapped = match at.item {
                None => false,
                Some(item) if item.alone && !item.header => true,
                Some(_) => return Err(WriteError::Unsupported(WORDS_ITEM)),
            };
            let (lead, end) = at.unit().unwrap_or((at.lead, at.end));
            (
                name,
                wrapped,
                (
                    at,
                    if after {
                        end
                    } else if at.item.is_none() {
                        at.before(lead)
                    } else {
                        lead
                    },
                ),
                false,
            )
        }
        None => {
            // Between two items of one list: no place outside it.
            if let (Some(p), Some(n)) = (prev, next) {
                let (before, after) = (ed.para_at(paras, p)?.list, ed.para_at(paras, n)?.list);
                if before.is_some() && before == after {
                    return Err(WriteError::Unsupported(WORDS_BETWEEN));
                }
            }
            let at = ed.para_at(paras, anchor.0)?;
            let (lead, end) = at.top();
            (ed.paragraph_style(&new.pp)?, false, (at, if anchor.1 { end } else { at.before(lead) }), bullet)
        }
    };
    Ok(Placed { style, wrapped, near, as_list })
}

/// Where the paragraph goes, and whether that is outside any list: the next one put in at this place goes no earlier than here.
pub(super) fn place_inserted(cache: &mut NearCache, new_ix: usize, style: &Option<String>, place: usize, outside: bool) -> Result<(), WriteError> {
    // Where the paragraph goes, and whether that is outside any list: the next one put in at this place goes no earlier than here.
    if cache.last.is_some_and(|(last, _)| place < last) {
        return Err(WriteError::Unsupported(WORDS_BETWEEN));
    }
    cache.last = Some((place, outside));
    cache
        .inserted
        .try_reserve(1)
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: cache.inserted.len() as u64 })?;
    cache.inserted.push((new_ix, style.clone()));
    Ok(())
}

/// The neighbours' spans name the styles of the runs they hold: a run of the same row in the new paragraph is given the same.
pub(super) fn neighbour_styles(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    edit: &TextEdit,
    (prev, next): (Option<usize>, Option<usize>),
    cache: &mut NearCache,
) -> Result<Vec<Rc<HashMap<String, String>>>, WriteError> {
    // The neighbours' spans name the styles of the runs they hold: a run of the same row in the new paragraph is given the same.
    let mut maps: Vec<Rc<HashMap<String, String>>> = Vec::new();
    for k in [prev, next].into_iter().flatten() {
        if let (Ok(near), Some(old)) = (ed.para_at(paras, k), edit.old.get(k)) {
            maps.push(ed.reuse_of(k, &near, old, cache)?);
        }
    }
    Ok(maps)
}

/// The breaks that stood between paragraphs and land on this paragraph's start are written before it, or at the start of its list item (R10 item 5), and the paragraph is put where it goes.
pub(super) fn write_inserted(ed: &mut Editor<'_, '_>, p: Inserted<'_>) -> Result<(), WriteError> {
    let Inserted { new, zeros, cache, pending, new_ix, pfx, refs, style, wrapped, as_list, place, at } = p;
    // The breaks that stood between paragraphs and land on this paragraph's start are written before it, or at the start of its list item (R10 item 5).
    let lead = ed.take_between(zeros, at.scope)?;
    let body = if zeros.is_empty() {
        if cache.checking {
            cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
            cache.expect.push(zero::Expect::Exact { index: new_ix, items: Vec::new() });
        }
        ed.content_of(new, &pfx.text, "", refs, (&HashMap::new(), None))?
    } else {
        let (body, items) = ed.content_with_zeros(new, zeros, (&pfx.text, ""), (refs, None), at.scope)?;
        cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
        cache.expect.push(zero::Expect::Exact { index: new_ix, items });
        body
    };
    ed.work.charge_copy(new.chars.len(), ed.limits)?;
    ed.work.charge_attribute(ed.limits)?;
    let t = &pfx.text;
    let attr = style.as_deref().map(|n| format!(" {t}:style-name=\"{}\"", splice::escape_value(n, b'"'))).unwrap_or_default();
    if as_list {
        // An item of a list this save makes: the start tag of the list carries the declarations, and the item and its paragraph none.
        let paragraph = if body.is_empty() { format!("<{t}:p{attr}/>") } else { format!("<{t}:p{attr}>{body}</{t}:p>") };
        let item = format!("<{t}:list-item>{lead}{paragraph}</{t}:list-item>");
        let props = new.pp.clone().ok_or(WriteError::Mismatch("a list item with no row"))?;
        match pending {
            Some(list) if list.place == place && list.props.key == props.key => {
                list.items
                    .try_reserve(1)
                    .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: list.items.len() as u64 })?;
                list.items.push(item);
            }
            _ => {
                ed.flush_list(pending)?;
                *pending = Some(PendingList { place, props, text: pfx.text.clone(), declare: pfx.declare.clone(), items: vec![item] });
            }
        }
        return Ok(());
    }
    let (declare_on_p, declare_on_item) = if wrapped { (String::new(), pfx.declare.clone()) } else { (pfx.declare.clone(), String::new()) };
    let paragraph = if body.is_empty() { format!("<{t}:p{declare_on_p}{attr}/>") } else { format!("<{t}:p{declare_on_p}{attr}>{body}</{t}:p>") };
    let element = if wrapped { format!("<{t}:list-item{declare_on_item}>{lead}{paragraph}</{t}:list-item>") } else { format!("{lead}{paragraph}") };
    ed.flush_list(pending)?;
    ed.splicer.insert(place, element);
    Ok(())
}
