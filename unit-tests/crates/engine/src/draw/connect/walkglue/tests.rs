use std::sync::Arc;

use diacraft_doc::{CellName, Connect, Connects};

use super::*;

fn plain(name: &str, v: f64) -> (CellName, Cell) {
    (CellName::new(name), Cell::constant(Value::from_text(&number_text(v))).with_unit("IN"))
}

/// A connector with plain ends at (1, 2) and (3, 4), as an `.odg` file's is read.
fn connector() -> Shape {
    let mut shape = Shape::new(9);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, v) in [("BeginX", 1.0), ("BeginY", 2.0), ("EndX", 3.0), ("EndY", 4.0)] {
        let (name, cell) = plain(name, v);
        sheet.cells.insert(name, cell);
    }
    shape
}

fn formula(shape: &Shape, name: &str) -> Option<String> {
    shape.sheet.cell(name).and_then(|c| c.formula.text()).map(str::to_owned)
}

#[test]
fn plain_ends_glued_to_the_whole_of_a_shape_are_given_the_formulas_and_the_triggers() {
    let dressed = dress_shape(&connector(), &[Some(4), Some(5)]).expect("two plain ends are dressed");
    for name in ["BeginX", "BeginY"] {
        assert_eq!(formula(&dressed, name).as_deref(), Some("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"), "{name}");
    }
    for name in ["EndX", "EndY"] {
        assert_eq!(formula(&dressed, name).as_deref(), Some("_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"), "{name}");
    }
    assert_eq!(formula(&dressed, "BegTrigger").as_deref(), Some("_XFTRIGGER(Sheet.4!EventXFMod)"));
    assert_eq!(formula(&dressed, "EndTrigger").as_deref(), Some("_XFTRIGGER(Sheet.5!EventXFMod)"));
    // The place is the result, and the unit is gone (`_WALKGLUE`-R2).
    let begin_y = dressed.sheet.cell("BeginY").unwrap();
    assert_eq!((begin_y.value.as_ref().and_then(Value::number), begin_y.unit.as_deref()), (Some(2.0), None));
}

#[test]
fn an_end_that_is_not_glued_to_the_whole_of_a_shape_is_left_as_it_is() {
    let dressed = dress_shape(&connector(), &[Some(4), None]).expect("the begin is dressed");
    assert!(formula(&dressed, "EndX").is_none() && formula(&dressed, "EndY").is_none() && formula(&dressed, "EndTrigger").is_none());
    assert!(dress_shape(&connector(), &[None, None]).is_none());
}

#[test]
fn ends_that_hold_formulas_already_are_left_as_they_are_and_so_is_a_trigger_that_has_one() {
    let mut shape = connector();
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("BeginX"), Cell::with_formula("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)", Some(Value::from_text("1"))));
    sheet.cells.insert(CellName::new("BeginY"), Cell::with_formula("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)", Some(Value::from_text("2"))));
    sheet.cells.insert(CellName::new("BegTrigger"), Cell::with_formula("_XFTRIGGER(Sheet.8!EventXFMod)", Some(Value::from_text("2"))));
    assert!(dress_shape(&shape, &[Some(4), None]).is_none(), "a file's own glue is kept as it is");
    // The end has plain cells and a trigger of its own: only the cells are dressed.
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("EndTrigger"), Cell::with_formula("_XFTRIGGER(Sheet.8!EventXFMod)", Some(Value::from_text("2"))));
    let dressed = dress_shape(&shape, &[None, Some(5)]).expect("the end is dressed");
    assert_eq!(formula(&dressed, "EndTrigger").as_deref(), Some("_XFTRIGGER(Sheet.8!EventXFMod)"), "a trigger that has a formula keeps it");
    assert_eq!(formula(&dressed, "EndY").as_deref(), Some("_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"));
}

#[test]
fn a_cell_that_is_no_plain_place_is_not_dressed() {
    let mut shape = connector();
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("BeginX"), Cell::constant(Value::from_text("abc")));
    let mut with_error = Cell::constant(Value::from_text("2"));
    with_error.error = Some(Arc::from("#REF!"));
    sheet.cells.insert(CellName::new("BeginY"), with_error);
    assert!(dress_shape(&shape, &[Some(4), None]).is_none(), "a text and an error are not places");
}

#[test]
fn the_targets_of_the_whole_shape_ends_of_a_page_are_found_by_connector_and_end() {
    let row = |from: u32, cell: &str, to: u32, part: u32| Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        from_part: Some(9),
        to_sheet: to,
        to_cell: Some(Arc::from("PinX")),
        to_part: Some(part),
        ..Connect::default()
    };
    let mut page = Page::new(1, "Page-1");
    page.connects = Connects::from_vec(vec![
        row(7, "BeginX", 1, 3),
        row(7, "EndX", 2, 100),
        row(8, "EndX", 2, 3),
        row(8, "BeginY", 6, 3),
        row(9, "Elsewhere", 1, 3),
    ]);
    let ends = whole_ends(&page);
    assert_eq!(ends.get(&7), Some(&[Some(1), None]), "a point end is no whole-shape end");
    assert_eq!(ends.get(&8), Some(&[Some(6), Some(2)]));
    assert!(!ends.contains_key(&9));
}

#[test]
fn the_end_cells_name_their_own_trigger_first_and_the_other_trigger_second() {
    assert_eq!(end_formula(Which::Begin), "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)");
    assert_eq!(end_formula(Which::End), "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)");
    assert_eq!((trigger_name(Which::Begin), trigger_name(Which::End)), ("BegTrigger", "EndTrigger"));
}

#[test]
fn the_trigger_names_the_target_by_its_sheet_prefix_and_holds_two_with_no_unit() {
    let cell = trigger_cell(12);
    assert_eq!(cell.formula.text(), Some("_XFTRIGGER(Sheet.12!EventXFMod)"));
    assert_eq!(cell.value.as_ref().and_then(Value::number), Some(2.0));
    assert_eq!(cell.unit, None);
}

#[test]
fn a_trigger_that_named_a_deleted_shape_names_none_and_is_otherwise_as_it_was() {
    let cell = trigger_cell(12);
    let after = trigger_after_delete(&cell, 12).expect("the call named shape 12");
    assert_eq!(after.formula.text(), Some("_XFTRIGGER(REF())"));
    assert_eq!((after.value.as_ref().and_then(Value::number), after.unit.as_deref(), after.error.is_none()), (Some(2.0), None, true));
    // Another shape's, and a formula of another kind, are not the glue's to rewrite.
    assert!(trigger_after_delete(&cell, 13).is_none());
    assert!(trigger_after_delete(&trigger_after_delete(&cell, 12).unwrap(), 12).is_none());
    assert!(trigger_after_delete(&Cell::with_formula("_XFTRIGGER(EventXFMod)", Some(Value::from_text("1"))), 12).is_none());
    assert!(trigger_after_delete(&Cell::constant(Value::from_text("2")), 12).is_none());
}

#[test]
fn an_end_cell_holds_the_formula_and_the_place_as_a_length_with_no_unit() {
    let cell = end_cell(Which::End, 3.25);
    assert!(matches!(cell.formula, FormulaSlot::Local(_)));
    assert_eq!(cell.formula.text(), Some("_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"));
    assert_eq!(cell.value.as_ref().and_then(Value::number), Some(3.25));
    assert_eq!(cell.unit, None);
}
