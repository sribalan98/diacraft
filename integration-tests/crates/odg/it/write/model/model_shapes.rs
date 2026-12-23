//! The shapes of a model written from nothing (`write_with(doc, None, ..)`): each refusal of the new-shape path that an earlier writer left, closed, and read back through the real reader.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::shapes::write_new::{connector, glue, push_shape};

/// A `Connection` row: its `IX`, and each cell's name, formula and number, in name order.
type Point = (Option<u32>, Vec<(String, Option<String>, Option<f64>)>);

/// The drawing `doc` written from the model alone and read again, with the bytes and the classes of the notes.
fn round(doc: &Document) -> (Document, Vec<u8>, Vec<&'static str>) {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    let notes = written.notes.iter().map(diacraft_odg::SaveNote::class).collect();
    (back, written.bytes, notes)
}

fn content(bytes: &[u8]) -> String {
    let package = diacraft_odg::package::Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part("content.xml").unwrap().to_vec()).unwrap()
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

/// A new line between two rectangles that `connector.add` made: the ends glued, and neither of the two route cells a connector of a file holds.
fn glued_line() -> Document {
    let mut doc = blank(2);
    let mut line = connector(3, (4.0, 4.0, 8.0, 4.0));
    let sheet = Arc::make_mut(&mut line.sheet);
    sheet.cells.remove("ShapeRouteStyle");
    sheet.cells.remove("ConLineRouteExt");
    sheet.sections.retain(|s| s.name.as_str() != "User");
    push_shape(&mut doc, line);
    glue(&mut doc, 3, true, 1, 3);
    glue(&mut doc, 3, false, 2, 1);
    doc
}

#[test]
fn a_new_line_glued_to_a_shape_is_written_as_a_connector_glued_to_it() {
    let (back, bytes, _) = round(&glued_line());
    let xml = content(&bytes);
    assert!(xml.contains("<draw:connector "), "a line that is glued is a connector: {xml}");
    assert!(!xml.contains("<draw:line "), "{xml}");
    let page = back.pages.get(0).unwrap();
    let from_line: Vec<_> = page.connects.iter().collect();
    assert_eq!(from_line.len(), 2, "both ends are glued when the file is read again");
    let (begin, end) = (xml.contains("draw:start-shape="), xml.contains("draw:end-shape="));
    assert!(begin && end, "{xml}");
}

/// A curved connector as the engine makes one: a `MoveTo` and one quadratic `NURBSTo` through a control point, in the connector's own frame.
fn curved() -> Document {
    curved_to((8.0, 6.0))
}

/// [`curved()`] with its end at `end`, inches from the page's bottom left.
fn curved_to(end: (f64, f64)) -> Document {
    let mut doc = blank(2);
    let mut curve = connector(3, (4.0, 4.0, end.0, end.1));
    let sheet = Arc::make_mut(&mut curve.sheet);
    sheet.cells.insert(CellName::new("ConLineRouteExt"), Cell::constant(Value::from_number(2.0).unwrap()));
    sheet.cells.insert(CellName::new("ShapeRouteStyle"), Cell::constant(Value::from_number(1.0).unwrap()));
    let length = number_of(sheet, "Width");
    let mut geometry = Section::new("Geometry", Some(0));
    let mut put = |kind: &str, ix: u32, cells: &[(&str, &str, Option<&str>)]| {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
        for (name, text, unit) in cells {
            let mut cell = Cell::constant(Value::from_text(text));
            if let Some(unit) = unit {
                cell = cell.with_unit(unit);
            }
            row.cells.insert(CellName::new(name), cell);
        }
        geometry.rows.push(Arc::new(row));
    };
    put("MoveTo", 1, &[("X", "0", Some("IN")), ("Y", "0", Some("IN"))]);
    let end_x = format!("{length}");
    let via_x = format!("{}", length / 2.0);
    put(
        "NURBSTo",
        2,
        &[
            ("X", &end_x, Some("IN")),
            ("Y", "0", Some("IN")),
            ("A", "1", None),
            ("B", "1", None),
            ("C", "0", None),
            ("D", "1", None),
            ("E", &format!("NURBS(1,2,1,1,{via_x},0.5,0,1)"), Some("NURBS")),
        ],
    );
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    sheet.sections.push(Arc::new(geometry));
    push_shape(&mut doc, curve);
    glue(&mut doc, 3, true, 1, 3);
    glue(&mut doc, 3, false, 2, 3);
    doc
}

fn number_of(sheet: &diacraft_doc::Sheet, name: &str) -> f64 {
    sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

#[test]
fn a_new_connector_whose_route_is_a_curve_is_written_as_a_path_and_its_own_rows_come_back() {
    let doc = curved();
    let (back, bytes, _) = round(&doc);
    let xml = content(&bytes);
    let at = xml.find("<draw:connector ").expect("a connector");
    let tag = &xml[at..xml[at..].find('>').map(|n| at + n).unwrap()];
    let d = tag.split("svg:d=\"").nth(1).and_then(|r| r.split('"').next()).expect("the route is a path");
    assert!(d.contains('c'), "a curve is written as cubics: {d}");
    // The rows the session has come back (tier 2), whatever the path says.
    let was: &Shape = doc.pages.get(0).unwrap().shapes.get(2).unwrap();
    let now: &Shape = back.pages.get(0).unwrap().shapes.get(2).unwrap();
    let rows = |s: &Shape| {
        s.sheet
            .sections
            .iter()
            .find(|g| g.name.as_str() == "Geometry" && g.ix == Some(0))
            .map(|g| g.rows.iter().map(|r| r.row_type.clone()).collect::<Vec<_>>())
    };
    assert_eq!(rows(was), rows(now));
    assert!((number(was, "EndX") - number(now, "EndX")).abs() < 1e-3);
}

/// The path (`svg:d`) of the connector of `xml`.
fn path_of(xml: &str) -> String {
    let tag = xml.split("<draw:connector ").nth(1).and_then(|r| r.split('>').next()).expect("a connector");
    tag.split("svg:d=\"").nth(1).and_then(|r| r.split('"').next()).expect("a path").to_owned()
}

/// The `NURBSTo` of the third shape of the first page: the model's own row is a quadratic (`NURBS(1,2,`), a read of a path makes a cubic (`NURBS(1,3,`).
fn curve_of(doc: &Document) -> String {
    let shape = doc.pages.get(0).unwrap().shapes.get(2).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").expect("an outline");
    let row = section.rows.iter().find(|r| r.row_type.as_deref() == Some("NURBSTo")).expect("a curve");
    let cell = row.cells.get("E").expect("the control points");
    cell.formula.text().or_else(|| cell.value.as_ref().map(Value::text)).unwrap_or_default().to_owned()
}

/// `d` with the two control points of its curve a centimetre higher: another way between the same two ends, as another program that routes the connector anew writes one.
fn bent(d: &str) -> String {
    let mut parts: Vec<String> = d.split_whitespace().map(str::to_owned).collect();
    let curve = parts.iter().position(|p| p == "c").expect("a cubic");
    for at in [curve + 2, curve + 4] {
        let y: i64 = parts[at].parse().expect("a number");
        parts[at] = (y - 1000).to_string();
    }
    parts.join(" ")
}

#[test]
fn a_curve_that_no_other_program_changed_comes_back_with_its_own_rows() {
    let (back, ..) = round(&curved());
    assert!(curve_of(&back).starts_with("NURBS(1,2,"), "{}", curve_of(&back));
}

#[test]
fn a_curve_that_another_program_routed_anew_is_read_with_the_path_of_the_file() {
    let written = write_with(&curved(), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let was = path_of(&content(&written.bytes));
    let now = bent(&was);
    let edited = crate::ext::tier3::edited(&written.bytes, |xml| xml.replacen(&format!("svg:d=\"{was}\""), &format!("svg:d=\"{now}\""), 1));
    assert_eq!(path_of(&content(&edited)), now);
    let (back, _) = read(&edited, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    assert!(curve_of(&back).starts_with("NURBS(1,3,"), "the curve of the path, not the one DiaCraft wrote: {}", curve_of(&back));
}

/// The curved connector of the file, routed anew to another end and saved into the file.
fn routed_anew() -> (Vec<u8>, diacraft_odg::Written) {
    let bytes = write_with(&curved(), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}")).bytes;
    let mut opened = crate::write::plan::write_core::open_bytes(bytes);
    let routed = curved_to((8.0, 7.5));
    let from = Arc::clone(&routed.pages.get(0).unwrap().shapes.get(2).unwrap().sheet);
    let shape = crate::write::plan::write_core::shape_mut(&mut opened.doc, 0, 3);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["EndX", "EndY", "Width", "PinX", "PinY", "LocPinX", "Angle"] {
        if let (Some(cell), Some(now)) = (from.cell(name), sheet.cells.get_mut(name)) {
            now.value.clone_from(&cell.value);
        }
    }
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    for section in from.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        sheet.sections.push(Arc::clone(section));
    }
    let original = diacraft_odg::OriginalPackage { bytes: &opened.bytes, index: &opened.index };
    let saved = write_with(&opened.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    (opened.bytes, saved)
}

/// A curved connector **of the file** that was routed anew, as one is when a shape it is glued to moves: the save into the file writes the new path beside the new end, as the save of a new
/// curved connector does. The old path beside the new end leaves the curve in the air, in DiaCraft for a file another program made and in every other program.
#[test]
fn a_curved_connector_of_the_file_that_was_routed_anew_is_written_with_its_new_path() {
    let (opened, saved) = routed_anew();
    let kept = saved.notes.iter().any(|n| matches!(n, diacraft_odg::SaveNote::RouteNotWritten { .. }));
    let after = path_of(&content(&saved.bytes));
    assert!(
        !kept && after != path_of(&content(&opened)),
        "the path of the new route, and no word that the file's own is kept: {:?} {after}",
        saved.notes
    );
}

#[test]
fn a_curve_that_dia_craft_routed_anew_comes_back_with_its_own_rows() {
    let (_, saved) = routed_anew();
    let (back, _) = read(&saved.bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    assert!(curve_of(&back).starts_with("NURBS(1,2,"), "{}", curve_of(&back));
}

/// Each `Connection` row of `shape`.
fn points_of(shape: &Shape) -> Vec<Point> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection")
        .flat_map(|s| s.rows.iter())
        .map(|r| {
            let mut cells: Vec<_> = r
                .cells
                .iter()
                .map(|(n, c)| (n.as_str().to_owned(), c.formula.text().map(str::to_owned), c.value.as_ref().and_then(Value::number)))
                .collect();
            cells.sort_by(|a, b| a.0.cmp(&b.0));
            (r.ix, cells)
        })
        .collect()
}

/// **The writer's half**: a new line's own `Connection` rows (by formula and by number, with a way out and a type) and a rectangle's `Angle` formula that comes to 0
/// ride in DiaCraft's data on the shapes' styles and come back as they were; the `draw:line` is still a line, with no glue point of its own for other programs.
#[test]
fn a_new_line_s_connection_rows_and_an_angle_formula_of_0_come_back_as_they_were() {
    let mut doc = blank(0);
    let mut line = crate::write::shapes::write_new::a_line(5);
    let c = |f: Option<&str>, v: &str| Cell::read(f, Some(v), None, None, &mut 1_000);
    let row = |ix: u32, cells: Vec<(&str, Cell)>| {
        let mut r = Row { ix: Some(ix), ..Row::default() };
        for (name, cell) in cells {
            r.cells.insert(CellName::new(name), cell);
        }
        Arc::new(r)
    };
    let mut section = Section::new("Connection", None);
    section.rows = vec![
        row(
            0,
            vec![("X", c(Some("Width*0.25"), "0.39")), ("Y", c(None, "0")), ("DirX", c(None, "0")), ("DirY", c(None, "1")), ("Type", c(None, "0"))],
        ),
        row(1, vec![("X", c(None, "1")), ("Y", c(None, "0")), ("DirX", c(None, "-1")), ("DirY", c(None, "0")), ("Type", c(None, "1"))]),
        row(2, vec![("X", c(Some("Width"), "1.57")), ("Y", c(Some("Height*0.5"), "0")), ("Type", c(None, "2"))]),
    ]
    .into();
    Arc::make_mut(&mut line.sheet).sections.push(Arc::new(section));
    let points = points_of(&line);
    push_shape(&mut doc, line);
    let angle = "ANGLETOPAR(0 deg,Sheet.5!EventXFMod,EventXFMod)";
    let mut turned = crate::write::shapes::write_new::rectangle(1, "Rectangle.1", (2.0, 3.0, 2.0, 2.0));
    Arc::make_mut(&mut turned.sheet).cells.insert(CellName::new("Angle"), c(Some(angle), "0"));
    push_shape(&mut doc, turned);
    let (back, bytes, _) = round(&doc);
    let xml = content(&bytes);
    assert!(xml.contains("<draw:line ") && !xml.contains("draw:glue-point "), "a line with no glue point of its own: {xml}");
    let page = back.pages.get(0).unwrap();
    let shape = |id: u32| page.shapes.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no shape {id}"));
    assert_eq!(points_of(shape(5)), points, "every row of the line comes back");
    let read = shape(1).sheet.cell("Angle").unwrap_or_else(|| panic!("the rectangle has no Angle"));
    assert_eq!(read.formula.text(), Some(angle), "the formula of the 0 angle comes back");
    assert_eq!(read.value.as_ref().and_then(Value::number), Some(0.0));
}
