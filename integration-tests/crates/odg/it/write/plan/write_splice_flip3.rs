//! **The outlines and flips a save into the file still left out** (the table of rows): an ellipse whose axes are turned, a line with no end beside other rows of its section, and the
//! fingerprint of the rows carried beside a path that holds such a line.
//!
//! **What is asserted is the standard markup** and DiaCraft's reading of it. `ODGSPLICEFLIP_OUT` names a folder into which the files are written, for a look by LibreOffice (headless).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Value};
use diacraft_odg::{Limits, SaveNote, WriteOptions, read, write_with};

use crate::ext::carry::repack;
use crate::write::plan::write_core::{Open, num_of, open, part, shape_mut};
use crate::write::plan::write_splice_flip::{drawing, id_of, keep_for_a_look, put, saved, shape_named};
use crate::write::plan::write_splice_flip2::{PLAIN_TRIANGLE, content, cubic_points, path_of, row, with_rows};

// ---- an ellipse whose axes are turned -------------------------------------------------------------------------------------------------------------------------

const CENTRE: (f64, f64) = (1.0, 0.5);
/// The first point (`A`, `B`) and the second (`C`, `D`) of an ellipse about [`CENTRE`] whose half-axes are at right angles and turned.
const FIRST: (f64, f64) = (1.6, 0.8);
const SECOND: (f64, f64) = (0.85, 0.8);

/// The model's outline as (section, row type).
fn rows_of(shape: &Shape) -> Vec<(u32, String)> {
    let sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    sections.flat_map(|s| s.rows.iter().map(|r| (s.ix.unwrap_or(0), r.row_type.as_deref().unwrap_or("").to_owned()))).collect()
}

/// The session of [`PLAIN_TRIANGLE`] with its outline replaced by one section of `rows`.
fn session(rows: Vec<Arc<Row>>) -> (Open, Document) {
    let o = open(&drawing(PLAIN_TRIANGLE));
    let id = id_of(&o, "N");
    let mut doc = o.doc.clone();
    with_rows(&mut doc, id, rows);
    (o, doc)
}

/// The session saved as a drawing of its own (the model writer): its content and its notes, the outline read back with the same rows.
#[track_caller]
fn saved_as_new(doc: &Document, what: &str) -> String {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(!written.notes.iter().any(|n| matches!(n, SaveNote::OutlineApproximated { .. })), "{what}: {:?}", written.notes);
    keep_for_a_look(&format!("n_{what}.odg"), &written.bytes);
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what} did not read: {e}"));
    assert_eq!(rows_of(shape_named(&back, "N")), rows_of(shape_named(doc, "N")), "{what}: the rows come back");
    part(&written.bytes, "content.xml")
}

/// A row whose coordinates are shares of the frame of [`PLAIN_TRIANGLE`] (2 in by 1 in), each with its formula as DiaCraft's own shapes have them: `cells` in inches.
fn shares(kind: &str, ix: u32, cells: &[(&str, f64)]) -> Arc<Row> {
    let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
    for (name, value) in cells {
        let (axis, size) = if matches!(*name, "X" | "A" | "C") { ("Width", 2.0) } else { ("Height", 1.0) };
        let number = Value::from_number(*value).unwrap();
        let share = value / size;
        let cell = if share == 0.0 {
            Cell::constant(number)
        } else if share == 1.0 {
            Cell::with_formula(axis, Some(number))
        } else {
            Cell::with_formula(&format!("{axis}*{share}"), Some(number))
        };
        r.cells.insert(CellName::new(name), cell);
    }
    Arc::new(r)
}

fn turned_ellipse() -> Vec<Arc<Row>> {
    vec![row("Ellipse", 1, &[("X", CENTRE.0), ("Y", CENTRE.1), ("A", FIRST.0), ("B", FIRST.1), ("C", SECOND.0), ("D", SECOND.1)], None)]
}

/// Whether the path is the ellipse of [`turned_ellipse`]: four cubics a quarter turn, from the first point towards the second, closed, within 1E-4 of the frame's diagonal.
#[track_caller]
fn assert_turned_ellipse(path: &str) {
    assert!(path.starts_with("M ") && path.ends_with(" Z N"), "{path}");
    assert_eq!(path.matches(" C ").count(), 16, "{path}");
    let drawn = cubic_points(path.trim_end_matches(" Z N"));
    let (u, v) = ((FIRST.0 - CENTRE.0, FIRST.1 - CENTRE.1), (SECOND.0 - CENTRE.0, SECOND.1 - CENTRE.1));
    let det = u.0 * v.1 - u.1 * v.0;
    for p in &drawn {
        let d = (p.0 - CENTRE.0, p.1 - CENTRE.1);
        let (a, b) = ((d.0 * v.1 - d.1 * v.0) / det, (u.0 * d.1 - u.1 * d.0) / det);
        assert!((a.hypot(b) - 1.0).abs() < 1e-4, "{p:?} is {} of the way out: {path}", a.hypot(b));
    }
    let close = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1) < 1e-6;
    assert!(close(drawn[0], FIRST), "it starts at the first point: {:?}", drawn[0]);
    // Each cubic gives 2000 points after the start: a quarter turn on is the second point.
    assert!(close(drawn[4 * 2000], SECOND), "a quarter turn on: {:?}", drawn[4 * 2000]);
}

#[test]
fn a_geometry_edit_writes_an_ellipse_with_turned_axes_as_cubics() {
    for flipped in [false, true] {
        let (o, mut doc) = session(turned_ellipse());
        if flipped {
            put(&mut doc, id_of(&o, "N"), "FlipX", 1.0);
        }
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("t_ellipse_{flipped}.odg"), &written.bytes);
        assert_turned_ellipse(&path_of(&content(&written.bytes), "N"));
        let (session, read) = (shape_named(&doc, "N"), shape_named(&back.doc, "N"));
        assert_eq!(rows_of(read), rows_of(session), "the row is carried");
        let cell = |s: &Shape, name: &str| {
            s.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").and_then(|x| x.rows.first()).and_then(|r| r.cells.get(name)).cloned()
        };
        for name in ["X", "Y", "A", "B", "C", "D"] {
            assert_eq!(cell(read, name), cell(session, name), "{name}");
        }
        assert_eq!(num_of(read, "FlipX"), if flipped { 1.0 } else { 0.0 });
    }
}

#[test]
fn a_new_drawing_writes_an_ellipse_with_turned_axes_as_cubics() {
    let cells = [("X", CENTRE.0), ("Y", CENTRE.1), ("A", FIRST.0), ("B", FIRST.1), ("C", SECOND.0), ("D", SECOND.1)];
    let (_, doc) = session(vec![shares("Ellipse", 1, &cells)]);
    let text = saved_as_new(&doc, "ellipse");
    assert_turned_ellipse(&path_of(&text, "N"));
}

#[test]
fn an_ellipse_whose_first_point_is_on_the_upright_axis_has_its_axes_along_x_and_y_and_is_u() {
    let rows = vec![row("Ellipse", 1, &[("X", 1.0), ("Y", 0.5), ("A", 1.0), ("B", 0.75), ("C", 2.0), ("D", 0.5)], None)];
    let (o, doc) = session(rows);
    let (written, back) = saved(&o, &doc);
    assert_eq!(path_of(&content(&written.bytes), "N"), "U 10800 10800 10800 5400 0 360 N");
    assert_eq!(rows_of(shape_named(&back.doc, "N")), rows_of(shape_named(&doc, "N")));
}

// ---- a line with no end beside other rows ---------------------------------------------------------------------------------------------------------------------

/// The page of [`Drawing::a4`](crate::drawing::Drawing) is 21 cm wide, and the frame of [`PLAIN_TRIANGLE`] starts 1 in from its left and is 2 in wide: the view x of the page's edges.
fn page_edges() -> (f64, f64) {
    (-1.0 / 2.0 * 21600.0, (21.0 / 2.54 - 1.0) / 2.0 * 21600.0)
}

/// A closed triangle, a level line with no end through the middle of the frame, and an open run after it.
fn beside() -> Vec<Arc<Row>> {
    let at = |kind: &str, ix: u32, x: f64, y: f64| row(kind, ix, &[("X", x), ("Y", y)], None);
    vec![
        at("MoveTo", 1, 0.0, 0.0),
        at("LineTo", 2, 2.0, 0.0),
        at("LineTo", 3, 2.0, 1.0),
        at("LineTo", 4, 0.0, 0.0),
        row("InfiniteLine", 5, &[("X", 0.0), ("Y", 0.5), ("A", 1.0), ("B", 0.5)], None),
        // (No pen after the line: the canvas draws nothing for this row.)
        at("LineTo", 6, 0.5, 0.75),
        at("MoveTo", 7, 0.5, 0.25),
        at("LineTo", 8, 1.5, 0.25),
        at("LineTo", 9, 1.5, 0.75),
    ]
}

#[track_caller]
fn assert_beside(path: &str) {
    let sets: Vec<&str> = path.split(" N").map(str::trim).filter(|s| !s.is_empty()).collect();
    assert_eq!(sets.len(), 2, "{path}");
    assert_eq!(sets[0], "M 0 21600 L 21600 21600 21600 0 0 21600 Z M 5400 16200 L 16200 16200 16200 5400", "the rows that fill and stroke: {path}");
    let line: Vec<&str> = sets[1].strip_suffix(" F").unwrap_or_else(|| panic!("the line is not filled: {path}")).split_whitespace().collect();
    assert_eq!((line.len(), line[0], line[3]), (6, "M", "L"), "{path}");
    let n = |i: usize| line[i].parse::<f64>().unwrap();
    let (left, right) = page_edges();
    let (a, b) = (n(1).min(n(4)), n(1).max(n(4)));
    assert!((a - left).abs() < 1.0 && (b - right).abs() < 1.0, "from edge to edge of the page, {left} to {right}: {path}");
    assert!((n(2) - 10800.0).abs() < 1e-6 && (n(5) - 10800.0).abs() < 1e-6, "{path}");
}

#[test]
fn a_geometry_edit_writes_a_line_with_no_end_beside_other_rows_cut_at_the_page() {
    let (o, doc) = session(beside());
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("t_beside.odg", &written.bytes);
    assert_beside(&path_of(&content(&written.bytes), "N"));
    assert_eq!(rows_of(shape_named(&back.doc, "N")), rows_of(shape_named(&doc, "N")), "the rows are carried");

    // A line with no end first, and a run after it.
    let rows = vec![
        row("InfiniteLine", 1, &[("X", 0.0), ("Y", 0.5), ("A", 1.0), ("B", 0.5)], None),
        row("MoveTo", 2, &[("X", 0.0), ("Y", 0.0)], None),
        row("LineTo", 3, &[("X", 2.0), ("Y", 1.0)], None),
    ];
    let (o, doc) = session(rows);
    let (written, back) = saved(&o, &doc);
    let path = path_of(&content(&written.bytes), "N");
    assert!(path.starts_with("M 0 21600 L 21600 0 N M ") && path.ends_with(" F N"), "{path}");
    assert_eq!(rows_of(shape_named(&back.doc, "N")), rows_of(shape_named(&doc, "N")));
}

#[test]
fn a_new_drawing_writes_a_line_with_no_end_beside_other_rows_cut_at_the_page() {
    let rows = beside().into_iter().map(|r| {
        if r.row_type.as_deref() == Some("InfiniteLine") {
            return r;
        }
        let cells: Vec<(&str, f64)> = ["X", "Y"].iter().map(|n| (*n, r.cells.get(*n).and_then(|c| c.value.as_ref()?.number()).unwrap())).collect();
        shares(r.row_type.as_deref().unwrap(), r.ix.unwrap(), &cells)
    });
    let (_, doc) = session(rows.collect());
    let text = saved_as_new(&doc, "beside");
    assert_beside(&path_of(&text, "N"));
}

/// A later edit of a shape whose outline was saved as more subpaths than it has sections: the sections taken out for that save are not taken out of the new outline.
#[test]
fn a_later_edit_of_an_outline_that_was_split_reads_back_as_the_session_has_it() {
    let (o, doc) = session(beside());
    let (written, back) = saved(&o, &doc);
    let o = Open { bytes: written.bytes, doc: back.doc, index: back.index };
    let id = id_of(&o, "N");
    for (what, flipped) in [("plain rows", false), ("plain rows of a flipped shape", true)] {
        let mut doc = o.doc.clone();
        let shape = shape_mut(&mut doc, 0, id);
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|s| s.name.as_str() != "Geometry");
        for (ix, (x, y)) in [(2.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
            let mut section = Section::new("Geometry", Some(ix as u32));
            section.rows.push(shares("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)]));
            section.rows.push(shares("LineTo", 2, &[("X", x), ("Y", y)]));
            sheet.sections.push(Arc::new(section));
        }
        if flipped {
            put(&mut doc, id, "FlipY", 1.0);
        }
        let (_, back) = saved(&o, &doc);
        assert_eq!(rows_of(shape_named(&back.doc, "N")), rows_of(shape_named(&doc, "N")), "{what}");
    }
}

// ---- the fingerprint of the rows carried beside such a path ----------------------------------------------------------------------------------------------------

/// A turned elliptical arc, which no plain path says: its rows are carried beside the path.
fn turned_arc(bulge: f64) -> Vec<Arc<Row>> {
    vec![
        row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None),
        row("EllipticalArcTo", 2, &[("X", 2.0), ("Y", 0.0), ("A", 1.0), ("B", bulge), ("C", 0.4), ("D", 2.0)], None),
    ]
}

fn endless() -> Vec<Arc<Row>> {
    vec![row("InfiniteLine", 1, &[("X", 0.0), ("Y", 0.5), ("A", 1.0), ("B", 0.5)], None)]
}

/// The file `shape` is saved into with a turned arc for its outline, and read again: its shape carries DiaCraft's rows, so a later save knows what the file's outline is made of.
#[track_caller]
fn carrying(shape: &str) -> Open {
    let o = open(&drawing(shape));
    let mut doc = o.doc.clone();
    with_rows(&mut doc, id_of(&o, "N"), turned_arc(0.8));
    let (written, back) = saved(&o, &doc);
    Open { bytes: written.bytes, doc: back.doc, index: back.index }
}

/// **Another program changes the path of a file DiaCraft saved a geometry edit into**: the rows DiaCraft carries beside the old path are stale, and the new path is read.
#[track_caller]
fn assert_another_programs_path_wins(written: &[u8], what: &str) {
    const THEIRS: &str = "M 0 0 L 21600 0 21600 21600 Z N";
    let ours = path_of(&content(written), "N");
    let changed =
        repack(written, "content.xml", |text| text.replace(&format!("draw:enhanced-path=\"{ours}\""), &format!("draw:enhanced-path=\"{THEIRS}\"")));
    let (back, report) = read(&changed, &Limits::default()).unwrap_or_else(|e| panic!("{what} did not read: {e}"));
    let rows = rows_of(shape_named(&back, "N"));
    assert!(rows.iter().all(|(_, kind)| !matches!(kind.as_str(), "InfiniteLine" | "EllipticalArcTo")), "{what}: the old rows stand: {rows:?}");
    assert_eq!(rows.len(), 4, "{what}: the triangle of the new path: {rows:?} ({:?})", report.warnings);
}

/// A second edit of the outline of a shape that carries rows: the carried rows are stamped with the path this save writes, whatever the rows are and whatever view box the element keeps.
#[track_caller]
fn assert_a_second_edit_is_stamped(shape: &str, what: &str, rows: Vec<Arc<Row>>) {
    let o = carrying(shape);
    let mut doc = o.doc.clone();
    with_rows(&mut doc, id_of(&o, "N"), rows);
    let (written, back) = saved(&o, &doc);
    assert_eq!(rows_of(shape_named(&back.doc, "N")), rows_of(shape_named(&doc, "N")), "{what}: the rows come back");
    assert_another_programs_path_wins(&written.bytes, what);
}

#[test]
fn a_geometry_edit_that_writes_a_line_with_no_end_stamps_the_path_it_wrote_on_the_carried_rows() {
    // (The control: a path the writer has stamped before.)
    assert_a_second_edit_is_stamped(PLAIN_TRIANGLE, "another turned arc", turned_arc(0.6));
    assert_a_second_edit_is_stamped(PLAIN_TRIANGLE, "a line with no end", endless());
    assert_a_second_edit_is_stamped(PLAIN_TRIANGLE, "a line with no end beside other rows", beside());
}

/// The path of an element that keeps a view box of its own is written in that box, and it is that text the carried rows are stamped with.
#[test]
fn a_geometry_edit_in_a_view_box_of_the_elements_own_stamps_the_path_it_wrote() {
    let shape = PLAIN_TRIANGLE
        .replace("svg:viewBox=\"0 0 21600 21600\"", "svg:viewBox=\"0 0 100 100\"")
        .replace("M 0 21600 L 21600 21600 0 0 Z N", "M 0 100 L 100 100 0 0 Z N");
    assert_a_second_edit_is_stamped(&shape, "a turned arc", turned_arc(0.6));
    assert_a_second_edit_is_stamped(&shape, "a line with no end", endless());
}
