//! Connectors glued to connectors in an `.odg`: the glue is carried in DiaCraft's data with the place the end was written at, and the reader keeps it only while the markup puts
//! the end there. This holds for an end in a group and for a connector of the file. Each test reads the saved file again and then moves a shape the other connector is glued to: the end follows.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::json;

use crate::draw::shapes::edit::{drop_shape, id_of as made_id};
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, open_drawing};
use crate::{blank_session, run};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-4
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn named_in<'a>(shapes: impl Iterator<Item = &'a std::sync::Arc<Shape>>, name: &str) -> Option<u32> {
    for s in shapes {
        if s.name_u.as_deref() == Some(name) {
            return Some(s.id);
        }
        if let Some(id) = named_in(s.children.iter(), name) {
            return Some(id);
        }
    }
    None
}

/// The `ID` of the shape called `name` on the first page, in a group or not.
fn id_named(d: &Document, name: &str) -> u32 {
    named_in(d.pages.get(0).unwrap().shapes.iter(), name).unwrap_or_else(|| panic!("no shape {name}"))
}

/// What the end `which` of shape `id` is glued to: the shape and the part.
fn glue_of(d: &Document, id: u32, which: &str) -> Option<(u32, Option<u32>)> {
    d.pages
        .get(0)?
        .connects
        .iter()
        .find(|c| c.from_sheet == id && c.from_cell.as_deref().is_some_and(|f| f.starts_with(which)))
        .map(|c| (c.to_sheet, c.to_part))
}

/// The connection points of shape `id` on the first page, on the page.
fn points_of(d: &Document, id: u32) -> Vec<P> {
    let page = d.pages.get(0).unwrap().id;
    connection_points(d, page, id).into_iter().map(|p| (p.x, p.y)).collect()
}

/// Where the end `which` (`"Begin"` or `"End"`) of connector `id` is on the page: its route's first or last point, through the groups round it.
fn end_on_page(s: &Session, id: u32, which: &str) -> P {
    let d = s.document().unwrap();
    let page = d.pages.get(0).unwrap().id;
    let path = connector_path(d, page, id).unwrap_or_else(|| panic!("no path for shape {id}"));
    let end = if which == "Begin" { path.points.first() } else { path.points.last() };
    *end.unwrap_or_else(|| panic!("no end for shape {id}"))
}

/// The drawing: rectangles A, B and D, C1 from A to B (level), and C2 from D to a free place, its end then glued to C1 at (3, 6); `(session, a, c1, d, c2)`.
fn world() -> (Session, u32, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 6.0);
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let c1 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let c2 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.02}}));
    (s, a, c1, d, c2)
}

/// Saves `s` as a `.odg` in `dir` and opens the file in a new session.
fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    open_bytes_in(dir, &format!("again_{name}"), &dir.read(name))
}

/// The name of shape `id` on the first page.
fn name_of(d: &Document, id: u32) -> String {
    d.pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find(|s| s.id == id)
        .and_then(|s| s.name_u.as_deref())
        .unwrap_or_else(|| panic!("no name for {id}"))
        .to_owned()
}

/// Saves `back`, a drawing read from the file at `path`, into it and reads it once more: the end of `connector` is still glued to `target`, and follows it when the shape `target` begins at moves.
fn holds_after_a_second_save(back: &mut Session, path: &str, connector: &str, target: &str) {
    run(back, "file.save", json!({}));
    let mut third = Session::isolated();
    run(&mut third, "file.open", json!({ "path": path }));
    let doc = third.document().unwrap();
    let (c, t) = (id_named(doc, connector), id_named(doc, target));
    assert_eq!(glue_of(doc, c, "End"), Some((t, Some(100))), "the end is still glued after the second save");
    let mover = glue_of(doc, t, "Begin").expect("the other connector stays glued").0;
    run(&mut third, "shape.move", json!({"ids": [mover], "dx": 0.5, "dy": 0.0}));
    let (row, end) = (points_of(third.document().unwrap(), t)[0], end_on_page(&third, c, "End"));
    assert!(near_point(end, row), "the end follows the point to {row:?}, and is at {end:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ in a group, and in no group

/// A connector in a new group, whose end is glued to a connector outside it: the connector's ends are in the group's frame, and the place the glue is carried at is the page's, as the markup is.
#[test]
fn a_connector_in_a_new_group_keeps_its_end_glued_to_a_connector_when_the_file_is_read_again() {
    let (mut s, a, c1, d, c2) = world();
    run(&mut s, "shape.group", json!({"ids": [d, c2]}));
    let dir = Dir::new();
    let mut back = saved_and_opened(&mut s, &dir, "grouped.odg");
    let doc = back.document().unwrap();
    let (c1b, c2b) = (id_named(doc, &format!("Connector.{c1}")), id_named(doc, &format!("Connector.{c2}")));
    let a_back = glue_of(doc, c1b, "Begin").expect("C1 stays glued to A").0;
    assert_eq!(glue_of(doc, c2b, "End"), Some((c1b, Some(100))), "the end is glued to C1's added row again");
    assert_eq!(points_of(doc, c1b).len(), 1, "C1's added row came back");
    assert!(near_point(end_on_page(&back, c2b, "End"), (3.0, 6.0)), "{:?}", end_on_page(&back, c2b, "End"));
    // The shape the connector is glued to moves: the end follows, as it does in the drawing that was never saved (the control).
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 1.0}));
    let (row, want) = (points_of(s.document().unwrap(), c1)[0], end_on_page(&s, c2, "End"));
    assert!(!near_point(row, (3.0, 6.0)) && near_point(want, row), "the control: the end follows the row to {row:?}, and is at {want:?}");
    run(&mut back, "shape.move", json!({"ids": [a_back], "dx": 0.0, "dy": 1.0}));
    let end = end_on_page(&back, c2b, "End");
    assert!(near_point(end, want), "the end follows to {want:?} as in the drawing never saved, and is at {end:?}");
    holds_after_a_second_save(&mut back, &dir.path("again_grouped.odg"), &format!("Connector.{c2}"), &format!("Connector.{c1}"));
}

/// A connector glued to a connector, in no group: the file read again holds the glue with its formula, so that the end follows the other connector, and keeps it through another save.
#[test]
fn a_connector_glued_to_a_connector_follows_it_when_the_file_is_read_again() {
    let (mut s, _a, c1, _d, c2) = world();
    let dir = Dir::new();
    let mut back = saved_and_opened(&mut s, &dir, "flat.odg");
    let doc = back.document().unwrap();
    let (c1b, c2b) = (id_named(doc, &format!("Connector.{c1}")), id_named(doc, &format!("Connector.{c2}")));
    let a_back = glue_of(doc, c1b, "Begin").expect("C1 stays glued to A").0;
    assert_eq!(glue_of(doc, c2b, "End"), Some((c1b, Some(100))));
    run(&mut back, "shape.move", json!({"ids": [a_back], "dx": 0.0, "dy": 1.0}));
    let row = points_of(back.document().unwrap(), c1b)[0];
    assert!(!near_point(row, (3.0, 6.0)), "the point moved with C1: {row:?}");
    let end = end_on_page(&back, c2b, "End");
    assert!(near_point(end, row), "the end follows the point to {row:?}, and is at {end:?}");
    holds_after_a_second_save(&mut back, &dir.path("again_flat.odg"), &format!("Connector.{c2}"), &format!("Connector.{c1}"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a connector of the file

/// A rectangle called `name` with `xml:id` and `draw:id` `id`, `w` by `h` cm at (`x`, `y`) cm from the page's top left.
fn rectangle(name: &str, id: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:width="{w}cm" svg:height="{h}cm" svg:x="{x}cm" svg:y="{y}cm"><text:p/></draw:rect>"#
    )
}

/// The file: A, B and D, and a connector C from A's right side to B's left side.
fn file_with_a_connector() -> Drawing {
    let connector = r#"<draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="C" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3" svg:x1="7cm" svg:y1="11cm" svg:x2="8cm" svg:y2="15cm" svg:d="M 7000 11000 h 500 v 4000 h 500" svg:viewBox="0 0 1001 4001"><text:p/></draw:connector>"#;
    Drawing::new().page(&format!(
        "{}{}{}{connector}",
        rectangle("A", "a", (3.0, 10.0, 4.0, 2.0)),
        rectangle("B", "b", (8.0, 14.0, 3.0, 2.0)),
        rectangle("D", "d", (14.0, 10.0, 3.0, 2.0)),
    ))
}

/// A connector of the file whose end is glued to a connector the session made: the end is written free where it is drawn and its glue is carried in the file's data, as a new connector's is. Read
/// again the end is glued to the connector's added point, and it follows the connector when the shape that connector is glued to moves.
#[test]
fn a_connector_of_the_file_glued_to_a_new_connector_keeps_its_end_glued_when_the_file_is_read_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &file_with_a_connector());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let (c, d) = (id_named(s.document().unwrap(), "C"), id_named(s.document().unwrap(), "D"));
    // A new connector from D's left side to a free place, and C's end let go on its middle.
    let n = made_id(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": d, "point": 1}, "to": {"x": 4.0, "y": 2.0}})));
    let path = connector_path(s.document().unwrap(), page, n).unwrap().points;
    let (first, last) = (*path.first().unwrap(), *path.last().unwrap());
    let middle = ((first.0 + last.0) / 2.0, (first.1 + last.1) / 2.0);
    run(&mut s, "connector.reconnect", json!({"id": c, "end": "end", "target": {"id": n, "x": middle.0, "y": middle.1}}));
    let was = end_on_page(&s, c, "End");
    crate::io::formats::odgfile::odg_file::save_clean(&mut s);
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("a.odg") }));
    let doc = back.document().unwrap();
    let (c_back, d_back) = (id_named(doc, "C"), id_named(doc, "D"));
    let (target, part) = glue_of(doc, c_back, "End").expect("C's end is glued again");
    assert_eq!(part, Some(100), "to the point added on the connector");
    assert!(doc.pages.get(0).unwrap().shapes.iter().any(|s| s.id == target && s.sheet.cell("BeginX").is_some()), "the target is a connector");
    assert!(
        near_point(end_on_page(&back, c_back, "End"), was),
        "the end is where it was drawn: {:?} against {was:?}",
        end_on_page(&back, c_back, "End")
    );
    // The shape the new connector is glued to moves: the connector goes with it, and C's end follows the point.
    run(&mut back, "shape.move", json!({"ids": [d_back], "dx": 0.0, "dy": 1.0}));
    let doc = back.document().unwrap();
    let row = points_of(doc, target)[0];
    assert!(!near_point(row, was), "the point moved with the connector: {row:?}");
    let end = end_on_page(&back, c_back, "End");
    assert!(near_point(end, row), "the end follows the point to {row:?} and is at {end:?}");
    let target_name = name_of(back.document().unwrap(), target);
    holds_after_a_second_save(&mut back, &dir.path("a.odg"), "C", &target_name);
}
