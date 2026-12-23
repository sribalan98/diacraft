//! The members of a page's shapes that draw nothing, kept off the page while its connectors are laid out and routed.
//!
//! A figure of a BPMN model has the paths of all its marks and shows two or three of them: nine of the twelve shapes of a task draw nothing. An edit lists what reads what for every formula of the
//! page, which is 145 KB for a task, and the lists of the largest models would not fit in the memory of an open. A layout and a route read where a shape stands, the paths it draws and its widest
//! line, and nothing else of its members, so that these are off the page meanwhile and the outcome is the same.

use std::ops::Range;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};

use crate::draw::{Reader, page_mut};
use crate::drawiofile::room::snapshot;

/// The most `Geometry` sections of a member that are looked at. A member with more stays on the page.
const MAX_SECTIONS: usize = 64;

/// Runs `work` with the members that draw nothing off the shapes at `places` of `page`, and puts them back.
pub(super) fn without<T>(doc: &mut Document, page: u32, places: Range<usize>, work: impl FnOnce(&mut Document) -> T) -> T {
    let mut whole = doc.clone();
    if let Some(page) = page_mut(&mut whole, page) {
        page.shapes = ShapeList::from_vec(page.shapes.iter().take(places.end).cloned().collect());
    }
    // The members are in the memory all the time.
    let _snapshot = snapshot(&whole);
    let seen: Vec<ShapeList> = {
        let reader = Reader::new(&whole);
        places.clone().map(|at| seen_members(&reader, page, at)).collect()
    };
    for (at, seen) in places.clone().zip(seen) {
        if let Some(shape) = shape_at(doc, page, at, seen.len()) {
            shape.children = seen;
        }
    }
    let done = work(doc);
    for at in places {
        let Some(was) = whole.page(page).and_then(|page| page.shapes.get(at)) else { continue };
        if let Some(shape) = shape_at(doc, page, at, was.children.len()) {
            let mut seen = shape.children.iter().peekable();
            let all = was.children.iter().map(|member| Arc::clone(seen.next_if(|one| one.id == member.id).unwrap_or(member))).collect();
            shape.children = ShapeList::from_vec(all);
        }
    }
    done
}

/// The shape at `at` of `page`, to be written to, when it has another number of members than `count`.
fn shape_at(doc: &mut Document, page: u32, at: usize, count: usize) -> Option<&mut Shape> {
    doc.page(page)?.shapes.get(at).filter(|shape| shape.children.len() != count)?;
    page_mut(doc, page)?.shapes.get_mut(at).map(Arc::make_mut)
}

/// The members of the shape at `at` of `page` that stay on the page: the ones that may draw something, and the one with the widest line, by which the page is fitted, whether it is seen or not.
fn seen_members(reader: &Reader<'_>, page: u32, at: usize) -> ShapeList {
    let Some(shape) = reader.doc().page(page).and_then(|page| page.shapes.get(at)) else { return ShapeList::default() };
    let sheet = |member: usize| {
        let path = [at, member].map(|place| u32::try_from(place).unwrap_or(u32::MAX)).to_vec();
        SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path })
    };
    let weights: Vec<f64> = (0..shape.children.len()).map(|member| line_weight(reader, &sheet(member))).collect();
    let widest = weights.iter().copied().fold(0.0, f64::max);
    let members = shape.children.iter().zip(&weights).enumerate();
    let seen = members.filter(|(member, (one, weight))| (**weight > 0.0 && **weight >= widest) || may_draw(reader, one, &sheet(*member)));
    ShapeList::from_vec(seen.map(|(_, (one, _))| Arc::clone(one)).collect())
}

/// The weight of the line of the shape at `sheet`: 0 for one that draws no line.
fn line_weight(reader: &Reader<'_>, sheet: &SheetRef) -> f64 {
    if reader.number(sheet, "LinePattern") == 0.0 { 0.0 } else { reader.number(sheet, "LineWeight") }
}

/// Whether `shape`, whose sheet is `sheet`, or a member of it may draw something: it has members, is a picture, or has a `Geometry` section that is not hidden.
fn may_draw(reader: &Reader<'_>, shape: &Shape, sheet: &SheetRef) -> bool {
    if !shape.children.is_empty() || shape.kind == ShapeType::Foreign {
        return true;
    }
    let hidden = |ix: Option<u32>| reader.addr_number(sheet, &CellAddr::in_section("Geometry", ix, "NoShow")) != 0.0;
    match reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS) {
        Some(Ok(keys)) => !keys.iter().all(|key| hidden(key.ix)),
        Some(Err(_)) => true,
        None => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/arrange/unseen/tests.rs"]
mod tests;
