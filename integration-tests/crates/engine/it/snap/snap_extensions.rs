//! The shape extension lines and the isometric angles: what a drawing tool's point is
//! pulled along out of the shapes the pointer came near.
//!
//! [`goes`] takes the pointer from place to place as the window does: the engine's `hover` says which segments and shapes it came near, and `snap.at` is asked with them.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::snap::{
    Extension, Hovered, Kind, Looked, MAX_HOVERED, OPTIONS, SnapPage, SnapSettings, Use, counts, hover, make_ready, reset_counts,
};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Map, Value, json};

use crate::snap::snap_reads::session_of;
use crate::{blank_session, check_session, run, snapshot};

const ZOOM: f64 = 96.0;

const CASES: [Case; 13] = [
    case("ext_alignment_box", square, (4.5, 5.2), (6.0, 5.55), (6.0, 5.5)),
    case("ext_centre_axes", square, (4.5, 5.2), (6.0, 5.05), (6.0, 5.0)),
    case("ext_tangents", circle, (4.7071, 5.7071), (4.05, 6.45), (4.0071, 6.4071)),
    case("ext_segment_ends", square, (4.5, 5.2), (4.56, 5.44), (4.5, 5.5)),
    case("ext_segment_midpoints", slope, (1.7, 1.7), (1.46, 1.55), (1.5, 1.5)),
    case("ext_linear", slope, (1.95, 1.9), (3.05, 2.95), (3.0, 3.0)),
    case("ext_curved", arc, (1.05, 2.8), (1.55, 4.45), (1.5858, 4.4142)),
    case("ext_perpendicular_end", slope, (1.95, 1.9), (1.5, 2.55), (1.475, 2.525)),
    case("ext_perpendicular_mid", slope, (1.95, 1.9), (0.5, 2.55), (0.475, 2.525)),
    case("ext_horizontal_end", slope, (1.95, 1.9), (3.5, 2.05), (3.5, 2.0)),
    case("ext_vertical_end", slope, (1.95, 1.9), (2.05, 3.5), (2.0, 3.5)),
    case("ext_ellipse_centres", circle, (4.7071, 5.7071), (4.05, 5.04), (4.0, 5.0)),
    case("ext_isometric", slope, (2.0, 2.0), (3.7, 3.05), (3.7297, 2.9986)),
];

// -------------------------------------------------------------------------------------------------------------------------- the thirteen kinds

/// One kind: the shape, where the pointer comes near it, where it goes to, and where it lands.
struct Case {
    option: &'static str,
    shape: fn(&mut Session) -> u64,
    by: P,
    to: P,
    lands: P,
}

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

type P = (f64, f64);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-extensions-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A session with every option under Snap to off but Shape extensions, the kinds `kinds` ticked and no other.
fn extending(kinds: &[&str]) -> Session {
    let mut s = blank_session();
    only(&mut s, kinds);
    s
}

/// Turns the options `on` and Snap to shape extensions on, and every other option off.
fn only(s: &mut Session, on: &[&str]) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue" | "snap_extensions") || on.contains(&o.name)))).collect();
    run(s, "snap.set", Value::Object(options));
}

fn draw(s: &mut Session, tool: &str, a: P, b: P) -> u64 {
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [a, b]}))["id"].as_u64().unwrap()
}

/// The square of V13: 1 inch, its middle at (4, 5).
fn square(s: &mut Session) -> u64 {
    draw(s, "rectangle", (3.5, 4.5), (4.5, 5.5))
}

/// The line of V14.
fn slope(s: &mut Session) -> u64 {
    draw(s, "line", (1.0, 1.0), (2.0, 2.0))
}

/// The circle of V15.
fn circle(s: &mut Session) -> u64 {
    draw(s, "ellipse", (3.0, 4.0), (5.0, 6.0))
}

/// What the pointer has come near once it has gone through `places`, and what the last look cost.
fn looked(doc: &Document, places: &[P]) -> (Hovered, Looked) {
    let (page, settings) = (SnapPage::read(doc, 1).unwrap(), SnapSettings::of(doc));
    places.iter().fold((Hovered::default(), Looked::default()), |(held, _), at| hover(doc, &page, &settings, held, *at, ZOOM, &[]))
}

fn words(hovered: &Hovered) -> Value {
    json!(hovered.list().map(|o| json!({"shape": o.shape, "x": o.at.0, "y": o.at.1})).collect::<Vec<_>>())
}

/// Takes the pointer through `places`. → the answer of `snap.at` for the last of them.
fn goes(s: &mut Session, places: &[P]) -> Value {
    let hovered = words(&looked(s.document().unwrap(), places).0);
    let (x, y) = *places.last().unwrap();
    run(s, "snap.at", json!({"page": 1, "x": x, "y": y, "zoom": ZOOM, "hovered": hovered}))
}

fn landed(answer: &Value) -> P {
    (answer["x"].as_f64().unwrap(), answer["y"].as_f64().unwrap())
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-4 && (a.1 - b.1).abs() < 1.0e-4
}

/// The options of the hits of an answer.
fn options(answer: &Value) -> Vec<&str> {
    answer["hits"].as_array().unwrap().iter().filter_map(|h| h["option"].as_str()).collect()
}

/// The extension marks of an answer that the place was pulled to (`hit`), or that only show: the option and the places drawn.
fn marks(answer: &Value, hit: bool) -> Vec<(&str, Vec<P>)> {
    let marks = answer["marks"].as_array().unwrap().iter().filter(|m| m["mark"] == "extension" && m["hit"] == hit);
    let points = |m: &Value| m["points"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect();
    marks.map(|m| (m["option"].as_str().unwrap(), points(m))).collect()
}

const fn case(option: &'static str, shape: fn(&mut Session) -> u64, by: P, to: P, lands: P) -> Case {
    Case { option, shape, by, to, lands }
}

/// A quarter of the circle of radius 2 about (3, 3), from (3, 1) to (1, 3).
fn arc(s: &mut Session) -> u64 {
    draw(s, "arc", (3.0, 1.0), (1.0, 3.0))
}

/// Each kind of extension line, ticked alone: the place lands on it, the answer names it in its hits and its marks, and with the kind off nothing pulls.
#[test]
fn each_kind_pulls_a_place_alone_and_not_with_its_option_off() {
    assert_eq!(CASES.map(|c| c.option), Extension::ALL.map(Extension::option), "every kind has a case");
    for Case { option, shape, by, to, lands } in CASES {
        let mut s = extending(&[option]);
        run(&mut s, "snap.set", json!({"isometric_angles": [30, 90]}));
        shape(&mut s);
        let answer = goes(&mut s, &[by, to]);
        assert!(near(landed(&answer), lands), "{option}: {answer}");
        assert_eq!(options(&answer), [option], "{answer}");
        let place = matches!(option, "ext_segment_ends" | "ext_segment_midpoints" | "ext_ellipse_centres");
        assert_eq!(answer["hits"][0]["target"], json!(if place { "extension_point" } else { "extension" }), "{option}");
        let hit = marks(&answer, true);
        let [(drawn, points)] = hit.as_slice() else { panic!("{option}: {answer}") };
        assert!(*drawn == option && near(*points.last().unwrap(), lands), "{option}: drawn to the place: {points:?}");
        for off in [json!({option: false}), json!({"snap_extensions": false}), json!({"snap": false})] {
            let before = run(&mut s, "snap.settings", json!({}));
            run(&mut s, "snap.set", off.clone());
            let answer = goes(&mut s, &[by, to]);
            assert!(landed(&answer) == to && answer["hits"] == json!([]) && answer["marks"] == json!([]), "{option}, {off}: {answer}");
            let back: Map<String, Value> = off.as_object().unwrap().keys().map(|k| (k.clone(), before[k].clone())).collect();
            run(&mut s, "snap.set", Value::Object(back));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A linear extension runs out of the nearer end alone, and an isometric line at 30 degrees is not the one at 150.
#[test]
fn a_linear_extension_runs_out_of_the_nearer_end_and_an_angle_has_no_mirror_side() {
    let mut s = extending(&["ext_linear"]);
    slope(&mut s);
    assert_eq!(goes(&mut s, &[(1.95, 1.9), (3.05, 2.95), (0.5, 0.55)])["hits"], json!([]));
    assert!(near(landed(&goes(&mut s, &[(1.05, 1.1), (0.5, 0.55)])), (0.525, 0.525)), "the other end, gone near");
    only(&mut s, &["ext_isometric"]);
    run(&mut s, "snap.set", json!({"isometric_angles": [30, 90]}));
    assert_eq!(goes(&mut s, &[(2.0, 2.0), (0.3, 3.05)])["hits"], json!([]));
    assert!(near(landed(&goes(&mut s, &[(2.0, 2.0), (2.06, 4.0)])), (2.0, 4.0)), "90 degrees is upright");
    assert_eq!(options(&goes(&mut s, &[(2.0, 2.0), (4.0, 2.05)])), [""; 0], "and no angle listed is level");
    run(&mut s, "snap.set", json!({"isometric_angles": []}));
    assert_eq!(goes(&mut s, &[(2.0, 2.0), (3.7, 3.05)])["hits"], json!([]), "an empty list gives no line");
}

/// The tangent goes along the curve with the pointer, and stays where it was once the pointer leaves along it, however near the curve it still is.
#[test]
fn a_tangent_slides_with_the_pointer_along_the_curve_and_stays_when_it_is_followed() {
    let mut s = extending(&["ext_tangents"]);
    circle(&mut s);
    let doc = s.document().unwrap();
    let at = |places: &[P]| looked(doc, places).0.list().map(|o| o.at).collect::<Vec<_>>();
    assert!(near(at(&[(4.7071, 5.7071), (4.0, 6.02)])[0], (4.0, 6.0)), "along the curve");
    // From the top of the circle along its level tangent: 0.1 inch off the circle at 0.4 inch along.
    let places: Vec<P> = (0..=10).map(|i| (4.0 + 0.04 * f64::from(i), 6.0)).collect();
    let held = at(&places);
    assert!(held.len() == 1 && (held[0].0 - 4.0).abs() <= 0.2 && near(at(&[(4.0, 6.0), (4.4, 6.0)])[0], (4.0, 6.0)), "{held:?}");
}

// ----------------------------------------------------------------------------------------------------------------------- which shapes are sources

/// The last three segments and shapes stay, the oldest gives way, and one whose line the pointer is on does not.
#[test]
#[expect(clippy::cast_precision_loss, reason = "a source index is small, exact in f64")]
fn the_last_three_sources_stay_and_the_one_followed_is_not_the_one_that_gives_way() {
    let mut s = extending(&["ext_linear"]);
    // Four level lines, one above the other, and a fifth on the way of the first.
    let ids: Vec<u64> = [1.0, 2.0, 3.0, 4.0].iter().map(|y| draw(&mut s, "line", (1.0, *y), (2.0, *y))).collect();
    let doc = s.document().unwrap();
    let held = |places: &[P]| looked(doc, places).0.list().map(|o| u64::from(o.shape)).collect::<Vec<_>>();
    let by = |i: usize| (1.9, i as f64 + 1.0);
    assert_eq!(MAX_HOVERED, 3);
    assert_eq!(held(&[by(0), by(1), by(2)]), [ids[2], ids[1], ids[0]], "the newest first");
    assert_eq!(held(&[by(0), by(1), by(2), by(3)]), [ids[3], ids[2], ids[1]], "the oldest gives way");
    assert_eq!(held(&[by(0), by(1), by(0)]), [ids[0], ids[1]], "gone near again it is the newest");
    assert_eq!(held(&[by(0), (8.0, 7.0)]), [ids[0]], "far from all of them it stays");
    // Going along the first line's extension past three others, which cross it.
    let mut s = extending(&["ext_linear"]);
    let first = draw(&mut s, "line", (1.0, 5.0), (2.0, 5.0));
    let across: Vec<u64> = [4.0, 6.0, 8.0].iter().map(|x| draw(&mut s, "line", (*x, 4.0), (*x, 6.5))).collect();
    let places: Vec<P> = (0..=32).map(|i| (1.9 + 0.2 * f64::from(i), 5.02)).collect();
    let held: Vec<u64> = looked(s.document().unwrap(), &places).0.list().map(|o| u64::from(o.shape)).collect();
    assert!(held.len() == 3 && held[0] == across[2] && held.contains(&first), "the line followed is held: {held:?}");
}

/// The shape with a `Geometry` section that runs through `points`, in its own inches.
fn path(shape: ShapeBuilder, points: &[P]) -> ShapeBuilder {
    points.iter().enumerate().fold(shape, |shape, (i, at)| {
        let key = diacraft_doc::RowKey::Ix(u32::try_from(i + 1).unwrap());
        let shape = shape.row_type("Geometry", Some(0), key.clone(), if i == 0 { "MoveTo" } else { "LineTo" });
        let shape = shape.row_cell("Geometry", Some(0), key.clone(), "X", &at.0.to_string());
        shape.row_cell("Geometry", Some(0), key, "Y", &at.1.to_string())
    })
}

/// Two sides of one shape are two sources, so that their extensions cross: the top of a triangle whose top is cut off.
#[test]
fn the_sides_of_one_shape_cross_past_its_outline() {
    // From (2, 2) to (6, 2), (5, 4), (3, 4): its slanted sides meet at (4, 6).
    let frame =
        ShapeBuilder::new(1).cell("PinX", "2").cell("PinY", "2").cell("Width", "4").cell("Height", "2").cell("LocPinX", "0").cell("LocPinY", "0");
    let cut = path(frame, &[(0.0, 0.0), (4.0, 0.0), (3.0, 2.0), (1.0, 2.0), (0.0, 0.0)]);
    let doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").shape(cut)).build();
    let mut s = session_of(doc);
    only(&mut s, &["ext_linear"]);
    let answer = goes(&mut s, &[(2.9, 3.7), (5.1, 3.7), (4.04, 5.95)]);
    assert!(near(landed(&answer), (4.0, 6.0)), "{answer}");
    assert_eq!(options(&answer), ["ext_linear", "ext_linear"]);
}

/// The box's lines come of a shape the pointer is in, far from its outline; the shape on top of several; and no box is the source with both kinds of line off.
#[test]
fn a_shape_the_pointer_is_in_gives_the_lines_of_its_box() {
    let mut s = extending(&["ext_centre_axes"]);
    let wide = draw(&mut s, "rectangle", (2.0, 1.0), (9.0, 7.0));
    let inner = draw(&mut s, "rectangle", (5.0, 3.0), (8.0, 6.0));
    let at = |s: &Session, places: &[P]| looked(s.document().unwrap(), places).0.list().map(|o| u64::from(o.shape)).collect::<Vec<_>>();
    assert_eq!(at(&s, &[(3.0, 2.0)]), [wide]);
    assert_eq!(at(&s, &[(3.0, 2.0), (6.0, 4.0)]), [inner, wide], "the one on top");
    assert_eq!(at(&s, &[(6.0, 4.0), (6.2, 4.1), (6.4, 4.2)]), [inner], "once, and the one under it is not asked");
    let answer = goes(&mut s, &[(3.0, 2.0), (6.0, 4.05)]);
    assert!(near(landed(&answer), (6.0, 4.0)), "the level middle of the wide one: {answer}");
    only(&mut s, &["ext_linear"]);
    assert!(at(&s, &[(3.0, 2.0)]).is_empty(), "a box with no line of its own is no source");
}

/// A connector, a shape on a layer that is hidden or lets nothing snap to it, one that draws no line and one that moves are never sources, and a source goes with its
/// shape.
#[test]
fn connectors_and_shapes_that_nothing_snaps_to_are_no_sources_and_a_source_goes_with_its_shape() {
    let mut s = extending(&["ext_linear", "ext_centre_axes"]);
    run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 1.0}, "to": {"x": 2.0, "y": 1.0}}));
    let id = draw(&mut s, "rectangle", (5.0, 5.0), (6.0, 6.0));
    let places = [(1.5, 1.02), (5.5, 5.95)];
    let held = |s: &Session| looked(s.document().unwrap(), &places).0.list().map(|o| u64::from(o.shape)).collect::<Vec<_>>();
    assert_eq!(held(&s), [id], "the shape and not the connector");
    run(&mut s, "layer.add", json!({"name": "Far"}));
    run(&mut s, "layer.assign", json!({"ids": [id], "layers": ["Far"]}));
    for (off, on) in [
        (json!({"layer": "Far", "snap": false}), json!({"layer": "Far", "snap": true})),
        (json!({"layer": "Far", "visible": false}), json!({"layer": "Far", "visible": true})),
    ] {
        run(&mut s, "layer.set", off.clone());
        assert!(held(&s).is_empty(), "{off}");
        run(&mut s, "layer.set", on);
        assert_eq!(held(&s), [id]);
    }
    let before = looked(s.document().unwrap(), &places).0;
    let again = |s: &Session, moving: &[u32]| {
        let doc = s.document().unwrap();
        hover(doc, &SnapPage::read(doc, 1).unwrap(), &SnapSettings::of(doc), before, (9.0, 1.0), ZOOM, moving).0
    };
    assert_eq!(again(&s, &[]), before, "far from it, it stays");
    assert!(again(&s, &[u32::try_from(id).unwrap()]).is_empty(), "a shape that moves offers nothing");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [id], "dx": 0.3, "dy": 0.3, "snap": false}));
    assert!(again(&s, &[]).is_empty(), "its side is not where the pointer was");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(again(&s, &[]), before);
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert!(again(&s, &[]).is_empty(), "gone with its shape");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "id": id, "cell": "LinePattern", "formula": "0"}]}));
    assert!(held(&s).is_empty(), "a shape that draws no line");
}

// ----------------------------------------------------------------------------------------------------------------------- the pull and what it crosses

/// The Extensions strength is how far a line pulls, in screen pixels at every zoom, and how near the pointer comes to a segment to make it a source.
#[test]
fn the_extensions_strength_says_how_far_a_line_pulls() {
    let mut s = extending(&["ext_centre_axes"]);
    square(&mut s);
    // 6 pixels off the axis.
    let hits = |s: &mut Session| goes(s, &[(4.5, 5.2), (6.0, 5.0625)])["hits"].as_array().unwrap().len();
    for (strength, want) in [(13, 1), (7, 1), (5, 0), (0, 0)] {
        run(&mut s, "snap.set", json!({"strength_extensions": strength}));
        assert_eq!(hits(&mut s), want, "{strength} pixels");
    }
    run(&mut s, "snap.set", json!({"strength_extensions": 13}));
    let doc = s.document().unwrap();
    let (page, settings) = (SnapPage::read(doc, 1).unwrap(), SnapSettings::of(doc));
    let source = |x: f64, zoom: f64| !hover(doc, &page, &settings, Hovered::default(), (x, 5.2), zoom, &[]).0.is_empty();
    assert!(source(4.6, 96.0) && !source(4.7, 96.0) && !source(4.6, 192.0) && source(4.7, 48.0));
}

/// Two lines that cross within reach pull the place to where they meet, and a line that crosses a guide or the outline of another shape to that place.
#[test]
fn a_place_goes_to_where_an_extension_line_crosses_another_a_guide_or_an_outline() {
    let mut s = extending(&["ext_centre_axes", "ext_linear"]);
    square(&mut s);
    slope(&mut s);
    let answer = goes(&mut s, &[(4.5, 5.2), (1.95, 1.9), (5.06, 5.03)]);
    assert!(near(landed(&answer), (5.0, 5.0)), "{answer}");
    assert_eq!(options(&answer), ["ext_centre_axes", "ext_linear"]);

    let mut s = extending(&["ext_linear", "guides"]);
    slope(&mut s);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.04}));
    let answer = goes(&mut s, &[(1.95, 1.9), (5.0, 5.03)]);
    assert!(near(landed(&answer), (5.04, 5.04)), "{answer}");

    let mut s = extending(&["ext_linear", "intersections"]);
    slope(&mut s);
    let other = draw(&mut s, "rectangle", (5.0, 4.2), (7.0, 6.0));
    let answer = goes(&mut s, &[(1.95, 1.9), (5.03, 4.97)]);
    assert!(
        near(landed(&answer), (5.0, 5.0)) && answer["hits"][0]["target"] == "intersection" && answer["hits"][0]["shape"] == json!(other),
        "{answer}"
    );
    run(&mut s, "snap.set", json!({"intersections": false}));
    let answer = goes(&mut s, &[(1.95, 1.9), (5.06, 5.01)]);
    assert!(near(landed(&answer), (5.035, 5.035)), "the line alone, with Shape intersections off: {answer}");
}

/// The grid and the ruler move the place along a level line and not off it, and have no part in a slanted one; a vertex and a connection point in reach win.
#[test]
fn the_grid_leaves_the_place_on_the_line_and_a_vertex_wins_over_it() {
    let mut s = extending(&["ext_linear", "grid", "ruler"]);
    let cell = |name: &str, formula: &str| json!({"page": 1, "cell": name, "formula": formula});
    let grid = [cell("XGridDensity", "0"), cell("YGridDensity", "0"), cell("XGridSpacing", "0.25 in"), cell("YGridSpacing", "0.25 in")];
    run(&mut s, "sheet.set_cells", json!({"writes": grid}));
    slope(&mut s);
    let answer = goes(&mut s, &[(1.95, 1.9), (3.27, 3.23)]);
    assert!(near(landed(&answer), (3.25, 3.25)) && options(&answer) == ["ext_linear"] && answer["hits"].as_array().unwrap().len() == 1, "{answer}");
    let answer = goes(&mut s, &[(1.95, 1.9), (3.36, 3.40)]);
    assert!(near(landed(&answer), (3.38, 3.38)), "between the lines of the grid: {answer}");
    draw(&mut s, "line", (1.0, 4.1), (2.0, 4.1));
    let answer = goes(&mut s, &[(1.9, 4.1), (3.27, 4.15)]);
    assert!(near(landed(&answer), (3.25, 4.1)), "along the level line to the grid: {answer}");
    let mut s = extending(&["ext_linear", "snap_vertices"]);
    slope(&mut s);
    draw(&mut s, "rectangle", (4.04, 4.0), (6.0, 5.0));
    let answer = goes(&mut s, &[(1.95, 1.9), (4.0, 4.0)]);
    assert!(near(landed(&answer), (4.04, 4.0)) && answer["hits"][0]["target"] == "vertex", "{answer}");
}

/// The newest source shows each of its lines as a stub of 60 pixels, and the line that holds the place is drawn from the source to it.
#[test]
fn the_newest_source_shows_its_lines_as_stubs_of_sixty_pixels() {
    let mut s = extending(&["ext_centre_axes", "ext_linear"]);
    square(&mut s);
    slope(&mut s);
    let answer = goes(&mut s, &[(4.5, 5.2), (1.95, 1.9), (7.5, 5.03)]);
    let along = 60.0 / ZOOM / 2.0_f64.sqrt();
    let stubs = marks(&answer, false);
    assert!(matches!(stubs.as_slice(), [("ext_linear", p)] if near(p[0], (2.0, 2.0)) && near(p[1], (2.0 + along, 2.0 + along))), "{answer}");
    let hit = marks(&answer, true);
    assert!(matches!(hit.as_slice(), [("ext_centre_axes", p)] if near(p[0], (4.0, 5.0)) && near(p[1], (7.5, 5.0))), "{answer}");
}

/// The end of a line that is put down by `connector.reconnect` goes where `snap.at` says, along the extension lines of the shapes named.
#[test]
fn a_lines_end_put_down_goes_along_the_extension_line_of_a_shape_named() {
    let mut s = extending(&["ext_linear"]);
    slope(&mut s);
    let id = draw(&mut s, "line", (6.0, 1.0), (7.0, 1.0));
    let hovered = words(&looked(s.document().unwrap(), &[(1.95, 1.9), (3.05, 2.95)]).0);
    let params =
        |hovered: &Value| json!({"page": 1, "id": id, "end": "end", "target": {"x": 3.05, "y": 2.95}, "snap": {"zoom": ZOOM, "hovered": hovered}});
    let end = |s: &Session| {
        let doc = s.document().unwrap();
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), u32::try_from(id).unwrap()).unwrap());
        let number = |cell: &str| {
            Resolver::new(doc)
                .resolve(&sheet, &CellAddr::direct(cell))
                .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        };
        (number("EndX").unwrap(), number("EndY").unwrap())
    };
    run(&mut s, "connector.reconnect", params(&hovered));
    assert!(near(end(&s), (3.0, 3.0)));
    run(&mut s, "connector.reconnect", params(&json!([])));
    assert!(near(end(&s), (3.05, 2.95)), "and no line pulls where none is named");
}

/// `hovered` is at most three objects of a shape and a place, beside a place: anything else is refused in words and changes nothing; a shape that is not there offers no line.
#[test]
fn hovered_that_is_no_list_of_places_is_refused_in_words() {
    let mut s = extending(&["ext_linear"]);
    let id = slope(&mut s);
    let before = snapshot(&s);
    let one = json!({"shape": id, "x": 2.0, "y": 2.0});
    for bad in [
        json!("x"),
        json!([1]),
        json!([{"shape": id}]),
        json!([{"shape": id, "x": 1, "y": "2"}]),
        json!([{"shape": -1, "x": 1, "y": 1}]),
        json!([one, one, one, one]),
        json!([{"shape": id, "x": 1, "y": 1, "z": 1}]),
    ] {
        let err = s.execute("snap.at", &json!({"page": 1, "x": 3.0, "y": 3.0, "hovered": bad})).unwrap_err();
        assert!(
            matches!(err, EngineError::BadParams { .. }) && err.to_string().contains("`hovered` must be an array of at most 3 objects {shape, x, y}"),
            "{bad}: {err}"
        );
    }
    let err = s.execute("snap.at", &json!({"page": 1, "left": 1, "bottom": 1, "right": 2, "top": 2, "hovered": [one]})).unwrap_err().to_string();
    assert!(err.contains("`hovered` goes with a place"), "{err}");
    let gone = run(&mut s, "snap.at", json!({"page": 1, "x": 3.05, "y": 2.95, "zoom": ZOOM, "hovered": [{"shape": 999, "x": 2.0, "y": 2.0}]}));
    assert_eq!(gone["hits"], json!([]));
    assert_eq!(crate::Snapshot { journal: Vec::new(), ..snapshot(&s) }, crate::Snapshot { journal: Vec::new(), ..before });
}

/// A page that inhibits snapping (`InhibitSnap`) offers no line.
#[test]
fn a_page_that_inhibits_snapping_offers_no_extension_line() {
    let mut s = extending(&["ext_linear"]);
    slope(&mut s);
    run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "cell": "InhibitSnap", "formula": "1"}]}));
    assert!(looked(s.document().unwrap(), &[(1.95, 1.9)]).0.is_empty());
    let hovered = json!([{"shape": 1, "x": 2.0, "y": 2.0}]);
    assert_eq!(run(&mut s, "snap.at", json!({"page": 1, "x": 3.05, "y": 2.95, "zoom": ZOOM, "hovered": hovered}))["hits"], json!([]));
}

// ----------------------------------------------------------------------------------------------------------------------- the isometric angles

/// `snap.set` takes a list of at most ten numbers of degrees, changes nothing for the same list and makes no undo step, and refuses anything else in words.
#[test]
fn snap_set_takes_the_isometric_angles_and_refuses_what_is_no_list_of_them() {
    let mut s = blank_session();
    assert_eq!(run(&mut s, "snap.settings", json!({}))["isometric_angles"], json!([]), "none at first");
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "snap.set", json!({"isometric_angles": [30, 35.264, -90]}));
    assert_eq!(answer["isometric_angles"], json!([30.0, 35.264, -90.0]));
    assert!(s.is_dirty() && s.history().unwrap().undo_len() == steps);
    let kept = crate::Snapshot { journal: Vec::new(), ..snapshot(&s) };
    run(&mut s, "snap.set", json!({"isometric_angles": [30, 35.264, -90]}));
    for (bad, why) in [
        (json!((0..11).collect::<Vec<_>>()), "11 isometric angles are given and at most 10 are taken"),
        (json!([30, 390]), "isometric angle 2 is `390`"),
        (json!([30, "x"]), "isometric_angles"),
        (json!("30, 60"), "isometric_angles"),
    ] {
        let err = s.execute("snap.set", &json!({"isometric_angles": bad, "grid": false})).unwrap_err();
        assert!(matches!(err, EngineError::BadParams { .. }) && err.to_string().contains(why), "{bad}: {err}");
    }
    assert_eq!(crate::Snapshot { journal: Vec::new(), ..snapshot(&s) }, kept, "nothing changed, the grid's option with the rest");
}

/// The angles and the options are saved in the three kinds of file that keep a drawing whole, and read back; in a `.vsdx` as one `SnapAngle` in degrees each.
#[test]
fn the_angles_are_saved_and_read_back_in_vsdx_odg_and_diacraft_files() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg", "diacraft"] {
        let path = dir.0.join(format!("angles.{ext}")).to_str().unwrap().to_owned();
        let mut s = extending(&["ext_isometric", "ext_tangents"]);
        slope(&mut s);
        run(&mut s, "snap.set", json!({"isometric_angles": [30, 60, 90]}));
        let want = run(&mut s, "snap.settings", json!({}));
        run(&mut s, "file.save_as", json!({"path": path}));
        if ext == "vsdx" {
            let bytes = std::fs::read(&path).unwrap();
            let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
            let name = package.parts().find(|name| name.ends_with("/document.xml")).unwrap();
            let part = String::from_utf8(package.part(name).unwrap().to_vec()).unwrap();
            assert!(part.contains("<SnapAngles><SnapAngle>30</SnapAngle><SnapAngle>60</SnapAngle><SnapAngle>90</SnapAngle></SnapAngles>"), "{part}");
        }
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let read = run(&mut t, "snap.settings", json!({}));
        for name in ["isometric_angles", "ext_isometric", "ext_tangents", "ext_linear", "snap_extensions"] {
            assert_eq!(read[name], want[name], "{ext}: {name}");
        }
        assert!(near(landed(&goes(&mut t, &[(2.0, 2.0), (3.7, 3.05)])), (3.7297, 2.9986)), "{ext}: and they pull");
        // The list emptied is saved too.
        run(&mut t, "snap.set", json!({"isometric_angles": []}));
        run(&mut t, "file.save", json!({}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({"path": path}));
        assert_eq!(run(&mut u, "snap.settings", json!({}))["isometric_angles"], json!([]), "{ext}");
    }
}

// ----------------------------------------------------------------------------------------------------------------------- what it costs

/// A page of `n` squares in rows of 100, a tenth of an inch apart, and as many lines under them.
fn crowd(n: u32) -> Document {
    let mut page = PageBuilder::new().cell("PageWidth", "60").cell("PageHeight", "200");
    for i in 0..n {
        let at = (f64::from(i % 100) * 0.5 + 0.5, f64::from(i / 100) + 0.5);
        let number = |v: f64| v.to_string();
        let square = ShapeBuilder::new(2 * i + 1).cell("PinX", &number(at.0)).cell("PinY", &number(at.1)).cell("Width", "0.4").cell("Height", "0.4");
        let square = square.cell("LocPinX", "0.2").cell("LocPinY", "0.2");
        page = page.shape(path(square, &[(0.0, 0.0), (0.4, 0.0), (0.4, 0.4), (0.0, 0.4), (0.0, 0.0)]));
        let (begin, end) = ((at.0 - 0.2, at.1 + 0.4), (at.0 + 0.2, at.1 + 0.45));
        let long = (end.0 - begin.0).hypot(end.1 - begin.1);
        let line = ShapeBuilder::new(2 * i + 2)
            .cell("BeginX", &number(begin.0))
            .cell("BeginY", &number(begin.1))
            .cell("EndX", &number(end.0))
            .cell("EndY", &number(end.1))
            .cell("PinX", &number(begin.0))
            .cell("PinY", &number(begin.1))
            .cell("LocPinX", "0")
            .cell("LocPinY", "0")
            .cell("Width", &number(long))
            .cell("Height", "0")
            .cell("Angle", &number((end.1 - begin.1).atan2(end.0 - begin.0)));
        page = page.shape(path(line, &[(0.0, 0.0), (long, 0.0)]));
    }
    DocBuilder::new().page(1, page).build()
}

/// The work of the pointer on a page that is ready: no page read, no index and no set of targets built, and as few shapes and pieces looked at with ten thousand shapes as with two
/// hundred. No time is measured.
#[test]
fn the_pointer_on_a_page_of_ten_thousand_shapes_costs_what_it_costs_on_a_page_of_two_hundred() {
    let cost = |n: u32| {
        let mut s = session_of(crowd(n));
        run(
            &mut s,
            "snap.set",
            json!({"snap_extensions": true, "ext_tangents": true, "ext_alignment_box": true, "ext_segment_ends": true, "ext_horizontal_end": true}),
        );
        let doc = s.document().unwrap();
        let (page, settings) = (SnapPage::read(doc, 1).unwrap(), SnapSettings::of(doc));
        make_ready(doc, &page, &settings, &[], Kind::Point(Use::Place));
        reset_counts();
        let (mut held, mut most) = (Hovered::default(), Looked::default());
        for i in 0..200 {
            let (next, look) = hover(doc, &page, &settings, held, (1.0 + 0.03 * f64::from(i), 0.95), ZOOM, &[]);
            held = next;
            most = Looked {
                examined: most.examined.max(look.examined),
                outlined: most.outlined.max(look.outlined),
                weighed: most.weighed.max(look.weighed),
                truncated: most.truncated || look.truncated,
            };
        }
        let done = counts();
        assert_eq!((done.page_reads, done.index_builds, done.target_builds), (0, 0, 0), "{n}: everything was made by the reader");
        assert_eq!(held.list().count(), MAX_HOVERED, "{n}");
        most
    };
    let (few, many) = (cost(100), cost(5_000));
    assert!(!many.truncated && many.outlined <= 16 && many.weighed <= 200 && many.examined <= 64, "{many:?}");
    assert_eq!((few.outlined, few.weighed), (many.outlined, many.weighed));
}

/// An extension line ranks where the alignment lines do, below a guide, whatever the strengths are. A guide in reach wins over it, and the extension line wins only where the
/// guide is out of reach.
#[test]
fn an_extension_line_ranks_with_the_alignment_lines_below_a_guide_whatever_the_strengths_are() {
    let mut s = extending(&["ext_centre_axes", "guides"]);
    square(&mut s);
    // A level guide 7 pixels above the square's middle axis (y 5): the pointer is 4.8 pixels above the axis and 2.2 below the guide.
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 5.0 + 7.0 / ZOOM}));
    let (by, to) = ((4.5, 5.2), (6.0, 5.05));
    let answer = goes(&mut s, &[by, to]);
    assert!(near(landed(&answer), (6.0, 5.0 + 7.0 / ZOOM)), "the starting strengths: the guide: {answer}");
    run(&mut s, "snap.set", json!({"strength_extensions": 40}));
    let answer = goes(&mut s, &[by, to]);
    assert!(near(landed(&answer), (6.0, 5.0 + 7.0 / ZOOM)), "Extensions 40: the guide, 2.2 pixels off, is in reach and stands first: {answer}");
    run(&mut s, "snap.set", json!({"strength_guides": 40}));
    let answer = goes(&mut s, &[by, to]);
    assert!(near(landed(&answer), (6.0, 5.0 + 7.0 / ZOOM)), "Guides 40 too: the guide: {answer}");
    // Guides 1 does not reach the guide, 2.2 pixels off: the extension line, 4.8 pixels off, is within Extensions 13.
    run(&mut s, "snap.set", json!({"strength_guides": 1, "strength_extensions": 13}));
    let answer = goes(&mut s, &[by, to]);
    assert!(near(landed(&answer), (6.0, 5.0)) && options(&answer) == ["ext_centre_axes"], "Guides 1: the extension line: {answer}");
}
