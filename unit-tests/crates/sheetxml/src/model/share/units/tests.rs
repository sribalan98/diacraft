use diacraft_doc::{Cell, CellName, Row, Value};

use super::*;

/// A path of one line that ends at `y`.
fn path(y: &str) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    let mut row = Row { ix: Some(1), ..Row::default() };
    row.cells.insert("X".into(), Cell::number(1.0));
    row.cells.insert("Y".into(), Cell::constant(Value::from_text(y)));
    section.rows.push(Arc::new(row));
    Arc::new(section)
}

/// A shape `width` wide with a path that ends at `y` and with `members`.
fn shape(id: u32, width: f64, y: &str, members: Vec<Arc<Shape>>) -> Arc<Shape> {
    let mut sheet = Sheet { sections: vec![path(y)], ..Sheet::default() };
    sheet.cells.put("Width", Cell::number(width));
    Arc::new(Shape { sheet: Arc::new(sheet), children: ShapeList::from_vec(members), ..Shape::new(id) })
}

/// `shape` as it is after `units` has shared it, which says what it said before.
fn shared(units: &mut SharedUnits, shape: Arc<Shape>) -> Arc<Shape> {
    let mut held = Arc::clone(&shape);
    units.share(&mut held);
    assert_eq!(held, shape, "a shape says the same with shared units");
    held
}

#[test]
fn equal_sheets_are_one_allocation_and_so_are_the_equal_sections_of_different_sheets() {
    let mut units = SharedUnits::default();
    let first = shared(&mut units, shape(1, 2.0, "5", Vec::new()));
    let same = shared(&mut units, shape(2, 2.0, "5", Vec::new()));
    let wider = shared(&mut units, shape(3, 3.0, "5", Vec::new()));
    let taller = shared(&mut units, shape(4, 2.0, "6", Vec::new()));
    assert!(Arc::ptr_eq(&first.sheet, &same.sheet));
    assert_eq!((first.id, same.id), (1, 2), "each shape is its own");
    assert!(!Arc::ptr_eq(&first.sheet, &wider.sheet));
    assert!(Arc::ptr_eq(&first.sheet.sections[0], &wider.sheet.sections[0]));
    assert!(!Arc::ptr_eq(&first.sheet, &taller.sheet));
    assert!(!Arc::ptr_eq(&first.sheet.sections[0], &taller.sheet.sections[0]));
}

#[test]
fn members_at_every_depth_have_the_units_of_the_members_before_them() {
    let whole = |id: u32, width: f64| {
        let inner = shape(id + 2, 0.5, "7", Vec::new());
        shape(id, width, "5", vec![shape(id + 1, 1.0, "6", vec![inner])])
    };
    let mut units = SharedUnits::default();
    let first = shared(&mut units, whole(1, 2.0));
    let second = shared(&mut units, whole(4, 9.0));
    assert!(!Arc::ptr_eq(&first.sheet, &second.sheet));
    let member = |shape: &Arc<Shape>| Arc::clone(shape.children.get(0).unwrap());
    let (one, other) = (member(&first), member(&second));
    assert!(Arc::ptr_eq(&one.sheet, &other.sheet));
    assert!(Arc::ptr_eq(&member(&one).sheet, &member(&other).sheet));
    assert_eq!((other.id, member(&other).id), (5, 6), "the members keep their own numbers");
}

#[test]
fn a_shape_whose_units_are_shared_already_stays_the_allocation_it_is() {
    let mut units = SharedUnits::default();
    let mut held = shape(1, 2.0, "5", vec![shape(2, 1.0, "6", Vec::new())]);
    units.share(&mut held);
    let before = Arc::clone(&held);
    units.share(&mut held);
    assert!(Arc::ptr_eq(&held, &before));
}

#[test]
fn units_whose_cells_were_read_in_another_order_are_different_ones() {
    let read = |names: [&str; 2]| {
        let mut sheet = Sheet::default();
        for name in names {
            sheet.cells.insert_read(CellName::new(name), Cell::number(1.0));
        }
        Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(1) })
    };
    let mut units = SharedUnits::default();
    let first = shared(&mut units, read(["PinX", "PinY"]));
    let turned = shared(&mut units, read(["PinY", "PinX"]));
    assert_eq!(first.sheet, turned.sheet, "the model's own comparison does not look at the order");
    assert!(!Arc::ptr_eq(&first.sheet, &turned.sheet));
    assert!(Arc::ptr_eq(&first.sheet, &shared(&mut units, read(["PinX", "PinY"])).sheet));
}

#[test]
fn an_edit_of_one_of_the_shapes_leaves_the_others_as_they_are() {
    let mut units = SharedUnits::default();
    let first = shared(&mut units, shape(1, 2.0, "5", Vec::new()));
    let mut second = shared(&mut units, shape(2, 2.0, "5", Vec::new()));
    let sheet = Arc::make_mut(&mut Arc::make_mut(&mut second).sheet);
    sheet.cells.put("Width", Cell::number(4.0));
    let width = |shape: &Shape| shape.sheet.cell("Width").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    assert_eq!((width(&first), width(&second)), (Some(2.0), Some(4.0)));
}

#[test]
fn the_units_held_under_one_key_are_bounded() {
    // The key of a sheet does not see its raw attributes, so these sheets have one key.
    let raw = |name: &str| {
        let mut sheet = Sheet::default();
        sheet.raw.push(name, "1");
        Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(1) })
    };
    let mut units = SharedUnits::default();
    let is_shared: Vec<bool> = (0..BUCKET_MAX + 2)
        .map(|at| {
            let name = format!("A{at}");
            let first = shared(&mut units, raw(&name));
            Arc::ptr_eq(&first.sheet, &shared(&mut units, raw(&name)).sheet)
        })
        .collect();
    let within: Vec<bool> = (0..BUCKET_MAX + 2).map(|at| at < BUCKET_MAX).collect();
    assert_eq!(is_shared, within);
}
