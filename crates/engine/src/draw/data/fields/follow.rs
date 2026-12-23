//! A field shows what the cell it reads is now, also where an edit changed that cell through the recalculation and not by writing it.
//!
//! The refresh of an edit's own shapes ([`super::refresh_changed`]) looks at the cells the edit **wrote**. A line glued to a shape that moves is written by no one: its ends read
//! the shape (`PAR(PNT(Sheet.2!Connections.X1, ...))`), the recalculation works them out, and its length, and the `Value` of the `Field` row that shows the length, from them. The row was right
//! and the text kept the number it had. So at the end of an edit, when every recalculation and every route of it is made, the shapes **whose `Field` rows the edit left with other cells, and
//! whose text does not show what those rows hold**, have their texts worked out again, in the edit's own undo step. A row the edit did not change shows what it showed, and its shape is not
//! looked at.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, saved_field_text_within};
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Resolver, SectionKey, Shape, ShapeList, ShapeRef, TextPart};

use super::refresh_phases::text_room::TextRoom;
use super::{Env, MAX_FIELDS, MAX_FIELDS_PER_CALL, Scope, fld_count, refresh_within};
use crate::draw::Problem;
use crate::draw::settle::{CallScope, route_recalculated_on_within};
use crate::draw::sheet::changed_pages;

/// The most shapes whose fields one edit works out again when it ends, on all its pages. The fields of the others keep the text they had, for `text.update_fields`.
const MAX_FOLLOWED: usize = 10_000;

/// Works out again the texts of the fields whose rows `doc` holds with other cells than `before` did, the document as the edit found it, and routes again the connectors glued
/// to a shape that its new text resized.
///
/// **What it costs.** The rows are found by comparing what the edit copied ([`left_behind`]), and only their fields are worked out: an edit that changed the value of no field works none out and
/// makes no commit, however many shapes it moved. The fields, the commits of their texts and the routes share one budget of the evaluator's steps, at most [`MAX_FOLLOWED`] shapes are refreshed
/// and at most [`super::MAX_AUTO_FIELDS`] fields of a page are counted. A refresh that cannot be made within that budget leaves every text as it was, for `text.update_fields`, and is no refusal
/// of the edit.
pub(crate) fn follow_edit(before: &Document, doc: &mut Document) {
    let found = left_behind(before, doc);
    if found.is_empty() {
        return;
    }
    let was = doc.clone();
    if let Err(problem) = refresh_found(doc, &was, &found) {
        log::warn!("the fields an edit changed keep the text they had: {}", problem.message);
        *doc = was;
    }
}

/// The refresh of the shapes `found` and the routes it moves. `was` is `doc` as it is handed in.
fn refresh_found(doc: &mut Document, was: &Document, found: &[(u32, Vec<ShapeRef>)]) -> Result<(), Problem> {
    let _call = CallScope::enter();
    let mut steps = Budget::DEFAULT_STEPS;
    let mut updated = 0_usize;
    for (page, refs) in found {
        let done = refresh_within(doc, Scope::Refs(*page, refs), &Env::none(), false, Some(&mut steps))?;
        updated = updated.saturating_add(done.updated);
    }
    if updated == 0 {
        return Ok(());
    }
    let pages = changed_pages(was, doc);
    route_recalculated_on_within(doc, was, &pages, &mut steps)
}

/// The shapes of each page whose `Field` section holds other cells in `doc` than in `before` and whose own text does not show them ([`is_behind`]). **What is the same allocation in both is passed
/// over** (a page, a chunk of a list, a shape), so this reads what the edit copied and nothing else. A shape the edit made, and one it gave another master, is left out: its text is the command's
/// that made it.
fn left_behind(before: &Document, doc: &Document) -> Vec<(u32, Vec<ShapeRef>)> {
    let fields = SectionKey::new("Field", None);
    let mut out = Vec::new();
    let (mut left, mut fields_left) = (MAX_FOLLOWED, MAX_FIELDS_PER_CALL);
    let language = doc.props.language.as_deref();
    let mut resolver: Option<Resolver<'_>> = None;
    for id in changed_pages(before, doc) {
        let (Some(old), Some(new)) = (before.page(id), doc.page(id)) else { continue };
        let mut refs = Vec::new();
        compare(&old.shapes, &new.shapes, Owner::Page(id), &fields, &mut Vec::new(), &mut refs);
        if refs.is_empty() {
            continue;
        }
        let res = resolver.get_or_insert_with(|| Resolver::new(doc));
        refs.retain(|at| {
            let Some(shape) = doc.shape(at) else { return false };
            // A shape of more than [`MAX_FIELDS`] fields is skipped by every refresh.
            let count = fld_count(shape);
            if count > MAX_FIELDS.min(fields_left) {
                return false;
            }
            fields_left = fields_left.saturating_sub(count);
            is_behind(res, at, shape, language)
        });
        refs.truncate(left);
        left = left.saturating_sub(refs.len());
        if !refs.is_empty() {
            out.push((id, refs));
        }
    }
    out
}

/// Whether a field of the shape's own text shows other characters than its row holds: the row's `Value` as the edit left it, through the row's `Format`. A text the shape has from its master is
/// read from the rows and is never behind them, and a field whose value has no text keeps the one it has. Each row is read once, in the room a refresh gives it ([`TextRoom`]), so
/// that a field a refresh leaves as it is for its length is not behind.
fn is_behind(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape, language: Option<&str>) -> bool {
    let parts = shape.text.as_ref().map_or(&[][..], |text| text.parts.as_slice());
    let mut room = TextRoom::of(parts);
    let mut read = HashSet::new();
    parts.iter().any(|part| match part {
        TextPart::Fld { ix, .. } if read.insert(*ix) => {
            let Some(now) = saved_field_text_within(res, at, *ix, language, room.most(*ix)) else { return false };
            room.take(*ix, now.len());
            room.shown(*ix) != Some(now.as_str())
        }
        _ => false,
    })
}

/// [`left_behind`] for one list of shapes and their members, at most [`MAX_SHAPE_DEPTH`] deep. A shape is compared with the one in its place before when that has its `ID`, and else with the one
/// of its `ID` among the chunks the edit did not share (a shape taken out of a list, or put in another order, moves those after it).
fn compare(old: &ShapeList, new: &ShapeList, owner: Owner, fields: &SectionKey, path: &mut Vec<u32>, out: &mut Vec<ShapeRef>) {
    if old.is_same_list_as(new) || path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    let (was, now) = (old.chunk_arcs(), new.chunk_arcs());
    let mut elsewhere: Option<HashMap<u32, &Arc<Shape>>> = None;
    let mut place = 0_usize;
    for (k, chunk) in now.iter().enumerate() {
        let earlier = was.get(k);
        if !earlier.is_some_and(|e| Arc::ptr_eq(e, chunk)) {
            for (offset, shape) in chunk.iter().enumerate() {
                let found = match earlier.and_then(|e| e.get(offset)).filter(|e| e.id == shape.id) {
                    Some(here) => Some(here),
                    None => elsewhere.get_or_insert_with(|| by_id(was, now)).get(&shape.id).copied(),
                };
                let Some(earlier_shape) = found.filter(|e| !Arc::ptr_eq(e, shape)) else { continue };
                let Ok(step) = u32::try_from(place.saturating_add(offset)) else { return };
                path.push(step);
                if rows_differ(earlier_shape, shape, fields) {
                    out.push(ShapeRef { owner, path: path.clone() });
                }
                compare(&earlier_shape.children, &shape.children, owner, fields, path, out);
                path.pop();
            }
        }
        place = place.saturating_add(chunk.len());
    }
}

/// The shapes of the chunks of `was` that `now` does not hold in the same place, by `ID`: the first of two that have one `ID`.
fn by_id<'a>(was: &'a [Arc<Vec<Arc<Shape>>>], now: &[Arc<Vec<Arc<Shape>>>]) -> HashMap<u32, &'a Arc<Shape>> {
    let mut out = HashMap::new();
    for (k, chunk) in was.iter().enumerate() {
        if now.get(k).is_some_and(|n| Arc::ptr_eq(n, chunk)) {
            continue;
        }
        for shape in chunk.iter() {
            out.entry(shape.id).or_insert(shape);
        }
    }
    out
}

/// Whether the two copies of a shape, of one master, hold other `Field` rows.
fn rows_differ(was: &Shape, now: &Shape, fields: &SectionKey) -> bool {
    if was.master != now.master || was.master_shape != now.master_shape || was.del != now.del || Arc::ptr_eq(&was.sheet, &now.sheet) {
        return false;
    }
    match (was.sheet.section(fields), now.sheet.section(fields)) {
        (Some(a), Some(b)) => !Arc::ptr_eq(a, b) && a.rows != b.rows,
        (None, Some(_)) => true,
        // No row of its own: nothing the edit worked out for the shape is left to show.
        (_, None) => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/fields/follow/tests.rs"]
mod tests;
