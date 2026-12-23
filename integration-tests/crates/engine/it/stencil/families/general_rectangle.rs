//! The observed Rectangle (1, M7): its five connection points keep their numbers and places, snap by them and glue by them, after a resize
//! and after a save and a read in each format.

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use diacraft_engine::snap::{Query, SnapPage, SnapSettings, Subject, Target, Use, snap};
use serde_json::{Value, json};

use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// Where each point stands as shares of the box from the pin, by its number from 0: bottom, right, top, left, centre.
const PLACES: [(f64, f64); 5] = [(0.0, -0.5), (0.5, 0.0), (0.0, 0.5), (-0.5, 0.0), (0.0, 0.0)];
/// The size the resize gives, in inches.
const SIZE: (f64, f64) = (3.0, 2.0);
/// Where the resize puts the lower left corner, and so the pin.
const CORNER: (f64, f64) = (5.0, 4.0);
const PIN: (f64, f64) = (6.5, 5.0);
const MOVED: (f64, f64) = (0.5, 0.25);
/// The ends of the connectors that are not glued, one for each point.
const FREE: [(f64, f64); 5] = [(6.5, 1.0), (10.0, 5.0), (6.5, 7.5), (1.5, 5.0), (10.0, 7.5)];

/// The point of number `at` of a rectangle of [`SIZE`] whose pin is at `pin`.
fn place(at: usize, pin: (f64, f64)) -> (f64, f64) {
    (pin.0 + PLACES[at].0 * SIZE.0, pin.1 + PLACES[at].1 * SIZE.1)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// The five points are where the numbers say, and a point near each is pulled to the point of that number.
fn holds_its_points(s: &Session, id: u32, pin: (f64, f64), said: &str) {
    let doc = s.document().unwrap();
    let found = connection_points(doc, 1, id);
    assert_eq!(found.iter().map(|p| p.index).collect::<Vec<_>>(), [0, 1, 2, 3, 4], "{said}");
    for (at, point) in found.iter().enumerate() {
        assert!(near((point.x, point.y), place(at, pin)), "{said}: point {at} at ({}, {}), not {:?}", point.x, point.y, place(at, pin));
    }
    let page = SnapPage::read(doc, 1).unwrap();
    let settings = SnapSettings { snap: true, glue: true, snap_connection_points: true, ..SnapSettings::none() };
    for at in 0..PLACES.len() {
        let target = place(at, pin);
        let from = (target.0 + 0.03, target.1 + 0.02);
        let out = snap(doc, &page, &settings, &Query { subject: Subject::Point(from), using: Use::Place, moving: &[], own_points: &[], zoom: 96.0 });
        assert!(near(out.apply(from), target), "{said}: point {at}: {out:?}");
        let number = u32::try_from(at).unwrap();
        assert!(
            out.hits.iter().any(|h| (h.target, h.shape, h.point) == (Target::ConnectionPoint, Some(id), Some(number))),
            "{said}: point {at}: {out:?}"
        );
    }
}

/// Where the begin of the connector `id` is, in inches.
fn begin(s: &mut Session, id: u32) -> (f64, f64) {
    let mut read = |cell: &str| {
        let answer = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}));
        answer["value"].as_f64().unwrap_or_else(|| panic!("{answer}"))
    };
    (read("BeginX"), read("BeginY"))
}

#[test]
fn the_observed_rectangles_side_and_centre_points_keep_their_numbers_through_a_resize_a_save_and_a_move() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": CORNER.0, "y": CORNER.1, "width": SIZE.0, "height": SIZE.1}));
    holds_its_points(&s, id, PIN, "after the resize");
    let lines: Vec<u32> = (0..PLACES.len())
        .map(|at| id_of(&run(&mut s, "connector.add", json!({"from": {"id": id, "point": at}, "to": {"x": FREE[at].0, "y": FREE[at].1}}))))
        .collect();
    for ext in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("rectangle.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = opened(&path);
        holds_its_points(&again, id, PIN, ext);
        run(&mut again, "shape.move", json!({"ids": [id], "dx": MOVED.0, "dy": MOVED.1}));
        let pin = (PIN.0 + MOVED.0, PIN.1 + MOVED.1);
        holds_its_points(&again, id, pin, &format!("{ext}, moved"));
        for (at, line) in lines.iter().enumerate() {
            let got = begin(&mut again, *line);
            assert!(near(got, place(at, pin)), "{ext}: the connector glued to point {at} begins at {got:?}, not {:?}", place(at, pin));
        }
    }
}
