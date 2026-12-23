//! An edit of the outline of a shape in a drawing opened from an `.odg`, saved as an `.odg` again: the file holds the outline the session shows, or the save is refused in words that say what it
//! cannot write. The drawings are written by hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{Document, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// A circle written as one empty element, as another program writes a circle with no words.
const EMPTY_CIRCLE: &str = r#"<draw:circle draw:style-name="gr1" draw:name="c" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/>"#;

/// A page of `shapes` opened from the file `a.odg` of `dir`.
fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The shape called `name` of the first page, at the top level or in a group of it.
fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let page = doc.pages.get(0).unwrap();
    let members = page.shapes.iter().flat_map(|s| s.children.iter());
    page.shapes.iter().chain(members).find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The number the cell of a row of the first `Geometry` section holds, by the row's place (0 for the section's own cells).
fn geometry(shape: &Shape, row: usize, cell: &str) -> Option<f64> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0)))?;
    let cells = if row == 0 { &section.cells } else { &section.rows.get(row - 1)?.cells };
    cells.get(cell)?.value.as_ref()?.number()
}

/// The drawing read again from the file called `name`.
fn again(dir: &Dir, name: &str) -> Session {
    open_bytes_in(dir, "again.odg", &dir.read(name))
}

/// `file.save` of an edit: true when the file was written, false when the save was refused in the words of an edit it does not write.
fn saved_or_refused(s: &mut Session) -> bool {
    match s.execute("file.save", &json!({})) {
        Ok(_) => true,
        Err(e) => {
            let words = e.to_string();
            assert!(words.contains("saving does not yet write this change"), "{words}");
            false
        }
    }
}

/// The outline of a closed path whose last segment is a curve stays closed when one of its points moves: the shape read again is filled.
#[test]
fn a_closed_path_that_ends_in_a_curve_stays_closed_after_a_point_is_moved() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:path draw:style-name="gr1" draw:name="p" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm" svg:viewBox="0 0 1000 1000" svg:d="M 0 0 L 1000 0 C 1000 500 500 1000 0 0 Z"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "p");
    assert_ne!(geometry(shape(s.document().unwrap(), "p"), 0, "NoFill"), Some(1.0), "the path is filled as it is opened");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X2", "formula": "0.9" }));
    if saved_or_refused(&mut s) {
        let back = again(&dir, "a.odg");
        let read = shape(back.document().unwrap(), "p");
        assert_ne!(geometry(read, 0, "NoFill"), Some(1.0), "the path is filled when it is read again: {}", content_of(&dir.read("a.odg")));
    }
}

/// A flag of a polygon's or a polyline's outline that its form does not say (a polygon with no fill, an open line with one) is kept by a save or refused in words.
#[test]
fn a_fill_flag_set_on_a_polygon_or_a_polyline_is_kept_or_refused_in_words() {
    for (element, flag) in [("polygon", 1.0), ("polyline", 0.0)] {
        let dir = Dir::new();
        let mut s = opened(
            &dir,
            &format!(
                r#"<draw:{element} draw:style-name="gr1" draw:name="g" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm" svg:viewBox="0 0 1000 1000" draw:points="0,0 1000,0 500,1000"/>"#
            ),
        );
        let id = id_of(s.document().unwrap(), 0, "g");
        run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.NoFill", "formula": if flag == 1.0 { "TRUE" } else { "FALSE" } }));
        if saved_or_refused(&mut s) {
            let back = again(&dir, "a.odg");
            assert_eq!(geometry(shape(back.document().unwrap(), "g"), 0, "NoFill").unwrap_or(0.0), flag, "the fill flag of the {element} read again");
        }
    }
}

/// A formula put in a point of a polygon is kept by a save or refused in words: its value alone is another drawing once the shape's size changes.
#[test]
fn a_formula_in_a_point_of_a_polygon_is_kept_or_refused_in_words() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:polygon draw:style-name="gr1" draw:name="g" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm" svg:viewBox="0 0 1000 1000" draw:points="0,0 1000,0 500,1000"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "g");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X2", "formula": "0.5+0.4" }));
    if saved_or_refused(&mut s) {
        let back = again(&dir, "a.odg");
        let read = shape(back.document().unwrap(), "g");
        let section = read.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
        let cell = section.rows.get(1).unwrap().cells.get("X").unwrap();
        assert_eq!(cell.formula.text(), Some("0.5+0.4"), "the formula of the point read again");
    }
}

/// A drawn outline that was closed is written as a closed subpath, whatever its closing row's formula: a program that reads the outline alone joins its ends.
#[test]
fn a_drawn_outline_that_was_closed_is_written_with_its_closing_command() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    run(&mut s, "shape.draw", json!({ "page": 0, "tool": "freeform", "points": [[2, 1], [3, 3], [1, 2]] }));
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut s, "shape.close", json!({ "id": id }));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    let path = content.split("draw:enhanced-path=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap();
    assert!(path.contains(" Z"), "the outline of a closed shape is written open: {path}");
}

/// A circle of the file made wider than it is high is an ellipse of that size when the file is read again, or the save is refused in words.
#[test]
fn a_circle_stretched_to_an_ellipse_is_read_again_as_that_ellipse() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:circle draw:style-name="gr1" draw:name="c" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/>"#);
    let id = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    // The `A` cell of an `Ellipse` row is the right end of the curve, from the left of the frame.
    let right = geometry(shape(s.document().unwrap(), "c"), 1, "A").unwrap();
    assert!((right - 8.0 / 2.54).abs() < 1.0e-6, "the curve fills its frame in the session: {right}");
    if saved_or_refused(&mut s) {
        let read = geometry(shape(again(&dir, "a.odg").document().unwrap(), "c"), 1, "A").unwrap();
        assert!((read - right).abs() < 1.0e-6, "the right end of the curve read again: {read}, and {right} in the session");
    }
}

/// The begin and the end of each line with two ends, `BeginX`, `BeginY`, `EndX`, `EndY`: of the members of the groups of the first page when `members`, else of its own shapes.
fn ends(doc: &Document, members: bool) -> Vec<[f64; 4]> {
    let page = doc.pages.get(0).unwrap();
    let number = |shape: &Shape, cell| shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number());
    let of = |shape: &Shape| Some([number(shape, "BeginX")?, number(shape, "BeginY")?, number(shape, "EndX")?, number(shape, "EndY")?]);
    if members {
        page.shapes.iter().flat_map(|s| s.children.iter()).filter_map(|s| of(s)).collect()
    } else {
        page.shapes.iter().filter_map(|s| of(s)).collect()
    }
}

/// Whether the two lines of `ends` stand at the same places.
fn same_ends(a: &[[f64; 4]], b: &[[f64; 4]]) -> bool {
    a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(a, b)| (a - b).abs() < 1.0e-3)
}

/// A drawn curve put in a group of the file is a line with the same two ends still when the file is read again.
#[test]
fn a_drawn_curve_put_in_a_group_of_the_file_keeps_its_ends() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let ids = ["A", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.draw", json!({ "page": 0, "tool": "freeform", "points": [[1, 4], [3, 6], [4, 5]] }));
    let curve = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut s, "file.save", json!({}));
    run(&mut s, "shape.group", json!({ "ids": [ids[0], ids[1], curve] }));
    let grouped = ends(s.document().unwrap(), true);
    assert_eq!(grouped.len(), 1, "the curve has two ends in the session");
    run(&mut s, "file.save", json!({}));
    let read = ends(again(&dir, "a.odg").document().unwrap(), true);
    assert!(same_ends(&read, &grouped), "the ends read again are {read:?}, and {grouped:?} in the session");
}

/// A drawn curve taken out of a group of the file is a line with the same two ends still when the file is read again.
#[test]
fn a_drawn_curve_taken_out_of_a_group_of_the_file_keeps_its_ends() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let ids = ["A", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.draw", json!({ "page": 0, "tool": "freeform", "points": [[1, 4], [3, 6], [4, 5]] }));
    let curve = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut s, "file.save", json!({}));
    let group = run(&mut s, "shape.group", json!({ "ids": [ids[0], ids[1], curve] }))["id"].clone();
    run(&mut s, "file.save", json!({}));
    run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
    let loose = ends(s.document().unwrap(), false);
    assert_eq!(loose.len(), 1, "the curve has two ends in the session");
    run(&mut s, "file.save", json!({}));
    let read = ends(again(&dir, "a.odg").document().unwrap(), false);
    assert!(same_ends(&read, &loose), "the ends read again are {read:?}, and {loose:?} in the session");
}

/// A curve of a group of the file that is drawn heavier stands where it stood, in its group and when it is taken out of it.
#[test]
fn a_curve_of_a_group_of_the_file_drawn_heavier_keeps_its_ends() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let ids = ["A", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.draw", json!({ "page": 0, "tool": "freeform", "points": [[1, 4], [3, 6], [4, 5]] }));
    let drawn = ends(s.document().unwrap(), false);
    let curve = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut s, "file.save", json!({}));
    run(&mut s, "shape.group", json!({ "ids": [ids[0], ids[1], curve] }));
    run(&mut s, "file.save", json!({}));

    let mut s = again(&dir, "a.odg");
    let grouped = ends(s.document().unwrap(), true);
    assert_eq!(grouped.len(), 1, "the curve has two ends in its group when the file is read again");
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| !shape.children.is_empty()).unwrap();
    let (group, member) = (group.id, group.children.iter().find(|shape| shape.sheet.cell("BeginX").is_some()).unwrap().id);
    run(&mut s, "sheet.set_cell", json!({ "id": member, "cell": "LineWeight", "formula": "3 pt" }));
    run(&mut s, "file.save", json!({}));

    let mut s = again(&dir, "again.odg");
    let heavier = ends(s.document().unwrap(), true);
    assert!(same_ends(&heavier, &grouped), "the ends in the group are {heavier:?}, and {grouped:?} before the line was made heavier");
    run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
    run(&mut s, "file.save", json!({}));

    let loose = ends(again(&dir, "again.odg").document().unwrap(), false);
    assert!(same_ends(&loose, &drawn), "the ends out of the group are {loose:?}, and {drawn:?} as the curve was drawn");
}

/// A formula put in a point of a path is kept by a save or refused in words, as one of a polygon is.
#[test]
fn a_formula_in_a_point_of_a_path_is_kept_or_refused_in_words() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:path draw:style-name="gr1" draw:name="p" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm" svg:viewBox="0 0 1000 1000" svg:d="M 0 0 L 1000 0 L 500 1000 Z"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "p");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X2", "formula": "0.5+0.4" }));
    if saved_or_refused(&mut s) {
        let back = again(&dir, "a.odg");
        let read = shape(back.document().unwrap(), "p");
        let section = read.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
        let cell = section.rows.get(1).unwrap().cells.get("X").unwrap();
        assert_eq!(cell.formula.text(), Some("0.5+0.4"), "the formula of the point read again");
    }
}

/// A closed outline with no height is written as its path: the save says nothing of a rectangle in its place.
#[test]
fn a_closed_outline_of_no_height_is_saved_without_a_rectangle() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    run(&mut s, "shape.draw", json!({ "page": 0, "tool": "line", "points": [[1, 2], [3, 2]] }));
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut s, "shape.close", json!({ "id": id }));
    let saved = run(&mut s, "file.save", json!({}));
    let warnings = saved["warnings"].to_string();
    assert!(!warnings.contains("rectangle"), "{warnings}");
}

/// The width and the height of the shape called `name`.
fn size(shape: &Shape) -> (f64, f64) {
    let of = |name: &str| shape.sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
    (of("Width"), of("Height"))
}

/// Whether two sizes are one.
fn same(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// An arc of a circle made wider than it is high keeps that size when the file is read again, or the save is refused in words.
#[test]
fn an_arc_of_a_circle_stretched_keeps_its_size_when_it_is_read_again() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:circle draw:style-name="gr1" draw:name="c" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm" draw:kind="arc" draw:start-angle="0" draw:end-angle="90"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    let drawn = shape(s.document().unwrap(), "c").clone();
    if saved_or_refused(&mut s) {
        let back = again(&dir, "a.odg");
        let read = shape(back.document().unwrap(), "c");
        assert!(same(size(read), size(&drawn)), "read again {:?}, and {:?} in the session", size(read), size(&drawn));
        // The arc begins at the right of the frame: the `X` of its first row is a share of the width.
        let start = |shape: &Shape| geometry(shape, 1, "X").unwrap();
        assert!((start(read) - start(&drawn)).abs() < 1.0e-6, "the arc begins at {} when read, and {} in the session", start(read), start(&drawn));
    }
}

/// A circle of a file that was saved as a DiaCraft drawing and then stretched is written as an ellipse too.
#[test]
fn a_circle_stretched_after_a_native_visit_is_read_again_as_that_ellipse() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:circle draw:style-name="gr1" draw:name="c" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/>"#);
    run(&mut s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
    let mut native = Session::isolated();
    run(&mut native, "file.open", json!({ "path": dir.path("between.diacraft") }));
    let id = id_of(native.document().unwrap(), 0, "c");
    run(&mut native, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    let drawn = shape(native.document().unwrap(), "c").clone();
    run(&mut native, "file.save_as", json!({ "path": dir.path("after.odg") }));
    let back = open_bytes_in(&dir, "again.odg", &dir.read("after.odg"));
    let read = shape(back.document().unwrap(), "c");
    assert!(same(size(read), size(&drawn)), "read again {:?}, and {:?} in the session", size(read), size(&drawn));
    // The `A` cell of an `Ellipse` row is the right end of the curve, from the left of the frame.
    let right = |shape: &Shape| geometry(shape, 1, "A").unwrap();
    assert!((right(read) - right(&drawn)).abs() < 1.0e-6, "the curve ends at {} when read, and {} in the session", right(read), right(&drawn));
}

/// The place of each connection point of a shape, in the order of its rows.
fn points(shape: &Shape) -> Vec<(f64, f64)> {
    let Some(section) = shape.sheet.sections.iter().find(|x| x.name.as_str() == "Connection") else { return Vec::new() };
    let number = |row: &diacraft_doc::Row, cell| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    section.rows.iter().map(|row| (number(row, "X").unwrap_or(0.0), number(row, "Y").unwrap_or(0.0))).collect()
}

/// Adds a connection point a quarter of the way across and up the shape called `name`.
fn add_point(s: &mut Session, name: &str) {
    let id = id_of(s.document().unwrap(), 0, name);
    if !shape(s.document().unwrap(), name).sheet.sections.iter().any(|x| x.name.as_str() == "Connection") {
        run(s, "sheet.add_section", json!({ "id": id, "section": "Connections" }));
    }
    run(s, "sheet.add_row", json!({ "id": id, "section": "Connections" }));
    let row = points(shape(s.document().unwrap(), name)).len();
    for (cell, formula) in [("X", "Width*0.25"), ("Y", "Height*0.25")] {
        run(s, "sheet.set_cell", json!({ "id": id, "cell": format!("Connections.{cell}{row}"), "formula": formula }));
    }
}

/// Whether the shape called `name` has a connection point a quarter of the way across and up it.
fn has_point(doc: &Document, name: &str, size: (f64, f64)) -> bool {
    points(shape(doc, name)).iter().any(|p| (p.0 - size.0 / 4.0).abs() < 1.0e-3 && (p.1 - size.1 / 4.0).abs() < 1.0e-3)
}

/// The element of an empty circle that is stretched and given a title in one save is opened and closed under one name.
#[test]
fn an_empty_circle_stretched_and_given_a_title_is_read_again_with_both() {
    let dir = Dir::new();
    let mut s = opened(&dir, EMPTY_CIRCLE);
    let id = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump" }));
    let wide = size(shape(s.document().unwrap(), "c"));
    run(&mut s, "file.save", json!({}));
    let back = again(&dir, "a.odg");
    assert!(same(size(shape(back.document().unwrap(), "c")), wide), "the frame read again is {:?}", size(shape(back.document().unwrap(), "c")));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("<svg:title>Pump</svg:title></draw:ellipse>"), "{content}");
}

/// The same for a new connection point, which is put into the element as a child too.
#[test]
fn an_empty_circle_stretched_and_given_a_connection_point_is_read_again_with_both() {
    let dir = Dir::new();
    let mut s = opened(&dir, EMPTY_CIRCLE);
    let id = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    add_point(&mut s, "c");
    let wide = size(shape(s.document().unwrap(), "c"));
    run(&mut s, "file.save", json!({}));
    let back = again(&dir, "a.odg");
    assert!(same(size(shape(back.document().unwrap(), "c")), wide), "the frame read again is {:?}", size(shape(back.document().unwrap(), "c")));
    assert!(
        has_point(back.document().unwrap(), "c", wide),
        "{:?} in {}",
        points(shape(back.document().unwrap(), "c")),
        content_of(&dir.read("a.odg"))
    );
}

/// An empty element is opened once for everything a save puts into it: a title and a connection point together are both written.
#[test]
fn a_shape_written_empty_is_given_a_title_and_a_connection_point_in_one_save() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:rect draw:style-name="gr1" draw:name="r" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="4cm"/>"#);
    let id = id_of(s.document().unwrap(), 0, "r");
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump", "description": "Feeds the tank" }));
    add_point(&mut s, "r");
    let framed = size(shape(s.document().unwrap(), "r"));
    run(&mut s, "file.save", json!({}));
    let back = again(&dir, "a.odg");
    assert!(has_point(back.document().unwrap(), "r", framed), "{:?}", points(shape(back.document().unwrap(), "r")));
    let content = content_of(&dir.read("a.odg"));
    let (title, desc, point) = (content.find("<svg:title>Pump<"), content.find("<svg:desc>Feeds the tank<"), content.find("<draw:glue-point "));
    assert!(title.is_some() && title < desc && desc < point, "the title, the description and the point, in the schema's order: {content}");
}
