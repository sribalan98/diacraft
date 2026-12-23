use diacraft_doc::{Connect, Connects, Row, RowKey, Section, Value};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder};

use super::cost::{crowded, leaves_moved_out, sibling_leaf};
use super::tests::{group, leaf, refit_n};
use super::*;
use crate::draw::{End, add_connector, page_mut, shape_mut};

/// Where the point (`x`, `y`) of the frame of the top-level shape at `at` is on the page.
fn on_page(doc: &Document, at: &ShapeRef, p: P) -> P {
    Reader::new(doc).pose(&SheetRef::Shape(at.clone())).up(p)
}

/// The number the cell at `addr` of the shape at `at` holds.
fn number(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> f64 {
    Reader::new(doc).addr_number(&SheetRef::Shape(at.clone()), addr)
}

fn row(_section: &str, k: u32) -> RowKey {
    RowKey::Ix(k)
}

/// The handles' section is `Control` in the model. A section of the name `Controls` is not one the model has, and its cells are left as they are.
#[test]
fn a_section_of_the_name_controls_holds_no_points_of_the_group() {
    assert!(own_point_section("Control") && !point_cells("Control", "").is_empty());
    assert!(!own_point_section("Controls"), "`Controls` is how a formula spells the section, not a section");
    assert!(point_cells("Controls", "").is_empty());
}

/// A group with a shape of its own: constant points in `Geometry`, `Connection` and `Control` sections (the model's name; a formula spells the handles
/// `Controls`) and in `TxtPinX` and `TxtPinY`, and a point that follows the group's width by a formula.
fn group_with_its_own_content() -> Document {
    let g = group(20, "5", "5")
        .child(leaf(21, "1"))
        .child(leaf(22, "3"))
        .cell_u("TxtPinX", "2", "IN")
        .cell_u("TxtPinY", "1", "IN")
        .row_type("Geometry", Some(0), row("Geometry", 1), "MoveTo")
        .row_cell("Geometry", Some(0), row("Geometry", 1), "X", "0")
        .row_cell("Geometry", Some(0), row("Geometry", 1), "Y", "0")
        .row_type("Geometry", Some(0), row("Geometry", 2), "LineTo")
        .row_cell("Geometry", Some(0), row("Geometry", 2), "X", "4")
        .row_cell("Geometry", Some(0), row("Geometry", 2), "Y", "2")
        .row_type("Geometry", Some(0), row("Geometry", 3), "LineTo")
        .row_formula("Geometry", Some(0), row("Geometry", 3), "X", "Width*0.5", "2")
        .row_cell("Geometry", Some(0), row("Geometry", 3), "Y", "1")
        .row_type("Geometry", Some(0), row("Geometry", 4), "EllipticalArcTo")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "X", "3")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "Y", "1")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "A", "2")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "B", "1.5")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "C", "0")
        .row_cell("Geometry", Some(0), row("Geometry", 4), "D", "1")
        .row_cell("Connection", None, row("Connection", 0), "X", "1")
        .row_cell("Connection", None, row("Connection", 0), "Y", "1")
        .row_formula("Connection", None, row("Connection", 1), "X", "Width*0.5", "2")
        .row_cell("Connection", None, row("Connection", 1), "Y", "0")
        .row_cell("Control", None, RowKey::name("Row_1"), "X", "2")
        .row_cell("Control", None, RowKey::name("Row_1"), "Y", "1")
        .row_formula("Control", None, RowKey::name("Row_2"), "X", "Width*0.5", "2")
        .row_cell("Control", None, RowKey::name("Row_2"), "Y", "0");
    DocBuilder::new().page(1, PageBuilder::new().shape(g)).build()
}

#[test]
fn a_groups_own_constant_points_stay_where_they_were_on_the_page_and_the_ones_with_a_formula_follow_the_size() {
    let before = group_with_its_own_content();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = before.clone();
    let leaf_at = at.child(0);
    write_length(&mut after, &SheetRef::Shape(leaf_at), "PinX", -1.0).unwrap();
    let moved = Document::clone(&after);
    assert_eq!(refit_n(&before, &mut after), 1);
    // The members moved by 2 in the group's frame (the box now starts 2 to the left of where it did), and so did every constant point.
    let constants = [
        CellAddr::direct("TxtPinX"),
        CellAddr::direct("TxtPinY"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "Y"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(4), "X"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(4), "A"),
        CellAddr::in_row("Connection", None, RowKey::Ix(0), "X"),
        CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"),
    ];
    for addr in &constants {
        let (was, now) = (number(&before, &at, addr), number(&after, &at, addr));
        let along_x = matches!(addr.cell.as_str(), "X" | "A" | "TxtPinX");
        assert!((now - (was + if along_x { 2.0 } else { 0.0 })).abs() < 1e-9, "{addr:?}: {was} to {now}");
    }
    // Where each is on the page: the same, though the frame is another.
    {
        let (px, py) = (CellAddr::direct("TxtPinX"), CellAddr::direct("TxtPinY"));
        let was = on_page(&before, &at, (number(&before, &at, &px), number(&before, &at, &py)));
        let now = on_page(&after, &at, (number(&after, &at, &px), number(&after, &at, &py)));
        assert!((was.0 - now.0).abs() < 1e-9 && (was.1 - now.1).abs() < 1e-9, "the text's pin was at {was:?} and is at {now:?}");
    }
    let at_row = |doc: &Document, k: u32, section: &str, ix: Option<u32>| {
        let (x, y) = (CellAddr::in_row(section, ix, RowKey::Ix(k), "X"), CellAddr::in_row(section, ix, RowKey::Ix(k), "Y"));
        on_page(doc, &at, (number(doc, &at, &x), number(doc, &at, &y)))
    };
    for (k, section, ix) in [(1, "Geometry", Some(0)), (2, "Geometry", Some(0)), (4, "Geometry", Some(0)), (0, "Connection", None)] {
        let (was, now) = (at_row(&before, k, section, ix), at_row(&after, k, section, ix));
        assert!((was.0 - now.0).abs() < 1e-9 && (was.1 - now.1).abs() < 1e-9, "row {k} of {section} was at {was:?} and is at {now:?}");
    }
    // The handles' section is `Control` in the model (a formula spells it `Controls`): its named row's constant point stays on the page too.
    {
        let x = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X");
        let y = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y");
        let was = on_page(&before, &at, (number(&before, &at, &x), number(&before, &at, &y)));
        let now = on_page(&after, &at, (number(&after, &at, &x), number(&after, &at, &y)));
        assert!((was.0 - now.0).abs() < 1e-9 && (was.1 - now.1).abs() < 1e-9, "the control point was at {was:?} and is at {now:?}");
    }
    // A point that follows the width by its formula keeps the formula and follows: the width is 6 now.
    let follows = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(3), "X");
    assert!((number(&after, &at, &follows) - 3.0).abs() < 1e-9, "Width*0.5 of a group 6 wide");
    let shape = after.shape(&at).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(section.rows.get(2).and_then(|r| r.cells.get("X")).and_then(|c| c.formula.text()), Some("Width*0.5"));
    // A control point that is a constant moves with the others; one whose `X` is a formula follows the new width and keeps its formula.
    let handle = CellAddr::in_row("Control", None, RowKey::name("Row_2"), "X");
    assert!((number(&after, &at, &handle) - 3.0).abs() < 1e-9, "Width*0.5 of a group 6 wide, in the handles' section");
    let handles = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Control").unwrap();
    let row = handles.rows.iter().find(|r| r.name.as_deref() == Some("Row_2")).unwrap();
    assert_eq!(row.cells.get("X").and_then(|c| c.formula.text()), Some("Width*0.5"));
    // The same edit with no refit moves them all on the page: the test of the test.
    let was = on_page(&before, &at, (number(&before, &at, &CellAddr::direct("TxtPinX")), 1.0));
    let stale = on_page(&moved, &at, (number(&moved, &at, &CellAddr::direct("TxtPinX")), 1.0));
    assert!((was.0 - stale.0).abs() < 1e-9, "the members' edit alone does not touch the group's own cells");
}

/// The group 20 of two leaves with the points tells apart, in its `Connection` section: a side point (a formula along the side, the constant 0 across
/// it) on the bottom (row 0) and on the left (row 1), a point with a formula on both axes (row 2), the corner, both constants (row 3), and two points whose constant is no 0
/// (rows 4 and 5). And a handle with the same shape as a side point, which is no connection point.
fn group_with_side_points() -> Document {
    let g = group(20, "5", "5")
        .child(leaf(21, "1"))
        .child(leaf(22, "3"))
        .row_formula("Connection", None, RowKey::Ix(0), "X", "Width*0.5", "2")
        .row_cell("Connection", None, RowKey::Ix(0), "Y", "0")
        .row_cell("Connection", None, RowKey::Ix(1), "X", "0")
        .row_formula("Connection", None, RowKey::Ix(1), "Y", "Height*0.5", "1")
        .row_formula("Connection", None, RowKey::Ix(2), "X", "Width*0.5", "2")
        .row_formula("Connection", None, RowKey::Ix(2), "Y", "Height", "2")
        .row_cell("Connection", None, RowKey::Ix(3), "X", "0")
        .row_cell("Connection", None, RowKey::Ix(3), "Y", "0")
        .row_formula("Connection", None, RowKey::Ix(4), "X", "Width*0.5", "2")
        .row_cell("Connection", None, RowKey::Ix(4), "Y", "0.5")
        .row_cell("Connection", None, RowKey::Ix(5), "X", "0")
        .row_cell("Connection", None, RowKey::Ix(5), "Y", "1")
        .row_formula("Control", None, RowKey::name("Row_1"), "X", "Width*0.25", "1")
        .row_cell("Control", None, RowKey::name("Row_1"), "Y", "0");
    DocBuilder::new().page(1, PageBuilder::new().shape(g)).build()
}

/// `before` with the left leaf of the group 20 moved 1 in right and 1 in down, so that the group's lower left corner moves 1 in right and 1 in down.
fn left_leaf_moved_right_and_down(before: &Document) -> Document {
    let mut after = before.clone();
    let leaf_at = SheetRef::Shape(before.find_shape(Owner::Page(1), 20).unwrap().child(0));
    write_length(&mut after, &leaf_at, "PinX", 2.0).unwrap();
    write_length(&mut after, &leaf_at, "PinY", 0.0).unwrap();
    after
}

/// The formula of the cell `name` of row `k` of the group's own `Connection` section: `None` when it is a constant.
fn point_formula(doc: &Document, at: &ShapeRef, k: u32, name: &str) -> Option<String> {
    let section = doc.shape(at).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Connection").unwrap().clone();
    let row = section.rows.iter().find(|r| r.ix == Some(k)).unwrap();
    row.cells.get(name).and_then(|c| c.formula.text()).map(str::to_owned)
}

fn point(doc: &Document, at: &ShapeRef, section: &str, row: RowKey) -> P {
    (number(doc, at, &CellAddr::in_row(section, None, row.clone(), "X")), number(doc, at, &CellAddr::in_row(section, None, row, "Y")))
}

#[test]
fn a_connection_point_with_a_formula_along_a_side_and_a_zero_across_it_stays_on_that_side() {
    let before = group_with_side_points();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = left_leaf_moved_right_and_down(&before);
    assert_eq!(refit_n(&before, &mut after), 1);
    assert!((number(&after, &at, &CellAddr::direct("Width")) - 3.0).abs() < 1e-9);
    assert!((number(&after, &at, &CellAddr::direct("Height")) - 3.0).abs() < 1e-9);
    let near = |got: P, want: P| (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9;
    let points = [
        (0, (1.5, 0.0), "the bottom point"),
        (1, (0.0, 1.5), "the left point"),
        (2, (1.5, 3.0), "the point with two formulas follows the size, as it did"),
        (3, (-1.0, 1.0), "the corner, both constants, stays where it was on the page, as it did"),
        (4, (1.5, 1.5), "a constant that is no 0 is carried, as it was"),
        (5, (-1.0, 2.0), "and so is a pair of constants of which one is a 0"),
    ];
    for (k, want, what) in points {
        let got = point(&after, &at, "Connection", RowKey::Ix(k));
        assert!(near(got, want), "{what}: row {k} is at {got:?} and not {want:?}");
    }
    for (k, name, formula) in [(0, "X", "Width*0.5"), (1, "Y", "Height*0.5"), (2, "X", "Width*0.5"), (2, "Y", "Height")] {
        assert_eq!(point_formula(&after, &at, k, name).as_deref(), Some(formula), "row {k} keeps the formula of {name}");
    }
    assert_eq!(point_formula(&after, &at, 0, "Y"), None, "the 0 is still a constant");
    assert_eq!(point_formula(&after, &at, 1, "X"), None, "the 0 is still a constant");
    // A handle is no connection point (the rule is the connection points'): its 0 is carried, as it was.
    let handle = point(&after, &at, "Control", RowKey::name("Row_1"));
    assert!(near(handle, (0.75, 1.0)), "{handle:?}");
}

/// The same for a formula the group inherits: the row holds its own constant 0 across the side and the master gives the formula along it.
#[test]
fn a_zero_across_a_side_whose_formula_the_group_inherits_stays_on_the_side_too() {
    let master = MasterBuilder::new().shape(group(5, "0", "0").row_formula("Connection", None, RowKey::Ix(0), "X", "Width*0.5", "2").row_cell(
        "Connection",
        None,
        RowKey::Ix(0),
        "Y",
        "1",
    ));
    let g = group(20, "5", "5").master(3).child(leaf(21, "1")).child(leaf(22, "3")).row_cell("Connection", None, RowKey::Ix(0), "Y", "0");
    let before = DocBuilder::new().master(3, master).page(1, PageBuilder::new().shape(g)).build();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = left_leaf_moved_right_and_down(&before);
    assert_eq!(refit_n(&before, &mut after), 1);
    let got = point(&after, &at, "Connection", RowKey::Ix(0));
    assert!((got.0 - 1.5).abs() < 1e-9 && got.1.abs() < 1e-9, "{got:?}");
}

/// A connector glued to a side point follows it to where it is now: the point stays on the side, so the end is on the new side.
#[test]
fn a_connector_glued_to_a_side_point_ends_on_the_new_side() {
    let mut before = group_with_side_points();
    let wire = add_connector(&mut before, 1, &End::Point { x: 1.0, y: 9.0 }, &End::Shape { id: 20, point: Some(1) }).unwrap();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = left_leaf_moved_right_and_down(&before);
    assert_eq!(refit_n(&before, &mut after), 1);
    let side = on_page(&after, &at, (0.0, 1.5));
    assert!((side.0 - 4.0).abs() < 1e-9 && (side.1 - 4.5).abs() < 1e-9, "the middle of the new left side: {side:?}");
    let wire_at = after.find_shape(Owner::Page(1), wire.id).unwrap();
    let end = (number(&after, &wire_at, &CellAddr::direct("EndX")), number(&after, &wire_at, &CellAddr::direct("EndY")));
    assert!((end.0 - side.0).abs() < 1e-9 && (end.1 - side.1).abs() < 1e-9, "the end is at {end:?}, the point at {side:?}");
}

/// A `Geometry` section of `rows` rows of type `row_type` with constant `X` and `Y`, built directly (a row through the builder is a search of the section).
fn rows_section(rows: usize, row_type: &str) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    for k in 0..rows {
        let mut cells = diacraft_doc::Cells::new();
        cells.insert(diacraft_doc::CellName::new("X"), Cell::constant(Value::from_text("1")));
        cells.insert(diacraft_doc::CellName::new("Y"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(Row { ix: Some(u32::try_from(k).unwrap()), row_type: Some(Arc::from(row_type)), cells, ..Row::default() }));
    }
    section
}

/// A `Control` section of `rows` named rows of constant `X` and `Y`, as a reader builds the handles' section (the model's name; a formula spells it
/// `Controls`), built directly so that the named row is the section's key.
fn control_rows_section(rows: usize) -> Section {
    let mut section = Section::new("Control", None);
    for k in 0..rows {
        let mut cells = diacraft_doc::Cells::new();
        cells.insert(diacraft_doc::CellName::new("X"), Cell::constant(Value::from_text("1")));
        cells.insert(diacraft_doc::CellName::new("Y"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(Row { name: Some(Arc::from(format!("Row_{k}"))), cells, ..Row::default() }));
    }
    section
}

#[test]
fn a_groups_own_points_stay_where_they_were_on_the_page_when_a_member_moves_out_on_both_axes() {
    let before = group_with_its_own_content();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = before.clone();
    // The first leaf, a box (0, 0) to (2, 2) in the group's frame, goes to x -1 and y -2: the box starts 2 to the left of where it did and 3 below it.
    write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinY", -2.0).unwrap();
    assert_eq!(refit_n(&before, &mut after), 1);
    let (was_height, height) = (number(&before, &at, &CellAddr::direct("Height")), number(&after, &at, &CellAddr::direct("Height")));
    assert!((height - was_height - 3.0).abs() < 1e-9, "the group grew by 3 below: {was_height} to {height}");
    let geometry = |k: u32, name: &str| CellAddr::in_row("Geometry", Some(0), RowKey::Ix(k), name);
    let pairs = [
        (CellAddr::direct("TxtPinX"), CellAddr::direct("TxtPinY")),
        (geometry(1, "X"), geometry(1, "Y")),
        (geometry(2, "X"), geometry(2, "Y")),
        (geometry(4, "X"), geometry(4, "Y")),
        (geometry(4, "A"), geometry(4, "B")),
        (CellAddr::in_row("Connection", None, RowKey::Ix(0), "X"), CellAddr::in_row("Connection", None, RowKey::Ix(0), "Y")),
        (CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"), CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y")),
    ];
    for (x, y) in &pairs {
        let place = |doc: &Document| on_page(doc, &at, (number(doc, &at, x), number(doc, &at, y)));
        let (was, now) = (place(&before), place(&after));
        assert!((was.0 - now.0).abs() < 1e-9 && (was.1 - now.1).abs() < 1e-9, "{x:?} {y:?} was at {was:?} and is at {now:?}");
    }
}

/// A group of two leaves with a section of `rows` rows of constant points of its own.
fn group_with_rows(rows: usize) -> Document {
    group_with_rows_of(rows, "LineTo")
}

fn group_with_rows_of(rows: usize, row_type: &str) -> Document {
    let g = group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3"));
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(g)).build();
    let shape = shape_mut(&mut doc, 1, &[0]).unwrap();
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(rows_section(rows, row_type)));
    doc
}

/// A group whose own points are `rows` `Geometry` rows and `controls` rows of the handles' canonical `Control` section.
fn group_with_rows_and_controls(rows: usize, controls: usize) -> Document {
    let mut doc = group_with_rows(rows);
    let shape = shape_mut(&mut doc, 1, &[0]).unwrap();
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(control_rows_section(controls)));
    doc
}

/// `groups` sibling groups of two leaves each (`crowded`), every one with **the same allocation** of a section of `rows` rows of its own: a page that would
/// be as large as `groups` times `rows` rows is not built.
fn groups_with_rows(groups: u32, rows: usize) -> Document {
    let mut doc = crowded(1, groups, 0);
    let section = Arc::new(rows_section(rows, "LineTo"));
    for j in 0..groups {
        let shape = shape_mut(&mut doc, 1, &[j + 1]).unwrap();
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::clone(&section));
    }
    doc
}

#[test]
fn thousands_of_groups_each_just_under_the_cap_of_a_group_carry_the_rows_of_the_edit_in_all_and_the_others_are_left_and_said() {
    // One group carries its 10,001 of the edit's 20,000 rows (an `X` and a `Y` written for each); the 1,999 others of the same size are left as they were, for
    // 9,999 are left. Without an allowance for the edit each is carried, and 2,000 times 10,001 rows are written.
    let (groups, rows) = (2_000_u32, MAX_OWN_POINT_ROWS / 2 + 1);
    let before = groups_with_rows(groups, rows);
    let leaves: Vec<u32> = (0..groups).map(sibling_leaf).collect();
    let mut after = leaves_moved_out(&before, &leaves);
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 1);
    assert_eq!(crate::tally::draw::own_points_written(), 2 * rows, "the writes of the edit are bounded by its allowance, not by the groups");
    assert_eq!(report.left.len() + report.unlisted, groups as usize - 1);
    assert_eq!((report.left.len(), report.unlisted), (MAX_LEFT_LISTED, groups as usize - 1 - MAX_LEFT_LISTED));
    assert!(
        report.left.iter().all(|l| l.kind == "group"
            && l.why.contains(&format!("an edit may carry {MAX_OWN_POINT_ROWS} of them in all, of which {} remain", MAX_OWN_POINT_ROWS - rows))),
        "{:?}",
        report.left.first()
    );
}

#[test]
fn a_row_of_more_than_one_point_counts_for_each_of_its_points_in_the_allowance_of_the_edit() {
    // 6,666 rows of an ellipse (three points each) are 19,998 of the 20,000; 6,667 are 20,001, and the group is left, although 6,667 rows are far under 20,000.
    let fits = MAX_OWN_POINT_ROWS / 3;
    let (report, _) = after_a_member_moved_out(&group_with_rows_of(fits, "Ellipse"));
    assert_eq!((report.written, report.left.len()), (1, 0));
    let (report, after) = after_a_member_moved_out(&group_with_rows_of(fits + 1, "Ellipse"));
    assert_eq!((report.written, report.left.len()), (0, 1));
    assert_eq!(crate::tally::draw::own_points_written(), 0, "not a cell written");
    let (rows, weight) = (fits + 1, 3 * (fits + 1));
    assert!(
        report.left[0].why.contains(&format!("its {rows} rows")) && report.left[0].why.contains(&format!("weigh {weight}")),
        "{}",
        report.left[0].why
    );
    assert!(
        report.left[0].why.contains(&format!("an edit may carry {MAX_OWN_POINT_ROWS} in all, of which {MAX_OWN_POINT_ROWS} remain")),
        "{}",
        report.left[0].why
    );
    let at = after.find_shape(Owner::Page(1), 20).unwrap();
    assert!((number(&after, &at, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(0), "X")) - 1.0).abs() < 1e-9, "the row is as it was");
}

/// The report of a refit after the first leaf of the group is moved out.
fn after_a_member_moved_out(before: &Document) -> (Refit, Document) {
    let mut after = before.clone();
    let at = after.find_shape(Owner::Page(1), 20).unwrap();
    write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    crate::tally::draw::reset();
    let report = refit_groups(before, &mut after).unwrap();
    (report, after)
}

#[test]
fn a_group_of_the_most_rows_of_its_own_is_carried_and_one_row_more_is_left_before_a_row_is_read() {
    let (report, after) = after_a_member_moved_out(&group_with_rows(MAX_OWN_POINT_ROWS));
    assert_eq!((report.written, report.left.len()), (1, 0));
    assert_eq!(crate::tally::draw::own_points_written(), 2 * MAX_OWN_POINT_ROWS, "an `X` and a `Y` of each row, one write each");
    let at = after.find_shape(Owner::Page(1), 20).unwrap();
    assert!(
        (number(&after, &at, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(7), "X")) - 3.0).abs() < 1e-9,
        "carried by the 2 the members were"
    );
    let (report, _) = after_a_member_moved_out(&group_with_rows(MAX_OWN_POINT_ROWS + 1));
    assert_eq!(report.written, 0);
    assert_eq!(crate::tally::draw::own_points_written(), 0, "not a row read, not a cell written");
    assert_eq!(report.left.len(), 1);
    assert_eq!((report.left[0].id, report.left[0].kind), (20, "group"));
    assert!(
        report.left[0].why.contains(&format!(
            "it has {} rows of its own geometry, connection points and controls, and an edit may carry {MAX_OWN_POINT_ROWS} of them in all, of which {MAX_OWN_POINT_ROWS} remain",
            MAX_OWN_POINT_ROWS + 1
        )),
        "{}",
        report.left[0].why
    );
}

#[test]
fn the_handles_control_section_counts_its_rows_against_the_allowance_of_the_edit() {
    // The model's `Control` section (a formula spells it `Controls`) is one of the sections of a group's own points: its row counts in the 20,000 rows of the
    // edit, so a group of the most rows plus one handle is left before a row is read. Without it in the count, the handle is passed over and the group is written.
    let (report, _) = after_a_member_moved_out(&group_with_rows_and_controls(MAX_OWN_POINT_ROWS, 1));
    assert_eq!(report.written, 0);
    assert_eq!(crate::tally::draw::own_points_written(), 0, "not a row read, not a cell written");
    assert_eq!(report.left.len(), 1);
    assert!(
        report.left[0].why.contains(&format!(
            "it has {} rows of its own geometry, connection points and controls, and an edit may carry {MAX_OWN_POINT_ROWS} of them in all, of which {MAX_OWN_POINT_ROWS} remain",
            MAX_OWN_POINT_ROWS + 1
        )),
        "{}",
        report.left[0].why
    );
}

#[test]
fn a_group_with_a_hundred_thousand_rows_of_its_own_costs_a_count_of_its_rows_and_no_write() {
    let before = group_with_rows(100_000);
    let (report, after) = after_a_member_moved_out(&before);
    assert_eq!((report.written, crate::tally::draw::own_points_written()), (0, 0));
    assert_eq!(report.left.len(), 1);
    assert!(report.left[0].why.contains("100000 rows"), "{}", report.left[0].why);
    // The edit stands, and the group's sheet is the very allocation it was: nothing was written to it.
    let at = after.find_shape(Owner::Page(1), 20).unwrap();
    let (a, b) = (before.shape(&before.find_shape(Owner::Page(1), 20).unwrap()).unwrap(), after.shape(&at).unwrap());
    assert!(Arc::ptr_eq(&a.sheet, &b.sheet));
}

/// The page of the group `20` of two leaves and a Connection point 0 that follows `Width*0.5`.
fn page_with_a_group() -> PageBuilder {
    let g = group(20, "5", "5")
        .child(leaf(21, "1"))
        .child(leaf(22, "3"))
        .row_formula("Connection", None, RowKey::Ix(0), "X", "Width*0.5", "2")
        .row_formula("Connection", None, RowKey::Ix(0), "Y", "Height*0", "0");
    PageBuilder::new().shape(g)
}

/// `n` connectors on page `page` of `doc` cloned from one the command makes, each with an end glued to the point 0 of the group `20`. `ours` keeps the marker
/// of a connector the engine made, which is what a route is made again for; `broken` holds `Angle` as a constant with an error, so that the route of a
/// connector of a file comes back as none from the routing (and no end is one the engine has to place).
fn glue_clones(doc: &mut Document, page: u32, n: u32, ours: bool, broken: bool) {
    let made = add_connector(doc, page, &End::Point { x: 1.0, y: 9.0 }, &End::Shape { id: 20, point: Some(0) }).unwrap();
    let at = doc.find_shape(Owner::Page(page), made.id).unwrap();
    let mut original = Shape::clone(doc.shape(&at).unwrap());
    if !ours {
        Arc::make_mut(&mut original.sheet).sections.retain(|s| s.name.as_str() != "User");
    }
    if broken {
        let mut cell = Cell::constant(Value::from_text("0"));
        cell.error = Some(Arc::from("#REF!"));
        Arc::make_mut(&mut original.sheet).cells.insert(diacraft_doc::CellName::new("Angle"), cell);
    }
    let rows: Vec<Connect> = doc.page(page).unwrap().connects.iter().filter(|c| c.from_sheet == made.id).cloned().collect();
    let list = page_mut(doc, page).unwrap();
    let mut connects: Vec<Connect> = list.connects.iter().cloned().collect();
    for k in 0..n {
        let id = 50_000 + k;
        list.shapes.push(Arc::new(Shape { id, ..original.clone() }));
        connects.extend(rows.iter().map(|c| Connect { from_sheet: id, ..c.clone() }));
    }
    list.connects = Connects::from_vec(connects);
}

/// The group `20` and `n` connectors cloned onto it (`glue_clones`), on page 1.
fn connectors_on_a_group(n: u32, ours: bool) -> Document {
    let mut doc = DocBuilder::new().page(1, page_with_a_group()).build();
    glue_clones(&mut doc, 1, n, ours, false);
    doc
}

/// `doc` with the first leaf of the group `20` of each page in `pages` moved out of it on the left.
fn leaf_moved_out_on(doc: &Document, pages: &[u32]) -> Document {
    let mut after = doc.clone();
    for page in pages {
        let at = after.find_shape(Owner::Page(*page), 20).unwrap();
        write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    }
    after
}

#[test]
fn five_thousand_connectors_glued_to_one_refitted_group_route_the_most_and_say_the_others() {
    let connectors = 5_000_u32;
    let before = connectors_on_a_group(connectors, true);
    let mut after = before.clone();
    let at = after.find_shape(Owner::Page(1), 20).unwrap();
    write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 1);
    // The most are routed again, and the others are said, each by its `ID`: a hundred listed and the rest counted.
    assert_eq!(crate::tally::draw::connectors_routed(), MAX_REROUTED, "the work of the routing is bounded by the count, not by the connectors");
    // The connector the command made is glued to the group too: one more than the clones.
    let left = connectors as usize + 1 - MAX_REROUTED;
    assert_eq!((report.left.len(), report.unlisted), (MAX_LEFT_LISTED, left - MAX_LEFT_LISTED));
    assert!(report.left.iter().all(|l| l.kind == "connector" && l.why.contains("not routed again") && l.id >= 50_000), "{:?}", report.left.first());
    // One commit, and the steps it took are about 240 for each connector (measured: 1,190,469 for 5,001), far under the budget of 20 million.
    assert_eq!(crate::tally::draw::refit_commits(), 1);
    assert!(crate::tally::draw::refit_commit_steps() <= 300 * u64::from(connectors) + 100_000, "{} steps", crate::tally::draw::refit_commit_steps());
}

#[test]
fn a_budget_that_the_routing_does_not_have_left_keeps_the_refits_and_says_every_connector_it_did_not_route() {
    let connectors = 600_u32;
    let before = connectors_on_a_group(connectors, false);
    let made = || {
        let mut after = before.clone();
        let at = after.find_shape(Owner::Page(1), 20).unwrap();
        write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
        after
    };
    crate::tally::draw::reset();
    let mut whole = made();
    assert_eq!(refit_within(&before, &mut whole, Budget::DEFAULT_STEPS).written, 1);
    let commit = crate::tally::draw::refit_commit_steps();
    // The commit and one step beyond it: the evaluator has nothing left to place the ends with, and the routing is given up whole.
    let mut short = made();
    let report = refit_within(&before, &mut short, commit + 1);
    assert_eq!(report.written, 1, "the group is refitted: its frame and what reads it are worked out");
    let connectors_said = report.left.iter().filter(|l| l.kind == "connector").count() + report.unlisted;
    assert_eq!(connectors_said, connectors as usize + 1, "every connector the routing did not make is said: the clones and the one the command made");
    assert!(report.left.iter().all(|l| l.why.contains("the edit's budget did not cover it")), "{:?}", report.left.first());
    assert_ne!(short, before);
}

/// A refit of the group `20` of a page of `connectors` connectors of a file, glued to it, whose route comes back as none (`Angle` is held with an error): the
/// tries and the routes made, and what the refit said.
fn refit_connectors_with_no_route(connectors: u32) -> (usize, usize, Refit) {
    let mut before = DocBuilder::new().page(1, page_with_a_group()).build();
    glue_clones(&mut before, 1, connectors, false, true);
    let mut after = leaf_moved_out_on(&before, &[1]);
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 1);
    (crate::tally::draw::connectors_attempted(), crate::tally::draw::connectors_routed(), report)
}

#[test]
fn connectors_whose_route_comes_back_as_none_are_attempts_all_the_same_and_the_most_are_attempted() {
    // 2,000 connectors of a file, glued to the group, whose route a refresh gives as none. A count of the routes made would never reach the limit, and each
    // would be tried; the work is the tries, and they are bounded by it.
    let connectors = 2_000_u32;
    let (attempted, routed, report) = refit_connectors_with_no_route(connectors);
    assert_eq!(attempted, MAX_REROUTED, "tries, whatever came of them: {:?}", report.left.first());
    assert!(routed <= 1, "only the connector the command made has a route to make");
    // Every connector not tried is said: the clones, and the one the command made, less the tries.
    let left = connectors as usize + 1 - MAX_REROUTED;
    assert_eq!((report.left.len(), report.unlisted), (MAX_LEFT_LISTED, left - MAX_LEFT_LISTED));
    assert!(report.left.iter().all(|l| l.kind == "connector"), "{:?}", report.left.first());
}

#[test]
fn connectors_on_crossover_glued_to_a_refitted_group_are_tested_within_the_tries_and_the_others_are_said() {
    // 2,000 connectors of ours set to reroute on crossover, glued to the group, whose routes cross no box. The test of each for a crossing
    // is a try as a routing is: the most are tested, and every other one keeps its route and is said.
    // A route that is not made again follows its ends square, and the refit moves the ends: each one tried is followed and written, none is
    // made again by the style.
    let connectors = 2_000_u32;
    let mut before = DocBuilder::new().page(1, page_with_a_group()).build();
    glue_clones(&mut before, 1, connectors, true, false);
    let list = page_mut(&mut before, 1).unwrap();
    for at in 0..list.shapes.len() {
        let shape = list.shapes.get_mut(at).map(Arc::make_mut).unwrap();
        if shape.id != 20 {
            Arc::make_mut(&mut shape.sheet).cells.insert(diacraft_doc::CellName::new("ConFixedCode"), Cell::constant(Value::from_text("3")));
        }
    }
    let mut after = leaf_moved_out_on(&before, &[1]);
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 1);
    let (attempted, routed) = (crate::tally::draw::connectors_attempted(), crate::tally::draw::connectors_routed());
    assert_eq!(attempted, MAX_REROUTED, "a test is a try: {:?}", report.left.first());
    assert_eq!(routed, MAX_REROUTED, "no route crosses a box, so each one tried has its route followed to its ends and none is made again");
    let left = connectors as usize + 1 - MAX_REROUTED;
    assert_eq!((report.left.len(), report.unlisted), (MAX_LEFT_LISTED, left - MAX_LEFT_LISTED));
    assert!(report.left.iter().all(|l| l.kind == "connector" && l.why.contains("not routed again")), "{:?}", report.left.first());
}

#[test]
fn five_thousand_connectors_with_no_route_are_tried_the_most_or_not_at_all_and_every_one_is_said() {
    // At 5,000 the evaluator's budget of the edit does not cover what placing the ends takes, and the routing is given up whole (said, with the reason): the
    // work is bounded either way, and none is lost.
    let connectors = 5_000_u32;
    let (attempted, _, report) = refit_connectors_with_no_route(connectors);
    assert!(attempted <= MAX_REROUTED, "{attempted} tries");
    assert_eq!(attempted + report.left.len() + report.unlisted, connectors as usize + 1, "each connector is tried or said");
}

#[test]
fn the_routing_allowance_is_one_for_the_edit_whatever_the_number_of_pages() {
    // Two pages of 400 connectors each, one edit on both: the 500 attempts of the edit are shared, so the second page is given what the first left.
    let mut before = DocBuilder::new().page(1, page_with_a_group()).page(2, page_with_a_group()).build();
    glue_clones(&mut before, 1, 400, false, true);
    glue_clones(&mut before, 2, 400, false, true);
    let mut after = leaf_moved_out_on(&before, &[1, 2]);
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!(report.written, 2);
    assert_eq!(crate::tally::draw::connectors_attempted(), MAX_REROUTED);
    assert_eq!(report.left.len() + report.unlisted, 2 * 401 - MAX_REROUTED);
}

#[test]
fn the_rows_of_other_sections_and_of_a_deleted_section_are_no_own_points_of_the_group() {
    // Three rows of points, and beside them more rows than an edit may carry in a section that holds none, and in a `Geometry` section that is deleted here.
    let mut doc = group_with_rows(3);
    let shape = shape_mut(&mut doc, 1, &[0]).unwrap();
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut user = Section::new("User", None);
    for k in 0..=MAX_OWN_POINT_ROWS {
        user.rows.push(Arc::new(Row { name: Some(Arc::from(format!("r{k}"))), ..Row::default() }));
    }
    sheet.sections.push(Arc::new(user));
    let mut gone = rows_section(MAX_OWN_POINT_ROWS + 1, "LineTo");
    gone.ix = Some(1);
    gone.del = true;
    sheet.sections.push(Arc::new(gone));
    let (report, _) = after_a_member_moved_out(&doc);
    assert_eq!((report.written, report.left.len()), (1, 0), "{:?}", report.left.first());
    assert_eq!(crate::tally::draw::own_points_written(), 6, "an `X` and a `Y` of each of the three rows of the live section");
}

#[test]
fn a_formula_that_carries_a_point_between_frames_is_found_in_any_case_in_a_cell_and_in_a_row_and_other_formulas_are_not() {
    let with = |formula: &str, in_row: bool| {
        let mut shape = Shape::new(1);
        let cell = Cell::with_formula(formula, None);
        let sheet = Arc::make_mut(&mut shape.sheet);
        if in_row {
            let mut cells = diacraft_doc::Cells::new();
            cells.insert(diacraft_doc::CellName::new("X"), cell);
            let mut section = Section::new("Geometry", Some(0));
            section.rows.push(Arc::new(Row { ix: Some(0), cells, ..Row::default() }));
            sheet.sections.push(Arc::new(section));
        } else {
            sheet.cells.insert(diacraft_doc::CellName::new("PinX"), cell);
        }
        has_frame_formula(&shape.sheet)
    };
    for in_row in [false, true] {
        assert!(with("PAR(PNT(1,2))", in_row), "PAR, in a row: {in_row}");
        assert!(with("1+par(pnt(1,2))", in_row), "in any case, in a row: {in_row}");
        assert!(with("LOC(Sheet.3!PinX)", in_row), "LOC, in a row: {in_row}");
        assert!(with("x+loc(1)", in_row), "LOC in any case, in a row: {in_row}");
        assert!(!with("Width*0.5", in_row), "a formula of another kind, in a row: {in_row}");
        assert!(!with("PA", in_row), "a text shorter than the word, in a row: {in_row}");
    }
    assert!(contains_ci("anything", "") && contains_ci("", ""), "the empty word is in every text, and is no panic");
    assert!(!contains_ci("", "x") && contains_ci("a loc( b", "LOC("));
}

#[test]
fn groups_all_left_by_a_commit_the_budget_does_not_cover_are_said_up_to_the_list_and_the_rest_counted() {
    // 4,999 groups of two leaves, all of them refitted and then left by a commit that one step of the evaluator does not cover: each is said (up to the list), and
    // none is refused for the file's not holding it.
    let siblings = 4_999_u32;
    let before = crowded(1, siblings, 0);
    let all: Vec<u32> = (0..siblings).map(sibling_leaf).collect();
    let mut after = leaves_moved_out(&before, &all);
    let report = refit_within(&before, &mut after, 1);
    assert_eq!((report.written, report.left.len(), report.unlisted), (0, MAX_LEFT_LISTED, siblings as usize - MAX_LEFT_LISTED));
}

#[test]
fn a_group_with_lock_calc_wh_set_keeps_its_frame_and_is_not_reported() {
    let g = group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3")).cell("LockCalcWH", "1");
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(g)).build();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = before.clone();
    write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    let kept = after.clone();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!((report.written, report.left.len(), report.unlisted), (0, 0, 0));
    assert!(after == kept, "the group is as the edit left it");
    // The same group without the lock is refitted.
    let mut free = DocBuilder::new().page(1, PageBuilder::new().shape(group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3")))).build();
    let before = free.clone();
    write_length(&mut free, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
    assert_eq!(refit_n(&before, &mut free), 1);
}

#[test]
fn a_move_inside_the_box_writes_no_group_commits_nothing_and_leaves_the_groups_shape_alone() {
    // Three leaves: A and B give the box, C is inside it.
    let g = group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3")).child(leaf(23, "2"));
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(g)).build();
    let at = before.find_shape(Owner::Page(1), 20).unwrap();
    let mut after = before.clone();
    write_length(&mut after, &SheetRef::Shape(at.child(2)), "PinX", 2.5).unwrap();
    let edited = after.clone();
    crate::tally::draw::reset();
    let report = refit_groups(&before, &mut after).unwrap();
    assert_eq!((report.written, report.left.len(), crate::tally::draw::refit_commits()), (0, 0, 0));
    let group_of = |doc: &Document| Arc::clone(doc.page(1).unwrap().shapes.get(0).unwrap());
    assert!(Arc::ptr_eq(&group_of(&edited), &group_of(&after)), "the refit did not touch the group");
    assert!(after == edited);
}

#[test]
fn a_failure_of_a_groups_own_refit_is_said_and_not_swallowed() {
    let g = group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3"));
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(g)).build();
    let moved = |before: &Document| {
        let mut after = before.clone();
        let at = after.find_shape(Owner::Page(1), 20).unwrap();
        write_length(&mut after, &SheetRef::Shape(at.child(0)), "PinX", -1.0).unwrap();
        after
    };
    crate::fault::arm_refit_fail();
    let report = refit_groups(&before, &mut moved(&before)).unwrap();
    assert_eq!(report.written, 0);
    assert_eq!(report.left, [Left::group(1, 20, "its refit failed: a failure the test made".to_owned())]);
    // Nothing is left over: the next edit is refitted.
    assert_eq!(refit_n(&before, &mut moved(&before)), 1);
}
