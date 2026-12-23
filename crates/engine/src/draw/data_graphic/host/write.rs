//! The shapes of a drawing of a graphic written: the rows, the cells and the members of each, in place of the members it held.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, Master, RowKey, Shape, ShapeList, ShapeType, Value};
use diacraft_sort::SharedSort as _;

use super::{Plan, places_of};
use crate::draw::data_graphic::colour;
use crate::draw::data_graphic::definition::Definition;
use crate::draw::data_graphic::page;
use crate::draw::{Problem, shape_mut};

/// Writes each shape of `plans`, whose `ID`s are `hosts` in the same order, and then says where each is now. **A shape inside another is written first**: a write moves the members
/// that stay to the end of their list, so it moves the paths of what is inside the shape it writes, and those are written already. → the `ID`s of the members, in the order of `plans`.
pub(super) fn all(
    doc: &mut Document,
    page_id: u32,
    plans: &mut [Plan],
    hosts: &[u32],
    definition: &Definition,
    master: &Master,
    stay: &HashSet<u32>,
) -> Result<Vec<u32>, Problem> {
    let mut deepest_first: Vec<&Plan> = plans.iter().collect();
    deepest_first.shared_sort_by_key(|plan| std::cmp::Reverse(plan.at.path.len()));
    for plan in deepest_first {
        one(doc, page_id, plan, definition, master, stay)?;
    }
    for (plan, at) in plans.iter_mut().zip(places_of(doc, page_id, hosts)?) {
        plan.at = at;
    }
    Ok(plans.iter().flat_map(|plan| plan.members.iter().map(|m| m.id)).collect())
}

/// Writes a shape's rows, its cells and its members, in place of the members `stay` that it holds.
fn one(doc: &mut Document, page_id: u32, plan: &Plan, definition: &Definition, master: &Master, stay: &HashSet<u32>) -> Result<(), Problem> {
    if plan.at.path.len() + 2 >= MAX_SHAPE_DEPTH && !plan.members.is_empty() {
        return Err(Problem::failed("the shape is inside too many groups to draw a data graphic on it"));
    }
    let shape = shape_mut(doc, page_id, &plan.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    page::write_host_rows(shape, master, definition.default_position)?;
    for (row, formula) in &plan.values {
        let cell = Cell::with_formula(formula, None);
        shape.counted_sheet().set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell)?;
    }
    if !plan.members.is_empty() {
        let own = shape.children.iter().any(|c| !c.del && !stay.contains(&c.id));
        let mut writes = vec![(CellAddr::direct("LockCalcWH"), Cell::constant(Value::from_text("1")))];
        shape.kind = ShapeType::Group;
        // The items stand over the shape's own geometry; a group a person made is drawn as it was.
        if !own {
            writes.push((CellAddr::direct("DisplayMode"), Cell::constant(Value::from_text("1"))));
        }
        colour::keep_and_write(doc, page_id, &plan.at, writes)?;
    }
    let shape = shape_mut(doc, page_id, &plan.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut members: Vec<Arc<Shape>> = shape.children.iter().filter(|c| c.del || !stay.contains(&c.id)).cloned().collect();
    members.extend(plan.members.iter().cloned().map(Arc::new));
    shape.edit_members(|list| *list = ShapeList::from_vec(members));
    if definition.hides_text {
        let hidden = Cell::constant(Value::from_text("1")).with_unit("BOOL");
        colour::keep_and_write(doc, page_id, &plan.at, vec![(CellAddr::direct("HideText"), hidden)])?;
    }
    Ok(())
}
