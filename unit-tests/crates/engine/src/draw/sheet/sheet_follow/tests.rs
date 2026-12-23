use diacraft_doc::Value;
use diacraft_formula::RefSpan;

use super::*;

fn span(source: &str, at: usize) -> RefSpan {
    reference_spans(source).unwrap().remove(at)
}

fn remap_rows(name: &str, geometry: bool, rows: &[(u32, Fate)]) -> Remap {
    let mut remap = Remap::new(SheetRef::Document, name);
    remap.rows_of = Some(geometry.then_some(0));
    remap.rows = rows.iter().copied().collect();
    remap
}

fn apply(source: &str, edit: (Range<usize>, String)) -> String {
    format!("{}{}{}", &source[..edit.0.start], edit.1, &source[edit.0.end..])
}

#[test]
fn a_row_number_is_written_where_the_reference_spells_it_whatever_the_spelling() {
    let remap = remap_rows("Scratch", false, &[(2, Fate::To(3)), (0, Fate::To(1))]);
    let at = |source: &str, row: u32| {
        let addr = CellAddr::in_row("Scratch", None, RowKey::Ix(row), "A");
        remap.edit(&SheetRef::Document, &addr, &span(source, 0), source).map(|e| apply(source, e))
    };
    // The digits that end a name, the digits of an index, the number a name with none leaves out (row 1), and a quoted name.
    assert_eq!(at("Scratch.A3", 2), Some("Scratch.A4".to_owned()));
    assert_eq!(at("Scratch.A[3]", 2), Some("Scratch.A[4]".to_owned()));
    assert_eq!(at("Scratch.A", 0), Some("Scratch.A2".to_owned()));
    assert_eq!(at("Scratch.'A3'", 2), Some("Scratch.'A4'".to_owned()));
    // A row that stays is not touched, and nor is another section's.
    assert_eq!(at("Scratch.A9", 8), None);
    let other = CellAddr::in_row("User", None, RowKey::Ix(2), "A");
    assert_eq!(remap.edit(&SheetRef::Document, &other, &span("User.A3", 0), "User.A3"), None);
    assert_eq!(remap.edit(&SheetRef::Style(1), &CellAddr::in_row("Scratch", None, RowKey::Ix(2), "A"), &span("Scratch.A3", 0), "Scratch.A3"), None);
}

#[test]
fn a_geometry_row_is_numbered_by_its_ix_and_a_section_by_its_ix_plus_one() {
    let mut remap = remap_rows("Geometry", true, &[(4, Fate::To(5)), (3, Fate::Goes)]);
    remap.sections.insert(Some(2), Fate::To(1));
    remap.rows_of = Some(Some(0));
    let row = |source: &str, section: u32, row: u32| {
        let addr = CellAddr::in_row("Geometry", Some(section), RowKey::Ix(row), "X");
        remap.edit(&SheetRef::Document, &addr, &span(source, 0), source).map(|e| apply(source, e))
    };
    assert_eq!(row("Geometry1.X4", 0, 4), Some("Geometry1.X5".to_owned()));
    assert_eq!(row("Sheet.2!Geometry1.X3", 0, 3), Some("REF()".to_owned()), "the qualifier goes with the reference that is no more");
    // A row of another section of the same name is not the one that moves; a section that takes another number is written with it.
    assert_eq!(row("Geometry2.X4", 1, 4), None);
    assert_eq!(row("Geometry3.X2", 2, 2), Some("Geometry2.X2".to_owned()));
}

#[test]
fn a_text_that_holds_a_name_in_any_letter_case_is_found_without_a_parse() {
    assert!(holds_ignoring_case("1+Pages[Site]!A", "pages["));
    assert!(holds_ignoring_case("PAGES[x]", "pages["));
    assert!(!holds_ignoring_case("Page[1]", "pages["));
    assert!(holds_ignoring_case("anything", ""));
}

#[test]
fn a_glue_row_that_names_its_point_and_gives_no_part_goes_with_the_point() {
    // A row glued to a point that went is dropped. This one tells the point by its name alone, as a file may.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    s.execute("connector.add", &serde_json::json!({"page": 1, "from": {"id": 1, "point": 0}, "to": {"x": 4.0, "y": 4.0}})).unwrap();
    let mut doc = s.document().unwrap().clone();
    let on = |doc: &Document, id: u32| SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let (shape, line) = (on(&doc, 1), on(&doc, 2));
    for (cell, formula, value) in [("X", "Width*0.5", "0.5"), ("Y", "Height", "1")] {
        let at = CellAddr::in_row("Connection", None, RowKey::Name(Arc::from("Foo")), cell);
        sheet_mut(&mut doc, &shape).unwrap().set_cell(&at, Cell::with_formula(formula, Some(Value::from_text(value)))).unwrap();
    }
    for (cell, value) in [("BeginX", "1.5"), ("BeginY", "2")] {
        let glued = Cell::with_formula("PAR(PNT(Sheet.1!Connections.Foo.X,Sheet.1!Connections.Foo.Y))", Some(Value::from_text(value)));
        sheet_mut(&mut doc, &line).unwrap().set_cell(&CellAddr::direct(cell), glued).unwrap();
    }
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    let named = page.connects.iter().map(|c| Connect { to_cell: Some(Arc::from("Connections.Foo.X")), to_part: None, ..c.clone() }).collect();
    page.connects = Connects::from_vec(named);
    let mut s = crate::Session::with_test_document(doc).unwrap();
    let deleted = s.execute("sheet.delete_row", &serde_json::json!({"page": 1, "id": 1, "section": "Connection", "row": "Foo"}));
    assert!(deleted.is_ok(), "the row is deleted: {deleted:?}");
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.iter().count(), 0, "the glue row of the point went with it");
}

#[test]
fn a_glue_row_goes_with_a_point_it_names_in_another_letter_case_and_stays_with_a_point_that_stays() {
    for (row_cell, deleted, rows_left) in [("Connections.foo.X", "Foo", 0), ("Connections.Foo.X", "Bar", 1)] {
        let mut s = crate::Session::new();
        s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
        s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
        s.execute("connector.add", &serde_json::json!({"page": 1, "from": {"id": 1, "point": 0}, "to": {"x": 4.0, "y": 4.0}})).unwrap();
        let mut doc = s.document().unwrap().clone();
        let shape = SheetRef::Shape(doc.find_shape(Owner::Page(1), 1).unwrap());
        for name in ["Foo", "Bar"] {
            for (cell, value) in [("X", "0.5"), ("Y", "1")] {
                let at = CellAddr::in_row("Connection", None, RowKey::Name(Arc::from(name)), cell);
                sheet_mut(&mut doc, &shape).unwrap().set_cell(&at, Cell::constant(Value::from_text(value))).unwrap();
            }
        }
        let page = crate::draw::page_mut(&mut doc, 1).unwrap();
        let named = page.connects.iter().map(|c| Connect { to_cell: Some(Arc::from(row_cell)), to_part: None, ..c.clone() }).collect();
        page.connects = Connects::from_vec(named);
        let mut s = crate::Session::with_test_document(doc).unwrap();
        s.execute("sheet.delete_row", &serde_json::json!({"page": 1, "id": 1, "section": "Connection", "row": deleted})).unwrap();
        assert_eq!(s.document().unwrap().page(1).unwrap().connects.iter().count(), rows_left, "{row_cell} with {deleted} deleted");
    }
}
