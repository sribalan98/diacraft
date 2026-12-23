//! **A command writes no shape it finds on a locked layer** (`docs/commands/page.md`): the one reading of which of a command's shapes are on a locked layer, and
//! the refusals in words that name the shape and its layer. A command asks before its first write, so that a refusal changes nothing.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, SheetRef};

use super::{Layer, MemberBudget, first_locked, has_locked_layer, locked_member, locked_words, read_layers, shape_layers_worked};
use crate::draw::Problem;
use crate::draw::worked::Worked;

/// At most `most` of the shapes `ids` of page `page` that are on a locked layer, each with the first locked layer it names, in the order named. What it asks and what it costs are
/// [`first_locked`]'s: a command that must know every such shape asks them all at once, and not one at a time.
pub(crate) fn locked_of(doc: &Document, page: u32, ids: &[u32], most: usize) -> Result<Vec<(u32, Layer)>, Problem> {
    locked_besides(doc, page, ids, most, None)
}

/// [`locked_of`] with the layer of number `besides` not counted: a shape on that layer and on another locked one is given, with the other.
pub(crate) fn locked_besides(doc: &Document, page: u32, ids: &[u32], most: usize, besides: Option<u32>) -> Result<Vec<(u32, Layer)>, Problem> {
    let mut out = Vec::new();
    if doc.page(page).is_none() || ids.is_empty() || most == 0 {
        return Ok(out);
    }
    let Ok(table) = read_layers(doc, page) else { return Ok(out) };
    let locked: HashMap<u32, &Layer> = table.iter().filter(|l| l.lock && Some(l.ix) != besides).map(|l| (l.ix, l)).collect();
    if locked.is_empty() {
        return Ok(out);
    }
    let ids = crate::draw::scan::distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = crate::draw::scan::scan(doc, page, &wanted)?.found;
    let mut budget = MemberBudget::default();
    let worked = Worked::new(doc);
    for id in ids {
        let Some(at) = found.get(&id) else { continue };
        let Some(shape) = doc.shape(at) else { continue };
        if let Some(layer) = shape_layers_worked(&worked, || SheetRef::Shape(at.clone()), shape, &mut budget)?.iter().find_map(|ix| locked.get(ix)) {
            out.push((id, (*layer).clone()));
            if out.len() >= most {
                break;
            }
        }
    }
    Ok(out)
}

/// Refuses, in [`locked_words`], the first of the shapes `ids` of page `page` that is on a locked layer ([`first_locked`]).
pub(crate) fn refuse_locked(doc: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    match first_locked(doc, page, ids)? {
        Some((id, layer)) => Err(Problem::bad(locked_words(id, &layer))),
        None => Ok(()),
    }
}

/// Refuses, in words that name the group and its layer, the first of the groups `ids` of page `page` that is on a locked layer ([`first_locked`]): for an edit that takes the last member
/// out of them, so that they would go, and a shape on a locked layer is not deleted.
pub(crate) fn refuse_locked_emptying(doc: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    match first_locked(doc, page, ids)? {
        Some((id, layer)) => Err(Problem::bad(format!(
            "group {id} is on layer {} (\"{}\"), which is locked: taking out its last member would delete the group, and a shape on a locked layer is not deleted; unlock the layer first",
            layer.ix,
            crate::text::shown(&layer.name, 64)
        ))),
        None => Ok(()),
    }
}

/// `ids`, when none of them is on a locked layer of page `page` ([`refuse_locked`]): for a command that hands its list of shapes on to what writes them.
pub(crate) fn unlocked<I: AsRef<[u32]>>(doc: &Document, page: u32, ids: I) -> Result<I, Problem> {
    refuse_locked(doc, page, ids.as_ref())?;
    Ok(ids)
}

/// [`refuse_locked`] for the members, at any depth, of the shapes `ids`: for a command that writes the inside of a group it names, or makes parts of it again.
pub(crate) fn refuse_locked_inside(doc: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    match locked_member(doc, page, ids)? {
        Some((_, member, layer)) => Err(Problem::bad(locked_words(member, &layer))),
        None => Ok(()),
    }
}

/// [`refuse_locked`] for shapes of several pages, each given as its page and its `ID`: the pages are asked in the order of their numbers.
pub(crate) fn refuse_locked_on_pages(doc: &Document, shapes: impl IntoIterator<Item = (u32, u32)>) -> Result<(), Problem> {
    let mut pages: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (page, id) in shapes {
        pages.entry(page).or_default().push(id);
    }
    pages.into_iter().try_for_each(|(page, ids)| refuse_locked(doc, page, &ids))
}

/// [`refuse_locked`] for those of `ids` that `now` holds otherwise than `was` does: for a rule that follows an edit and so says what it writes only by writing it, on the copy
/// of the drawing that a refusal drops. The layers are those of `now`, as the edit left them.
pub(crate) fn refuse_locked_changes(was: &Document, now: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    if ids.is_empty() || !has_locked_layer(now, page) {
        return Ok(());
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let (old, new) = (crate::draw::scan::scan(was, page, &wanted)?.found, crate::draw::scan::scan(now, page, &wanted)?.found);
    let written: Vec<u32> =
        ids.iter().copied().filter(|id| old.get(id).and_then(|at| was.shape(at)) != new.get(id).and_then(|at| now.shape(at))).collect();
    refuse_locked(now, page, &written)
}
