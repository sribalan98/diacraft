//! Lines that come out of a turned group: the path of each runs between its ends, and the page looks as it did.
//!
//! The box of a dynamic connector is the differences of its ends and its `Angle` is a number; the box of a line of `connector.add` lies along the line;
//! a box callout is drawn from its begin by the differences of its ends.

use diacraft_doc::{CellAddr, Document, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use super::group::{assert_same_picture, at, end_on_page, group, parent_to_page, pose, render};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

/// How near a path is to its ends, in inches.
const NEAR: f64 = 1.0e-6;

/// The kinds of lines: a master, or none for a line of `connector.add`; and the section of its path that ends at the end.
const LINES: [(Option<&str>, u32); 5] = [
    (Some("connectors.dynamic-connector"), 0),
    (Some("gane-sarson.data-flow"), 0),
    (Some("uml-class.association"), 0),
    (Some("annotations.box-callout"), 1),
    (None, 0),
];

/// The turns of the group, and of the group round it.
const TURNS: [(f64, Option<f64>); 4] = [(30.0, None), (90.0, None), (180.0, None), (30.0, Some(90.0))];

type P = (f64, f64);

fn apart(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The first and the last point of section `section` of the path of shape `id`, on the page.
fn run_of(d: &Document, id: u32, section: u32) -> (P, P) {
    let place = at(d, id);
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(place.clone()), &SectionKey::new("Geometry", Some(section))).unwrap();
    let own = pose(d, &place);
    let points: Vec<P> = rows
        .iter()
        .map(|row| {
            let value = |name: &str| {
                let found = row.cells.iter().find(|(n, _)| n.as_str() == name);
                found.and_then(|(_, f)| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
            };
            parent_to_page(d, id, own.up((value("X"), value("Y"))))
        })
        .collect();
    (points[0], points[points.len() - 1])
}

/// How far the path of the line is off its ends, the greater of the two. The leader of a callout starts at the side of the box, whose middle is the begin.
fn off_its_ends(d: &Document, id: u32, section: u32) -> f64 {
    let (first, last) = run_of(d, id, section);
    let first = if section == 0 { first } else { parent_to_page(d, id, pose(d, &at(d, id)).pin) };
    apart(first, end_on_page(d, id, "Begin")).max(apart(last, end_on_page(d, id, "End")))
}

/// A rectangle and a line of the kind, with its ends at (5, 3) and (7, 6.5), in a group: → the line and the group.
fn line_in_a_group(s: &mut Session, master: Option<&str>) -> (u32, u32) {
    let shape = drop_shape(s, "rectangle", 2.0, 2.0);
    let line = match master {
        Some(master) => drop_shape(s, master, 6.0, 4.5),
        None => id_of(&run(s, "connector.add", json!({"from": {"x": 5.0, "y": 3.0}, "to": {"x": 7.0, "y": 6.5}}))),
    };
    (line, group(s, &[shape, line]))
}

/// A line in a group turned by `by`, and when `outer` is given in a group of that group turned by it: → the line, and the groups from the outermost.
fn turned(s: &mut Session, master: Option<&str>, by: f64, outer: Option<f64>) -> (u32, Vec<u32>) {
    let (line, inner) = line_in_a_group(s, master);
    run(s, "shape.rotate", json!({"ids": [inner], "by": by}));
    let Some(outer) = outer else { return (line, vec![inner]) };
    let other = drop_shape(s, "ellipse", 9.0, 2.0);
    let group = group(s, &[inner, other]);
    run(s, "shape.rotate", json!({"ids": [group], "by": outer}));
    (line, vec![group, inner])
}

#[test]
fn a_line_runs_between_its_ends_and_draws_where_it_did_when_its_turned_groups_are_taken_apart() {
    for (master, section) in LINES {
        for (by, outer) in TURNS {
            let what = format!("{master:?} turned {by} {outer:?}");
            let mut s = blank_session();
            let (line, groups) = turned(&mut s, master, by, outer);
            assert!(off_its_ends(doc(&s), line, section) < NEAR, "{what}: the fixture");
            let ends = ["Begin", "End"].map(|end| end_on_page(doc(&s), line, end));
            let picture = render(&s);
            for group in groups {
                let before = snapshot(&s);
                run(&mut s, "shape.ungroup", json!({"ids": [group]}));
                let off = off_its_ends(doc(&s), line, section);
                assert!(off < NEAR, "{what}: the path is {off} inches off the ends");
                let now = ["Begin", "End"].map(|end| end_on_page(doc(&s), line, end));
                assert!(apart(ends[0], now[0]).max(apart(ends[1], now[1])) < NEAR, "{what}: the ends");
                assert_eq!(check_session(&s), Ok(()));
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(s.document().cloned(), before.document, "{what}: undone");
                run(&mut s, "edit.redo", json!({}));
            }
            // The box of a callout is level whatever its group was, as its words are.
            if section == 0 {
                assert_same_picture(&s, &picture, &what);
            }
        }
    }
}

#[test]
fn a_line_removed_from_a_turned_group_and_a_copy_of_it_alone_run_between_their_ends() {
    for (master, section) in LINES {
        for (by, outer) in TURNS {
            let what = format!("{master:?} turned {by} {outer:?}");
            let mut s = blank_session();
            let (line, _) = turned(&mut s, master, by, outer);
            let length = apart(end_on_page(doc(&s), line, "Begin"), end_on_page(doc(&s), line, "End"));
            run(&mut s, "edit.copy", json!({"ids": [line]}));
            let copy = u32::try_from(run(&mut s, "edit.paste", json!({}))["ids"][0].as_u64().unwrap()).unwrap();
            for (which, id) in [("the copy", copy), ("the line", line)] {
                if id == line {
                    run(&mut s, "shape.remove_from_group", json!({"ids": [line]}));
                }
                let off = off_its_ends(doc(&s), id, section);
                assert!(off < NEAR, "{what}: the path of {which} is {off} inches off the ends");
                let now = apart(end_on_page(doc(&s), id, "Begin"), end_on_page(doc(&s), id, "End"));
                assert!((now - length).abs() < NEAR, "{what}: {which} is as long as it was");
            }
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

#[test]
fn the_words_of_a_connector_stay_where_they_are_on_the_page_when_its_turned_group_is_taken_apart() {
    for by in [30.0, 90.0] {
        let mut s = blank_session();
        let (line, group) = line_in_a_group(&mut s, Some("connectors.dynamic-connector"));
        run(&mut s, "shape.set_text", json!({"id": line, "text": "words"}));
        run(&mut s, "shape.rotate", json!({"ids": [group], "by": by}));
        let lies = |d: &Document| {
            let own = pose(d, &at(d, line));
            let place = parent_to_page(d, line, own.up((num(d, line, "TxtPinX"), num(d, line, "TxtPinY"))));
            let groups: f64 = if at(d, line).path.len() > 1 { num(d, group, "Angle") } else { 0.0 };
            (place, groups + own.angle + num(d, line, "TxtAngle"))
        };
        let (place, angle) = lies(doc(&s));
        run(&mut s, "shape.ungroup", json!({"ids": [group]}));
        let (now, turned) = lies(doc(&s));
        assert!(apart(place, now) < NEAR, "turned {by}: the words were at {place:?} and are at {now:?}");
        assert!((angle - turned).abs() < NEAR, "turned {by}: the words lay at {angle} and lie at {turned}");
    }
}

#[test]
fn a_connector_keeps_the_formulas_of_its_box_and_its_angle_when_its_turned_group_is_taken_apart() {
    let mut s = blank_session();
    let (line, group) = line_in_a_group(&mut s, Some("connectors.dynamic-connector"));
    run(&mut s, "shape.rotate", json!({"ids": [group], "by": 90.0}));
    let formula = |s: &Session, name: &str| {
        let d = doc(s);
        let found = Resolver::new(d).resolve(&SheetRef::Shape(at(d, line)), &CellAddr::direct(name)).and_then(|f| f.formula.cell.cloned());
        found.and_then(|cell| cell.formula.text().map(str::to_owned))
    };
    let names = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"];
    let before = names.map(|name| formula(&s, name));
    assert!(before.iter().all(Option::is_some), "the fixture: {before:?}");
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    assert_eq!(names.map(|name| formula(&s, name)), before);
    let d = doc(&s);
    assert!(num(d, line, "Angle").abs() < NEAR);
    let across = num(d, line, "EndX") - num(d, line, "BeginX");
    assert!((num(d, line, "Width") - across).abs() < NEAR && (num(d, line, "LocPinX") - across / 2.0).abs() < NEAR);
}
