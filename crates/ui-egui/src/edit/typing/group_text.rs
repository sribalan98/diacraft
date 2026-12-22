//! Where text typed on a group goes.
//!
//! The rules are `docs/commands/text.md`. A group's `IsTextEditTarget`, found by inheritance and TRUE where nothing gives
//! one, says whether the group takes the text typed on it (TRUE) or sends it to the member on top of the stack, the last in document
//! order that is drawn (FALSE); **a cell that holds a formula and no saved value reads what its formula works out to**, as the picture reads
//! it. **The window reads it when an edit begins**, so an edit that is open stays where it opened. **Assumed, as no specification
//! says**: the walk goes on through a member that is a group with its own cell FALSE, at most [`MAX_GROUP_DEPTH`] levels down, so that a
//! group of groups ends at a shape that holds text.

use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::draw::worked::Worked;

use crate::edit::scene::MAX_GROUP_DEPTH;

/// The most members looked at, counted from the end of a group's list, for one that is drawn: a group of many deleted shapes is no hang.
const MAX_SCAN: usize = 5_000;

/// Whether a cell holding `value` reads TRUE: a number that is not 0, or any word that is not `FALSE`. Nothing at all is TRUE, the default.
fn reads_true(value: Option<&str>) -> bool {
    let Some(text) = value.map(str::trim) else { return true };
    match text.parse::<f64>() {
        Ok(n) if n.is_finite() => n != 0.0,
        _ => !text.eq_ignore_ascii_case("false"),
    }
}

/// Whether text typed on the group at `at` goes to the group itself: its `IsTextEditTarget`, found by inheritance, reads TRUE. A cell with a formula and no saved value is what
/// the formula works out to (a number that is not 0, or a word that is not `FALSE`), and when the formula gives none it reads as the picture reads a formula that cannot be worked out
/// (`Worked::unanswered`: the root style's cell, which is TRUE but for the file that holds 0 there).
fn takes_text_itself(res: &Resolver<'_>, worked: &Worked<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::direct("IsTextEditTarget");
    let text = res.resolve(&sheet, &addr).and_then(|found| worked.text_of(&sheet, &addr, &found));
    reads_true(text.as_deref())
}

/// The shape that text typed on shape `id` of page `page` reaches: `id` itself, unless it is a group whose `IsTextEditTarget` is FALSE, and then the
/// member on top of the stack (the last that is drawn), and again, down through the groups among them, for as many levels as the pointer reads
/// ([`MAX_GROUP_DEPTH`]). A shape the page does not have, a shape that is no group and a group with no member that is drawn are `id`.
pub(in crate::edit) fn text_target(doc: &Document, page: u32, id: u32) -> u32 {
    let owner = Owner::Page(page);
    let Some(mut at) = doc.find_shape(owner, id) else { return id };
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    for _ in 0..MAX_GROUP_DEPTH {
        let Some(shape) = doc.shape(&at) else { break };
        if shape.kind != ShapeType::Group || takes_text_itself(&res, &worked, &at) {
            break;
        }
        let last = shape.children.iter().enumerate().rev().take(MAX_SCAN).find(|(_, member)| !member.del && member.kind != ShapeType::Guide);
        let Some(index) = last.and_then(|(index, _)| u32::try_from(index).ok()) else { break };
        at = at.child(index);
    }
    // An `ID` that a hostile file repeats names the first shape that has it, not this one: the text would go to another shape, so it stays with `id`.
    match doc.shape(&at) {
        Some(shape) if doc.find_shape(owner, shape.id).as_ref() == Some(&at) => shape.id,
        _ => id,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/typing/group_text/tests.rs"]
mod tests;
