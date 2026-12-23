use super::*;

fn map() -> HashMap<u32, u32> {
    [(4, 40), (12, 120), (7, 7)].into_iter().collect()
}

#[test]
fn a_sheet_reference_to_a_copied_shape_names_the_copy_and_the_rest_of_the_text_is_kept() {
    let map = map();
    assert_eq!(
        rewrite_refs("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))", &map).unwrap(),
        "PAR(PNT(Sheet.40!Connections.X1,Sheet.40!Connections.Y1))"
    );
    assert_eq!(rewrite_refs("_XFTRIGGER(Sheet.12!EventXFMod)", &map).unwrap(), "_XFTRIGGER(Sheet.120!EventXFMod)");
    assert_eq!(rewrite_refs("Sheet.4!Width + sheet.12!HEIGHT*2", &map).unwrap(), "Sheet.40!Width + sheet.120!HEIGHT*2");
    assert_eq!(rewrite_refs("Sheet.4!SheetRef()", &map).unwrap(), "Sheet.40!SheetRef()");
    // A shape that is kept under its own number still counts as a rewrite only if the number changed text: 7 stays 7.
    assert_eq!(rewrite_refs("Sheet.7!PinX", &map).unwrap(), "Sheet.7!PinX");
}

#[test]
fn a_sheet_reference_after_a_degrees_literal_is_found_and_rewritten() {
    let source = "10°15'+Sheet.5!Width";
    assert_eq!(sheet_refs(source), [(14, 15, 5)]);
    let map: HashMap<u32, u32> = [(5, 50)].into_iter().collect();
    assert_eq!(rewrite_refs(source, &map).as_deref(), Some("10°15'+Sheet.50!Width"));
    assert_eq!(rewrite_refs("10.25°15'+Sheet.5!Width", &map).as_deref(), Some("10.25°15'+Sheet.50!Width"));
    let seconds = "10°15'30\"+Sheet.5!Width";
    assert_eq!(sheet_refs(seconds), [(17, 18, 5)]);
    assert_eq!(rewrite_refs(seconds, &map).as_deref(), Some("10°15'30\"+Sheet.50!Width"));
    assert_eq!(rewrite_refs("10.25°15'30\"+Sheet.5!Width", &map).as_deref(), Some("10.25°15'30\"+Sheet.50!Width"));
}

#[test]
fn a_sheet_reference_after_a_degrees_literal_that_follows_a_word_operator_is_found_and_rewritten() {
    let map: HashMap<u32, u32> = [(2, 4)].into_iter().collect();
    for operator in ["_GT_", "_lt_"] {
        let source = format!("IF(Angle {operator}10°15',1,2)+Sheet.2!Width");
        assert_eq!(rewrite_refs(&source, &map), Some(format!("IF(Angle {operator}10°15',1,2)+Sheet.4!Width")), "{source}");
    }
    let seconds = "IF(Angle _EQ_10°15'30\",1,2)+Sheet.2!Width";
    assert_eq!(rewrite_refs(seconds, &map).as_deref(), Some("IF(Angle _EQ_10°15'30\",1,2)+Sheet.4!Width"));
}

#[test]
fn a_reference_to_a_shape_that_was_not_copied_or_that_is_not_a_reference_is_left_alone() {
    let map = map();
    for kept in [
        "Sheet.5!Width",
        "Width*2",
        "Pages[Site-2]!Sheet.4!EndY",
        "ThePage!Sheet.4!PinX",
        "\"Sheet.4!Width\"",
        "'Sheet.4'!Width",
        "MySheet.4!Width",
        "Sheet.4",
        "Sheet.4.5!Width",
        "Sheet.!Width",
        "Sheet.99999999999!Width",
        "Sheet.4x!Width",
        "Process!Width",
        "",
        "Sheet.",
        "Sheet",
    ] {
        assert_eq!(rewrite_refs(kept, &map), None, "{kept}");
    }
    // A quote closes a string, and the text after it is a formula again; a doubled quote inside one is a quote, not the end.
    assert_eq!(rewrite_refs("IF(A,\"say \"\"Sheet.4!\"\"\",Sheet.4!PinX)", &map).unwrap(), "IF(A,\"say \"\"Sheet.4!\"\"\",Sheet.40!PinX)");
    assert_eq!(rewrite_refs("héllo&Sheet.4!Width", &map).unwrap(), "héllo&Sheet.40!Width");
}

#[test]
fn a_reference_to_a_shape_not_copied_is_found_and_on_another_page_its_cell_becomes_its_cached_value() {
    use diacraft_doc::CellName;
    let map = map();
    assert!(refers_outside("Sheet.5!Width*0.5", &map));
    assert!(refers_outside("PAR(PNT(Sheet.4!Connections.X1,Sheet.9!Connections.Y1))", &map), "one of two is enough");
    assert!(!refers_outside("Sheet.4!Width", &map));
    assert!(!refers_outside("Width*2", &map) && !refers_outside("Pages[Site-2]!Sheet.5!EndY", &map) && !refers_outside("\"Sheet.5!\"", &map));
    let mut sheet = Sheet::default();
    let value = |v: &str| Some(diacraft_doc::Value::from_text(v));
    sheet.cells.insert(CellName::new("Width"), Cell::with_formula("Sheet.5!Width*0.5", value("2")));
    sheet.cells.insert(CellName::new("Height"), Cell::with_formula("Sheet.4!Height", value("3")));
    sheet.cells.insert(CellName::new("PinX"), Cell::with_formula("2*3", value("6")));
    let sheet = Arc::new(sheet);
    // On the page they came from the reference to the shape not copied stays, and the one to a copy is the copy's.
    let same = remap_sheet(&sheet, &map, false);
    assert_eq!(same.cell("Width").unwrap().formula.text(), Some("Sheet.5!Width*0.5"));
    assert_eq!(same.cell("Height").unwrap().formula.text(), Some("Sheet.40!Height"));
    // On another page the cell that names a shape not copied is its cached value, and the others are as they were.
    let other = remap_sheet(&sheet, &map, true);
    let width = other.cell("Width").unwrap();
    assert_eq!((width.formula.text(), width.value.as_ref().map(|v| v.text())), (None, Some("2")));
    assert_eq!(other.cell("Height").unwrap().formula.text(), Some("Sheet.40!Height"));
    assert_eq!(other.cell("PinX").unwrap().formula.text(), Some("2*3"));
}

#[test]
fn a_cell_that_names_a_shape_that_is_going_is_its_cached_value() {
    use diacraft_doc::CellName;
    let mut sheet = Sheet::default();
    let value = |v: &str| Some(diacraft_doc::Value::from_text(v));
    sheet.cells.insert(CellName::new("Width"), Cell::with_formula("Sheet.3!Width*0.25", value("1")).with_unit("IN"));
    sheet.cells.insert(CellName::new("Height"), Cell::with_formula("Sheet.4!Height+Sheet.3!Height", value("5")));
    sheet.cells.insert(CellName::new("PinX"), Cell::with_formula("Sheet.4!PinX", value("2")));
    let sheet = Arc::new(sheet);
    let gone: HashSet<u32> = [3].into_iter().collect();
    let after = freeze_refs(&sheet, &gone);
    let width = after.cell("Width").unwrap();
    assert_eq!((width.formula.text(), width.value.as_ref().map(|v| v.text()), width.unit.as_deref()), (None, Some("1"), Some("IN")));
    assert_eq!(after.cell("Height").unwrap().formula.text(), None, "one name of two is enough");
    assert_eq!(after.cell("PinX").unwrap().formula.text(), Some("Sheet.4!PinX"));
    assert!(Arc::ptr_eq(&freeze_refs(&sheet, &HashSet::new()), &sheet));
}

/// Three cells that name shape 5: one with a cached error, one with no cached value, one guarded.
fn cells_that_freeze_three_ways() -> Arc<Sheet> {
    use diacraft_doc::CellName;
    let mut sheet = Sheet::default();
    let mut with_error = Cell::with_formula("Sheet.5!Width*0.5", Some(diacraft_doc::Value::from_text("2"))).with_unit("IN");
    with_error.error = Some(Arc::from("#REF!"));
    sheet.cells.insert(CellName::new("Width"), with_error);
    sheet.cells.insert(CellName::new("Height"), Cell::with_formula("Sheet.5!Height", None));
    sheet.cells.insert(CellName::new("LocPinX"), Cell::with_formula("GUARD(Sheet.5!Width*0.25)", Some(diacraft_doc::Value::from_text("1"))));
    Arc::new(sheet)
}

fn assert_frozen_three_ways(sheet: &Sheet, what: &str) {
    // The error of the last evaluation is cleared with the formula: a constant reports none (kept, it would be reported for ever).
    let width = sheet.cell("Width").unwrap();
    assert_eq!(
        (width.formula.text(), width.value.as_ref().map(|v| v.text()), width.error.as_deref(), width.unit.as_deref()),
        (None, Some("2"), None, Some("IN")),
        "{what}"
    );
    // No cached value, nothing to be a constant of: the formula stays, and no empty cell (which would read as 0) is made.
    let height = sheet.cell("Height").unwrap();
    assert_eq!((height.formula.text(), height.value.is_none()), (Some("Sheet.5!Height"), true), "{what}");
    // A guard goes with the formula: the cell is a plain constant.
    let guarded = sheet.cell("LocPinX").unwrap();
    assert_eq!((guarded.formula.text(), guarded.value.as_ref().map(|v| v.text()), guarded.is_guarded()), (None, Some("1"), false), "{what}");
}

#[test]
fn a_frozen_cell_has_no_error_keeps_its_formula_when_it_has_no_value_and_loses_a_guard_with_its_formula() {
    let sheet = cells_that_freeze_three_ways();
    let map: HashMap<u32, u32> = HashMap::new();
    assert!(sheet.cell("LocPinX").unwrap().is_guarded());
    assert_frozen_three_ways(&remap_sheet(&sheet, &map, true), "on another page");
    assert_frozen_three_ways(&freeze_refs(&sheet, &[5].into_iter().collect()), "naming a group that goes");
    // On the page they came from nothing is frozen.
    assert!(Arc::ptr_eq(&remap_sheet(&sheet, &map, false), &sheet));
}

#[test]
fn a_name_that_ends_in_the_id_it_was_copied_from_ends_in_the_new_one() {
    assert_eq!(renamed("Process.4", 4, 9).as_deref(), Some("Process.9"));
    assert_eq!(renamed("Sheet.14", 4, 9), None, "14 is not 4");
    assert_eq!(renamed("Process4", 4, 9), None);
    assert_eq!(renamed("Start", 4, 9), None);
    assert_eq!(renamed("A.B.4", 4, 90).as_deref(), Some("A.B.90"));
    assert_eq!(renamed(".4", 4, 9).as_deref(), Some(".9"));
}

#[test]
fn a_sheet_that_names_no_copy_is_the_same_sheet_and_one_that_does_is_a_new_one_with_the_same_cells_otherwise() {
    use diacraft_doc::CellName;
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(diacraft_doc::Value::from_text("2")));
    let sheet = Arc::new(sheet);
    assert!(Arc::ptr_eq(&remap_sheet(&sheet, &map(), false), &sheet));
    assert!(Arc::ptr_eq(&remap_sheet(&sheet, &map(), true), &sheet));
    let mut with = (*sheet).clone();
    with.cells.insert(
        CellName::new("BeginX"),
        Cell::with_formula("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))", Some(diacraft_doc::Value::from_text("3"))),
    );
    let with = Arc::new(with);
    let next = remap_sheet(&with, &map(), false);
    assert!(!Arc::ptr_eq(&next, &with));
    let begin = next.cell("BeginX").unwrap();
    assert_eq!(begin.formula.text(), Some("PAR(PNT(Sheet.40!Connections.X1,Sheet.40!Connections.Y1))"));
    assert_eq!(begin.value.as_ref().map(|v| v.text()), Some("3"), "the cached value is kept");
    assert!(begin.formula.text().is_some() && matches!(&begin.formula, FormulaSlot::Local(f) if f.is_parsed()));
    assert_eq!(next.cell("PinX"), with.cell("PinX"));
    // The original is untouched.
    assert_eq!(with.cell("BeginX").unwrap().formula.text(), Some("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))"));
}

#[test]
fn only_a_formula_that_may_name_a_shape_by_id_is_given_to_the_parser() {
    use diacraft_doc::CellName;
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("PinX"), Cell::with_formula("Width*0.5+SUM(Height,1)", None));
    sheet.cells.insert(CellName::new("Width"), Cell::with_formula("ThePage!PageWidth*0.5", None));
    sheet.cells.insert(CellName::new("PinY"), Cell::with_formula("Sheet.4!PinY", None));
    let sheet = Arc::new(sheet);
    crate::tally::draw::reset();
    let next = remap_sheet(&sheet, &map(), false);
    assert_eq!(crate::tally::draw::formulas_parsed(), 1, "one formula of three names a shape by ID");
    assert_eq!(next.cell("PinY").unwrap().formula.text(), Some("Sheet.40!PinY"));
}

#[test]
fn a_nameless_instance_read_by_its_master_is_renumbered_before_a_call_and_with_blanks_round_the_mark() {
    let stems: HashMap<u32, Arc<str>> = [(7, Arc::from("Disc"))].into_iter().collect();
    let map: HashMap<u32, u32> = [(7, 70)].into_iter().collect();
    assert_eq!(instance_refs("Disc.7!SheetRef()+Disc.7 ! Width", &stems, &map).as_deref(), Some("Sheet.70!SheetRef()+Sheet.70 ! Width"));
    assert_eq!(instance_refs("Big Disc.7!Width", &stems, &map), None, "the name of another master");
}

/// A shape may be named `Data Sheet.4`, and a formula reads it by that name with no quotes: the `Sheet.4` in it is no reference to shape 4.
#[test]
fn a_reference_by_a_name_that_ends_in_sheet_and_a_number_is_kept() {
    for kept in ["Data Sheet.4!Width", "Width+Data Sheet.4!Width", "Pages[Site-2]! Sheet.4!EndY"] {
        assert_eq!(rewrite_refs(kept, &map()), None, "{kept}");
    }
}

/// The formula language takes blanks between a qualifier and its `!`.
#[test]
fn a_sheet_reference_with_a_blank_before_its_mark_names_the_copy() {
    assert_eq!(rewrite_refs("Sheet.4 !Width", &map()).as_deref(), Some("Sheet.40 !Width"));
    assert!(refers_outside("Sheet.5 !Width", &map()), "a shape not copied");
}
