//! What the page draws and what a file keeps for DiaCraft's 30 line ends and 20 dash styles, on connectors made through the commands.
//!
//! Pixels are read at 200 to the inch from connectors laid along the page's axes. A recipe pixel is **half a line weight** (the recipes draw a 2 px shaft), so at 6 points a recipe pixel is
//! a twenty-fourth of an inch. A design is placed by its tip on the connector's end point and turned to point out of the line: at the finish its x axis runs along the line, at the start it
//! is turned half a turn.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_engine::Session;
use diacraft_render::{Rendered, SkipKind, View};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, run};

const PPI: f64 = 200.0;
const INK: (u8, u8, u8) = (0, 0, 0);
const TEAL: (u8, u8, u8) = (0, 122, 140);
const RUST: (u8, u8, u8) = (174, 101, 73);
const WHITE: (u8, u8, u8) = (255, 255, 255);
const RED: (u8, u8, u8) = (204, 0, 0);

/// Inches to a recipe pixel at 6 points.
const S6: f64 = 6.0 / 72.0 / 2.0;

/// A page drawn, with its height in inches.
struct Picture {
    frame: Rendered,
    height: f64,
}

impl Picture {
    /// The pixel at the page's (`x`, `y`) inches.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a pixel coordinate is clamped to the picture's width and height just after"
    )]
    fn rgb(&self, x: f64, y: f64) -> (u8, u8, u8) {
        let (w, h) = (self.frame.width as usize, self.frame.height as usize);
        let col = ((x * PPI) as usize).min(w - 1);
        let row = (((self.height - y) * PPI) as usize).min(h - 1);
        let p = &self.frame.rgba_premul[(row * w + col) * 4..][..4];
        (p[0], p[1], p[2])
    }

    #[track_caller]
    fn is(&self, x: f64, y: f64, colour: (u8, u8, u8), what: &str) {
        let got = self.rgb(x, y);
        let close = |a: u8, b: u8| a.abs_diff(b) <= 24;
        assert!(close(got.0, colour.0) && close(got.1, colour.1) && close(got.2, colour.2), "{what}: at ({x:.3}, {y:.3}) {got:?}, wanted {colour:?}");
    }

    /// Whether the pixel is within 24 of `colour` in each channel.
    fn holds(&self, x: f64, y: f64, colour: (u8, u8, u8)) -> bool {
        let got = self.rgb(x, y);
        got.0.abs_diff(colour.0) <= 24 && got.1.abs_diff(colour.1) <= 24 && got.2.abs_diff(colour.2) <= 24
    }
}

fn draw(s: &Session) -> Picture {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|p| !p.background).unwrap();
    let height = page.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let view = View::fit_page(doc, page.id, PPI).unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    Picture { frame: renderer.render(doc, page.id, &view), height }
}

fn connector(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    let made = run(s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    // No numbered end: each test names its own.
    run(s, "shape.format", json!({"ids": [id], "begin_arrow": 0, "end_arrow": 0, "line": "#000000"}));
    id
}

fn format(s: &mut Session, id: u32, params: Value) {
    let mut p = params;
    p["ids"] = json!([id]);
    run(s, "shape.format", p);
}

fn formatting(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// A connector from (1, 4) to (7, 4), 6 points wide: a recipe pixel is [`S6`] inches.
fn horizontal() -> (Session, u32) {
    let mut s = blank_session();
    let id = connector(&mut s, (1.0, 4.0), (7.0, 4.0));
    format(&mut s, id, json!({"weight": 6}));
    (s, id)
}

/// The place a design's point (`x`, `y`) falls on a horizontal connector: at its finish (7, 4) pointing right, or at its start (1, 4) turned half a turn.
fn at_finish(x: f64, y: f64) -> (f64, f64) {
    (7.0 + x * S6, 4.0 + y * S6)
}

fn at_start(x: f64, y: f64) -> (f64, f64) {
    (1.0 - x * S6, 4.0 - y * S6)
}

#[track_caller]
fn check(picture: &Picture, place: (f64, f64), colour: (u8, u8, u8), what: &str) {
    picture.is(place.0, place.1, colour, what);
}

#[test]
fn an_asymmetric_end_points_out_of_the_line_at_either_end_and_in_both_directions() {
    // Low Skeg is a triangle below the shaft: points (0,0), (-19,0), (0,-9). Its point (-3,-5) is inside it, its mirror above the shaft is not.
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"end_marker": "low-skeg", "begin_marker": "low-skeg"}));
    let picture = draw(&s);
    check(&picture, at_finish(-3.0, -5.0), INK, "below the shaft at the finish");
    check(&picture, at_finish(-3.0, 5.0), WHITE, "nothing above it");
    // Turned half a turn at the start, the triangle is above the shaft there, and its tip is on (1, 4) too.
    check(&picture, at_start(-3.0, -5.0), INK, "turned at the start: above the shaft");
    check(&picture, (1.0 + 3.0 * S6, 4.0 - 5.0 * S6), WHITE, "nothing below it at the start");
    check(&picture, (1.0 - 3.0 * S6, 4.0 + 5.0 * S6), WHITE, "and nothing past the start point");

    // The same on a connector that runs up the page: the design turns with the line.
    let mut s = blank_session();
    let id = connector(&mut s, (4.0, 1.0), (4.0, 6.0));
    format(&mut s, id, json!({"weight": 6, "end_marker": "low-skeg", "begin_marker": "low-skeg"}));
    let picture = draw(&s);
    // At the finish (4, 6), x runs up and y to the left: (-3, -5) is 3 pixels below the point and 5 to the right.
    picture.is(4.0 + 5.0 * S6, 6.0 - 3.0 * S6, INK, "up: the finish");
    picture.is(4.0 - 5.0 * S6, 6.0 - 3.0 * S6, WHITE, "up: the other side of the finish");
    // At the start (4, 1), turned half a turn: the triangle is on the left, 3 pixels above the point.
    picture.is(4.0 - 5.0 * S6, 1.0 + 3.0 * S6, INK, "up: the start");
    picture.is(4.0 + 5.0 * S6, 1.0 + 3.0 * S6, WHITE, "up: the other side of the start");
}

#[test]
fn a_two_colour_end_keeps_its_teal_and_rust_while_the_ink_follows_the_line() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"end_marker": "cutwater-tip", "begin_marker": "cutwater-tip"}));
    let picture = draw(&s);
    check(&picture, at_finish(-3.0, 0.0), RUST, "the disk at the point");
    check(&picture, at_finish(-12.5, 4.5), TEAL, "the upper arm");
    check(&picture, at_finish(-12.5, -4.5), TEAL, "the lower arm");
    check(&picture, at_finish(-16.0, 0.0), INK, "the shaft's own colour between them");
    check(&picture, at_finish(-16.0, 3.0), WHITE, "open between the arm and the shaft");
    check(&picture, at_finish(-16.0, 9.5), WHITE, "and outside the arm");
    check(&picture, at_start(-3.0, 0.0), RUST, "the same disk at the start, turned");
    // A red line: the ink parts are red, the accents stay.
    format(&mut s, id, json!({"line": "#CC0000"}));
    let picture = draw(&s);
    check(&picture, at_finish(-16.0, 0.0), RED, "the ink follows the line");
    check(&picture, at_finish(-12.5, 4.5), TEAL, "the teal stays");
    check(&picture, at_finish(-3.0, 0.0), RUST, "the rust stays");
}

#[test]
fn an_ends_size_is_twelve_weights_for_its_24_pixel_length_at_two_weights() {
    // Reed Spear is a triangle 24 long and 12 high: half the height at x pixels from the tip is -x/4.
    for weight in [3.0, 6.0] {
        let mut s = blank_session();
        let id = connector(&mut s, (1.0, 4.0), (7.0, 4.0));
        format(&mut s, id, json!({"weight": weight, "end_marker": "reed-spear"}));
        let picture = draw(&s);
        let px = weight / 72.0 / 2.0;
        let at = |x: f64, y: f64| (7.0 + x * px, 4.0 + y * px);
        for sign in [1.0, -1.0] {
            check(&picture, at(-20.0, 3.5 * sign), TEAL, "inside the spear");
            check(&picture, at(-20.0, 6.8 * sign), WHITE, "outside it");
        }
        check(&picture, at(-2.0, 2.5), WHITE, "the point is narrow");
        check(&picture, at(-30.0, 0.0), INK, "the shaft behind it");
        // The teal reaches 24 pixels back from the tip, to within two of the picture's.
        let row: Vec<f64> = (0..2000).map(|i| 5.0 + f64::from(i) / PPI / 2.0).filter(|x| picture.holds(*x, 4.0, TEAL)).collect();
        let (first, last) = (row.first().copied().unwrap(), row.last().copied().unwrap());
        // The point itself is a sliver: the last teal pixel is within a few of the end point.
        assert!((0.0..=0.04).contains(&(7.0 - last)) && ((7.0 - first) - 24.0 * px).abs() <= 0.02, "{weight} pt: teal from {first} to {last}");
    }
}

#[test]
fn an_open_form_is_see_through_inside_and_a_filled_one_is_not() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"end_marker": "kelp-eye", "begin_marker": "mica-seed"}));
    let picture = draw(&s);
    check(&picture, at_finish(-12.0, 0.0), WHITE, "Kelp Eye's centre is open, and the shaft stops at its back");
    check(&picture, at_finish(-12.0, 7.5), INK, "its outline");
    check(&picture, at_start(-13.0, 0.0), TEAL, "Mica Seed is solid");
    check(&picture, at_start(-13.0, 3.0), TEAL, "through its body");
}

#[test]
fn each_of_the_30_ends_is_drawn_from_its_master_at_both_ends_without_a_stand_in() {
    let (mut s, id) = horizontal();
    let plain = draw(&s);
    for design in diacraft_engine::line_styles::END_DESIGNS {
        format(&mut s, id, json!({"end_marker": design.id, "begin_marker": design.id}));
        let picture = draw(&s);
        let skipped: Vec<_> = picture
            .frame
            .skipped
            .iter()
            .filter(|k| matches!(k.kind, SkipKind::CustomLineEnd | SkipKind::OutOfRange | SkipKind::ShapeFailed))
            .collect();
        assert!(skipped.is_empty(), "{}: {skipped:?}", design.id);
        // Something differs from the plain line near each end.
        for (cx, name) in [(1.0, "start"), (7.0, "finish")] {
            let changed = (0..60).any(|i| {
                (0..60).any(|j| {
                    let (x, y) = (cx - 0.75 + f64::from(i) * 0.025, 4.0 - 0.75 + f64::from(j) * 0.025);
                    picture.rgb(x, y) != plain.rgb(x, y)
                })
            });
            assert!(changed, "{}: nothing drawn at the {name}", design.id);
        }
    }
}

/// The places along a path of weight `w` that are certainly inked or certainly bare for a dash `array` with cap `round`, over `length` inches: `(distance, inked)`. A mark runs from
/// `start` to `start + a*w` along the path and a round cap adds half a weight past each end; the samples are the middle of each seen mark and of each seen gap, and under a round cap a
/// place a quarter weight past the mark's end (inked, where a flat cap would leave it bare).
fn samples(array: &[f64], round: bool, w: f64, length: f64) -> Vec<(f64, bool)> {
    let mut out = Vec::new();
    let (mut s, mut i) = (0.0, 0_usize);
    while s < length - 2.0 * w {
        let n = array[i % array.len()] * w;
        if i % 2 == 0 {
            out.push((s + n / 2.0, true));
            out.push((s + n + 0.25 * w, round));
        } else {
            let (from, to) = if round { (s + w / 2.0, s + n - w / 2.0) } else { (s, s + n) };
            if to - from > 0.3 * w {
                out.push(((from + to) / 2.0, false));
            }
        }
        s += n;
        i += 1;
    }
    out.retain(|(d, _)| *d > 0.0 && *d < length - w);
    out
}

#[test]
fn each_of_the_20_dash_styles_is_drawn_with_its_marks_gaps_caps_and_phase_from_the_first_vertex() {
    let mut s = blank_session();
    let id = connector(&mut s, (0.5, 4.0), (8.0, 4.0));
    format(&mut s, id, json!({"weight": 6}));
    let w = 6.0 / 72.0;
    for style in diacraft_engine::line_styles::DASH_STYLES {
        format(&mut s, id, json!({"dash_style": style.id}));
        let picture = draw(&s);
        let round = style.cap == diacraft_engine::line_styles::ROUND;
        let wanted = samples(style.array, round, w, 7.5);
        assert!(wanted.len() > 8, "{}: too few places to look at", style.id);
        for (d, inked) in wanted {
            let colour = if inked { INK } else { WHITE };
            picture.is(0.5 + d, 4.0, colour, &format!("{} at {d:.3} along", style.id));
        }
    }
}

/// The page points of a connector's path: its geometry rows put where the shape is (minus the local pin, flipped, turned, plus the pin).
fn path_of(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|p| !p.background).unwrap().id;
    let shape = doc.shape(&doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap()).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    let sheet = diacraft_doc::SheetRef::Shape(doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap());
    let num = |name: &str| {
        res.resolve(&sheet, &diacraft_doc::CellAddr::direct(name))
            .and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
            .unwrap_or(0.0)
    };
    let (pin, loc, angle) = ((num("PinX"), num("PinY")), (num("LocPinX"), num("LocPinY")), num("Angle"));
    let flip = |name: &str| if num(name) == 0.0 { 1.0 } else { -1.0 };
    let (fx, fy) = (flip("FlipX"), flip("FlipY"));
    let place = |x: f64, y: f64| {
        let (x, y) = ((x - loc.0) * fx, (y - loc.1) * fy);
        (pin.0 + x * angle.cos() - y * angle.sin(), pin.1 + x * angle.sin() + y * angle.cos())
    };
    let section = shape.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap();
    section
        .rows
        .iter()
        .map(|r| {
            let at =
                |c: &str| r.cells.get(&diacraft_doc::CellName::new(c)).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
            place(at("X"), at("Y"))
        })
        .collect()
}

#[test]
fn a_bent_connector_carries_the_phase_of_a_dash_through_its_corners() {
    let mut s = blank_session();
    let id = connector(&mut s, (1.0, 7.0), (6.0, 2.0));
    // A weight that makes the marks long enough to look at, and a style of uneven intervals.
    format(&mut s, id, json!({"weight": 6, "dash_style": "mica-triplet", "rounding": 0}));
    let points = path_of(&s, id);
    assert!(points.len() >= 3, "the connector has at least one corner: {points:?}");
    let picture = draw(&s);
    let w = 6.0 / 72.0;
    let array = [3.0, 2.0, 3.0, 2.0, 3.0, 7.0];
    let period = array.iter().sum::<f64>() * w;
    let inked_at = |d: f64| {
        let mut left = d.rem_euclid(period);
        for (i, n) in array.iter().enumerate() {
            if left < n * w {
                return i % 2 == 0;
            }
            left -= n * w;
        }
        false
    };
    // How far a distance is from the nearest start or end of a mark.
    let from_edge = |d: f64| {
        let mut left = d.rem_euclid(period);
        for n in array {
            if left < n * w {
                return left.min(n * w - left);
            }
            left -= n * w;
        }
        0.0
    };
    let mut before = 0.0;
    let (mut looked, mut past_corner, mut told_apart) = (0, 0, 0);
    for pair in points.windows(2) {
        let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
        let long = (bx - ax).hypot(by - ay);
        let mut t = 1.3 * w;
        while t < long - 1.3 * w {
            let d = before + t;
            if from_edge(d) > 0.45 * w {
                let (x, y) = (ax + (bx - ax) * t / long, ay + (by - ay) * t / long);
                picture.is(x, y, if inked_at(d) { INK } else { WHITE }, &format!("{d:.3} along the path"));
                looked += 1;
                if before > 0.0 {
                    past_corner += 1;
                    // What a pattern that began again at the corner would draw here.
                    told_apart += usize::from(inked_at(t) != inked_at(d));
                }
            }
            t += 0.3 * w;
        }
        before += long;
    }
    assert!(
        looked > 30 && past_corner > 10 && told_apart > 3,
        "looked at {looked}, {past_corner} past a corner, {told_apart} that a restart would change"
    );
}

#[test]
fn a_chosen_pattern_ends_a_dash_style_even_when_it_is_the_styles_own_stand_in() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"dash_style": "mica-triplet"}));
    let looked = formatting(&mut s, id);
    assert_eq!((looked["dash_style"].clone(), looked["pattern"].clone()), (json!("mica-triplet"), json!(13)));
    // The stand-in's own number, chosen as a built-in pattern.
    format(&mut s, id, json!({"pattern": 13}));
    let looked = formatting(&mut s, id);
    assert_eq!((looked.get("dash_style"), looked["pattern"].clone()), (None, json!(13)));
    // Applied again it comes back, and a change of cap keeps it: the cells say where the marks are drawn and the cap is the shape's own.
    format(&mut s, id, json!({"dash_style": "mica-triplet"}));
    format(&mut s, id, json!({"line_cap": "round"}));
    assert_eq!(formatting(&mut s, id)["dash_style"], "mica-triplet");
    let picture = draw(&s);
    let w = 6.0 / 72.0;
    // The mark is seen at the same length under either cap (the rule for a style): 3 weights from the first vertex, the round cap reaching half past it.
    picture.is(1.0 + 1.5 * w, 4.0, INK, "the mark");
    picture.is(1.0 + 4.0 * w, 4.0, WHITE, "the gap after it");
    // Another pattern by hand ends the style.
    format(&mut s, id, json!({"pattern": 2}));
    assert_eq!(formatting(&mut s, id).get("dash_style"), None);
    // A new line colour keeps a style; No Line ends it, and a colour after it gives a solid line.
    format(&mut s, id, json!({"dash_style": "mica-triplet"}));
    format(&mut s, id, json!({"line": "#CC0000"}));
    assert_eq!(formatting(&mut s, id)["dash_style"], "mica-triplet");
    format(&mut s, id, json!({"line": "none"}));
    assert_eq!(formatting(&mut s, id).get("dash_style"), None);
    format(&mut s, id, json!({"line": "#000000"}));
    let looked = formatting(&mut s, id);
    assert_eq!((looked.get("dash_style"), looked["pattern"].clone()), (None, json!(1)));
}

#[test]
fn a_numbered_end_replaces_a_design_and_a_design_replaces_a_numbered_end() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"end_marker": "reed-spear"}));
    assert_eq!((formatting(&mut s, id)["end_arrow"].clone(), formatting(&mut s, id)["end_marker"].clone()), (json!(254), json!("reed-spear")));
    format(&mut s, id, json!({"end_arrow": 13}));
    let looked = formatting(&mut s, id);
    assert_eq!((looked["end_arrow"].clone(), looked.get("end_marker")), (json!(13), None));
    let cell = |s: &Session| {
        let doc = s.document().unwrap();
        let page = doc.pages.iter().find(|p| !p.background).unwrap().id;
        let shape = doc.shape(&doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap()).unwrap();
        let c = shape.sheet.cell("EndArrow").unwrap();
        (c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned()))
    };
    assert_eq!(cell(&s), (None, Some("13".to_owned())), "a number is a plain value with no formula");
    format(&mut s, id, json!({"end_marker": "tide-halo"}));
    assert_eq!(cell(&s), (Some("USE(\"Tide Halo\")".to_owned()), Some("254".to_owned())), "a design is named by USE with the value 254");
    assert_eq!(formatting(&mut s, id)["end_marker"], "tide-halo");
}

#[test]
fn one_undo_takes_a_design_and_its_master_away_and_redo_brings_both_back() {
    let (mut s, id) = horizontal();
    let masters = |s: &Session| s.document().unwrap().masters.iter().map(|m| m.name.clone().unwrap()).collect::<Vec<_>>();
    let plain = draw(&s);
    assert!(masters(&s).is_empty() || masters(&s).iter().all(|n| &**n != "Pier Gate"));
    let before = masters(&s).len();
    format(&mut s, id, json!({"end_marker": "pier-gate", "begin_marker": "pier-gate", "dash_style": "ferry-wake"}));
    let with = draw(&s);
    assert_eq!(masters(&s).len(), before + 1, "one master for both ends");
    run(&mut s, "edit.undo", json!({}));
    let looked = formatting(&mut s, id);
    assert_eq!((looked.get("end_marker"), looked.get("begin_marker"), looked.get("dash_style")), (None, None, None));
    assert_eq!(masters(&s).len(), before, "the undo took the master with it");
    assert_eq!(draw(&s).frame.rgba_premul, plain.frame.rgba_premul);
    run(&mut s, "edit.redo", json!({}));
    let looked = formatting(&mut s, id);
    assert_eq!(
        (looked["end_marker"].clone(), looked["begin_marker"].clone(), looked["dash_style"].clone()),
        (json!("pier-gate"), json!("pier-gate"), json!("ferry-wake"))
    );
    assert_eq!(draw(&s).frame.rgba_premul, with.frame.rgba_premul);
    // Applied again to a second connector, the master is found and not brought twice.
    let other = connector(&mut s, (1.0, 2.0), (7.0, 2.0));
    format(&mut s, other, json!({"end_marker": "pier-gate"}));
    assert_eq!(masters(&s).len(), before + 1);
}

/// Saves the session as `name`, opens it in a new session, and gives that and the id of its first connector.
fn reopened(s: &mut Session, dir: &Dir, name: &str) -> (Session, u32, String) {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    let doc = again.document().unwrap();
    let page = doc.pages.iter().find(|p| !p.background).unwrap();
    let id = page.shapes.iter().next().unwrap().id;
    (again, id, path)
}

#[test]
fn a_saved_drawing_keeps_the_designs_in_each_of_the_three_formats() {
    for name in ["own.diacraft", "other.vsdx", "open.odg"] {
        let (mut s, id) = horizontal();
        format(&mut s, id, json!({"begin_marker": "cutwater-tip", "end_marker": "low-skeg", "dash_style": "folio-fold"}));
        let before = draw(&s);
        let dir = Dir::new();
        let (mut again, id, path) = reopened(&mut s, &dir, name);
        let looked = formatting(&mut again, id);
        assert_eq!(
            (looked["begin_marker"].clone(), looked["end_marker"].clone(), looked["dash_style"].clone(), looked["end_arrow"].clone()),
            (json!("cutwater-tip"), json!("low-skeg"), json!("folio-fold"), json!(254)),
            "{name}: {looked}"
        );
        let doc = again.document().unwrap();
        for master in ["Cutwater Tip", "Low Skeg"] {
            let held = doc.masters.iter().find(|m| m.name.as_deref() == Some(master)).unwrap_or_else(|| panic!("{name} holds {master}"));
            assert_eq!((held.pattern_flags, held.raw.get("Hidden")), (Some(2), Some("1")), "{name}: {master}");
        }
        let after = draw(&again);
        assert!(after.frame.skipped.iter().all(|k| k.kind != SkipKind::CustomLineEnd), "{name}: {:?}", after.frame.skipped);
        for (place, colour) in
            [(at_finish(-3.0, -5.0), INK), (at_finish(-3.0, 5.0), WHITE), (at_start(-3.0, 0.0), RUST), (at_start(-12.5, 4.5), TEAL)]
        {
            before.is(place.0, place.1, colour, &format!("{name}, before"));
            after.is(place.0, place.1, colour, &format!("{name}, after"));
        }
        // The dashes: the same places inked and bare as before, along the middle of the line between the two ends (the dash starts where the shaft does, at the end's back).
        let looked: Vec<(f64, bool)> = (0..400).map(|i| 2.5 + f64::from(i) * 0.01).map(|x| (x, before.holds(x, 4.0, INK))).collect();
        assert!(looked.iter().filter(|l| l.1).count() > 50 && looked.iter().filter(|l| !l.1).count() > 20, "{name}: the line is dashed");
        let moved = looked.iter().filter(|(x, inked)| after.holds(*x, 4.0, INK) != *inked).count();
        // A rounded coordinate in a file can move an edge by a pixel of the picture.
        assert!(moved <= 8, "{name}: {moved} of 400 places along the line changed");
        // Saved again, unedited, the designs are still there.
        let (mut third, id, _) = reopened(&mut again, &dir, &format!("again-{name}"));
        assert_eq!(formatting(&mut third, id)["begin_marker"], "cutwater-tip", "{name} {path}");
    }
}

#[test]
fn an_odg_holds_a_built_in_stand_in_for_each_design_so_that_another_program_shows_a_dashed_line_with_an_arrow() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"end_marker": "gull-fork", "dash_style": "ferry-wake"}));
    let dir = Dir::new();
    let path = dir.path("stand-in.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = std::fs::read(&path).unwrap();
    let package = diacraft_odg::package::Package::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    let content = String::from_utf8(package.part("content.xml").unwrap().to_vec()).unwrap();
    // Ferry Wake's stand-in is pattern 7, and any custom end is the number 4 marker to another program.
    assert!(content.contains("draw:stroke-dash=\"DiaCraft_20_dash_20_7\""), "{content}");
    assert!(content.contains("draw:marker-end=\"DiaCraft_20_end_20_4\""), "{content}");
}

#[test]
fn a_vsdx_holds_the_stand_in_pattern_the_user_row_and_the_use_of_the_master() {
    let (mut s, id) = horizontal();
    format(&mut s, id, json!({"begin_marker": "salt-pearl", "dash_style": "reed-pulse"}));
    let doc = s.document().unwrap();
    let bytes = diacraft_vsdx::write(doc, None).unwrap();
    let (back, _) = diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let page = back.pages.get(0).unwrap();
    let shape = page.shapes.iter().next().unwrap();
    let text = |name: &str| shape.sheet.cell(name).map(|c| (c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned())));
    assert_eq!(text("LinePattern"), Some((None, Some("9".to_owned()))));
    assert_eq!(text("BeginArrow"), Some((Some("USE(\"Salt Pearl\")".to_owned()), Some("254".to_owned()))));
    let user = shape.sheet.sections.iter().find(|x| x.name.as_str() == "User").unwrap();
    let row = user.row(&diacraft_doc::RowKey::name("DiaCraftDash")).unwrap();
    assert_eq!(row.cells.get(&diacraft_doc::CellName::new("Value")).unwrap().value.as_ref().unwrap().text(), "reed-pulse");
    let master = back.masters.iter().find(|m| m.name.as_deref() == Some("Salt Pearl")).unwrap();
    assert_eq!(master.pattern_flags, Some(2));
}

/// A drawing as another program holds it: one dashed line, an arrow of number 4 at its finish, no master and no `User` row.
fn legacy() -> Vec<u8> {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder};
    let styles = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="LineWeight" V="0.01"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="0"/></StyleSheet>"#;
    let line = concat!(
        r#"<Shape ID="1" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">"#,
        r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="6"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="3"/><Cell N="LocPinY" V="0"/>"#,
        r#"<Cell N="BeginX" V="1"/><Cell N="BeginY" V="4"/><Cell N="EndX" V="7"/><Cell N="EndY" V="4"/><Cell N="LineWeight" V="0.0833333"/>"#,
        r#"<Cell N="LinePattern" V="2"/><Cell N="EndArrow" V="4"/>"#,
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="6"/><Cell N="Y" V="0"/></Row></Section>"#,
        r#"</Shape>"#
    );
    VsdxBuilder::new()
        .styles(styles)
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(line))
        .build()
}

#[test]
fn a_drawing_from_an_older_file_takes_the_designs_and_keeps_its_own_pattern_and_end_until_one_is_chosen() {
    let dir = Dir::new();
    let source = dir.write("legacy.vsdx", &legacy());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": source }));
    let looked = formatting(&mut s, 1);
    assert_eq!((looked["pattern"].clone(), looked["end_arrow"].clone()), (json!(2), json!(4)));
    assert_eq!((looked.get("dash_style"), looked.get("end_marker")), (None, None));
    format(&mut s, 1, json!({"dash_style": "dune-track", "end_marker": "mooring-pin"}));
    let looked = formatting(&mut s, 1);
    assert_eq!((looked["dash_style"].clone(), looked["end_marker"].clone()), (json!("dune-track"), json!("mooring-pin")));
    for name in ["legacy-out.vsdx", "legacy-out.odg", "legacy-out.diacraft"] {
        let (mut again, id, _) = reopened(&mut s, &dir, name);
        let looked = formatting(&mut again, id);
        assert_eq!((looked["dash_style"].clone(), looked["end_marker"].clone()), (json!("dune-track"), json!("mooring-pin")), "{name}");
    }
    // The undo gives the file's own pattern and end back.
    run(&mut s, "edit.undo", json!({}));
    let looked = formatting(&mut s, 1);
    assert_eq!((looked["pattern"].clone(), looked["end_arrow"].clone()), (json!(2), json!(4)));
}

/// A drawing whose own stencil holds a master called "Reed Spear" that is not a line end.
fn with_a_users_master() -> Vec<u8> {
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
    let styles = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="LineWeight" V="0.01"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="0"/></StyleSheet>"#;
    let line = concat!(
        r#"<Shape ID="1" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">"#,
        r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="6"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="3"/><Cell N="LocPinY" V="0"/>"#,
        r#"<Cell N="BeginX" V="1"/><Cell N="BeginY" V="4"/><Cell N="EndX" V="7"/><Cell N="EndY" V="4"/><Cell N="LineWeight" V="0.0833333"/>"#,
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="6"/><Cell N="Y" V="0"/></Row></Section>"#,
        r#"</Shape>"#
    );
    VsdxBuilder::new()
        .styles(styles)
        .master(MasterSpec::new(1, "Reed Spear"))
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(line))
        .build()
}

#[test]
fn a_users_own_master_of_the_same_name_is_neither_used_nor_replaced() {
    let dir = Dir::new();
    let source = dir.write("clash.vsdx", &with_a_users_master());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": source }));
    format(&mut s, 1, json!({"end_marker": "reed-spear"}));
    let names: Vec<String> = s.document().unwrap().masters.iter().map(|m| m.name_u.clone().unwrap().to_string()).collect();
    assert_eq!(names, ["Reed Spear", "Reed Spear (DiaCraft)"]);
    assert_eq!(formatting(&mut s, 1)["end_marker"], "reed-spear");
    let picture = draw(&s);
    check(&picture, at_finish(-20.0, 3.5), TEAL, "the design's master is the one used");
    let (mut again, id, _) = reopened(&mut s, &dir, "clash-out.vsdx");
    assert_eq!(formatting(&mut again, id)["end_marker"], "reed-spear");
}
