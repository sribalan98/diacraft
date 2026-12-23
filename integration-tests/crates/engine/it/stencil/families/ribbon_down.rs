//! Down Ribbon and Curved Down Ribbon are Up Ribbon and Curved Up Ribbon turned over top to bottom (S-R9, S-R10 way (c)):
//! `FlipY` 1 on the root and every other cell in the shape's own frame the same, so on the page the tails show above the front panel and the word stays upright on it.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_doc::{CellName, Document, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame};
use diacraft_render::View;
use serde_json::{Value, json};

use crate::run;
use crate::stencil::families::stencils2_support::assert_reads_back_as_made;
use crate::support::native_common::Dir;

const MM: f64 = 1.0 / 25.4;
/// The box on drop (M5), inches.
const WIDE: f64 = 75.0 * MM;
const HIGH: f64 = 30.0 * MM;
const LOCKS: [&str; 8] = ["LockWidth", "LockHeight", "LockAspect", "LockMoveX", "LockMoveY", "LockDelete", "LockRotate", "LockSelect"];

const PAIRS: [Pair; 2] = [
    Pair {
        up: "decorative.ribbon",
        down: "decorative.down-ribbon",
        points: [(0.125, 0.4), (0.875, 0.4), (0.5, 1.0), (0.5, 0.2)],
        down_points: [(0.125, 0.6), (0.875, 0.6), (0.5, 0.0), (0.5, 0.8)],
        handles_mm: &[(15.0, 0.0), (37.5, 6.0)],
        curved: false,
        tail_only_down: (0.15, 0.9),
        // The band's thickness, then the front panel's width.
        drags: &[(1, (0.0, -0.1)), (0, (0.1, 0.0))],
    },
    Pair {
        up: "decorative.curved-up-ribbon",
        down: "decorative.curved-down-ribbon",
        points: [(0.8757, 0.4436), (0.1243, 0.4436), (0.5, 1.0), (0.5, 0.2)],
        down_points: [(0.8757, 0.5564), (0.1243, 0.5564), (0.5, 0.0), (0.5, 0.8)],
        handles_mm: &[(37.5, 6.0), (0.0, 27.0), (15.0, 0.0)],
        curved: true,
        tail_only_down: (0.1, 0.75),
        // The band's thickness, the depth of the end face, and the front panel's width.
        drags: &[(0, (0.0, -0.08)), (1, (0.0, 0.05)), (2, (0.1, 0.0))],
    },
];

/// The first page as straight pixels over white, at `PPI` pixels to the inch.
const PPI: f64 = 200.0;

/// An Up master and the Down master that is it turned over. `points` and `handles_mm` are the Up master's own (M7, S-R9), `down_points` the Down master's on the page as write them, all
/// from the lower left of the box; `tail_only_down` is a point of the box on the page that the Down master's tail covers and the Up master leaves blank; `drags` the handles dragged, and how far.
struct Pair {
    up: &'static str,
    down: &'static str,
    points: [(f64, f64); 4],
    down_points: [(f64, f64); 4],
    handles_mm: &'static [(f64, f64)],
    curved: bool,
    tail_only_down: (f64, f64),
    drags: &'static [(usize, (f64, f64))],
}

struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    page_height: f64,
}

impl Picture {
    fn of(s: &Session) -> Picture {
        let doc = s.document().unwrap();
        let page = page_of(s);
        let view = View::fit_page(doc, page, PPI).unwrap();
        let mut renderer = crate::support::untimed::renderer();
        renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
        let frame = renderer.render(doc, page, &view);
        let (_, page_height) = diacraft_render::page_paper_size(doc, page).unwrap();
        Picture { width: frame.width, height: frame.height, rgba: frame.rgba_premul, page_height }
    }

    /// The pixel at the page place (`x`, `y`), inches from the page's lower left.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a page place's pixel coordinate is inside the rendered page, so it is non-negative and fits u32"
    )]
    fn at(&self, x: f64, y: f64) -> [u8; 3] {
        let (px, py) = ((x * PPI) as u32, ((self.page_height - y) * PPI) as u32);
        assert!(px < self.width && py < self.height, "({x}, {y}) is on the page");
        let k = ((py * self.width + px) * 4) as usize;
        [self.rgba[k], self.rgba[k + 1], self.rgba[k + 2]]
    }

    /// The mean height of the dark pixels in the page box, inches from the page's bottom, and how many there are.
    #[expect(clippy::cast_precision_loss, reason = "a box of the page holds at most a few hundred pixels, exact in f64")]
    fn dark_middle(&self, (x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> (f64, usize) {
        let (mut sum, mut count) = (0.0, 0_usize);
        let step = 1.0 / PPI;
        let mut y = y0;
        while y < y1 {
            let mut x = x0;
            while x < x1 {
                if self.at(x, y).iter().all(|c| *c < 128) {
                    sum += y;
                    count += 1;
                }
                x += step;
            }
            y += step;
        }
        (if count == 0 { f64::NAN } else { sum / count as f64 }, count)
    }

    /// How many pixels differ from `other` by more than a few levels in some channel.
    fn unlike(&self, other: &Picture) -> usize {
        assert_eq!((self.width, self.height), (other.width, other.height));
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(other.rgba.as_chunks::<4>().0)
            .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8))
            .count()
    }
}

fn metric() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn dropped(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let page = page_of(s);
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The shape's box on the page: its left and bottom edges, inches.
fn corner(s: &Session, id: u32) -> (f64, f64) {
    let f = shape_frame(s.document().unwrap(), page_of(s), id).unwrap();
    (f.pin_x - f.width / 2.0, f.pin_y - f.height / 2.0)
}

/// The text block of shape `id` on the page: its middle (the mean of its corners), the way its text runs in degrees, and its size.
fn text_block(s: &mut Session, id: u32) -> ((f64, f64), f64, (f64, f64)) {
    let answer = run(s, "text.block", json!({"id": id}));
    let corners: Vec<(f64, f64)> = answer["corners"].as_array().unwrap().iter().map(|c| (c[0].as_f64().unwrap(), c[1].as_f64().unwrap())).collect();
    let mean = |of: fn(&(f64, f64)) -> f64| corners.iter().map(of).sum::<f64>() / 4.0;
    let size = (answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap());
    ((mean(|c| c.0), mean(|c| c.1)), answer["direction"].as_f64().unwrap(), size)
}

fn handles(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "shape.controls", json!({"id": id}))["handles"].as_array().unwrap().clone()
}

fn cell(s: &mut Session, id: u32, name: &str) -> f64 {
    let answer = run(s, "sheet.cell", json!({"id": id, "cell": name}));
    answer["value"].as_f64().unwrap_or_else(|| panic!("{name} of {id}: {answer}"))
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or_else(|| panic!("{key} of {v}"))
}

#[track_caller]
fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-3, "{what}: {a} against {b}");
}

/// The Down master's own cells and the Up master turned over by `shape.flip` show one picture, take their words, points and handles at one place, and stay so as their handles are dragged and the
/// shape is resized.
#[test]
fn a_down_ribbon_is_drawn_as_its_up_ribbon_turned_over() {
    for pair in &PAIRS {
        let mut made = metric();
        let down = dropped(&mut made, pair.down, (4.0, 6.0));
        let mut turned = metric();
        let up = dropped(&mut turned, pair.up, (4.0, 6.0));
        run(&mut turned, "shape.flip", json!({"ids": [up], "axis": "vertical"}));
        for (s, id) in [(&mut made, down), (&mut turned, up)] {
            run(s, "shape.set_text", json!({"id": id, "text": "Ribbon"}));
        }

        let same = |made: &mut Session, turned: &mut Session, when: &str| {
            let what = format!("{} {when}", pair.down);
            assert_eq!(Picture::of(made).unlike(&Picture::of(turned)), 0, "{what}: the picture");
            let (a, b) = (
                connection_points(made.document().unwrap(), page_of(made), down),
                connection_points(turned.document().unwrap(), page_of(turned), up),
            );
            assert_eq!(a.len(), b.len(), "{what}");
            for (p, q) in a.iter().zip(&b) {
                near(p.x, q.x, &format!("{what}: point {}'s x", p.index));
                near(p.y, q.y, &format!("{what}: point {}'s y", p.index));
            }
            let (a, b) = (handles(made, down), handles(turned, up));
            assert_eq!(a.len(), b.len(), "{what}");
            for (p, q) in a.iter().zip(&b) {
                near(number(p, "x"), number(q, "x"), &format!("{what}: handle {}'s x", p["row"]));
                near(number(p, "y"), number(q, "y"), &format!("{what}: handle {}'s y", p["row"]));
                assert_eq!((&p["x_behavior"], &p["y_behavior"]), (&q["x_behavior"], &q["y_behavior"]), "{what}");
            }
            let (a, b) = (text_block(made, down), text_block(turned, up));
            near(a.0.0, b.0.0, &format!("{what}: the text block's x"));
            near(a.0.1, b.0.1, &format!("{what}: the text block's y"));
            near(a.1, b.1, &format!("{what}: the word's direction"));
            near(a.2.0, b.2.0, &format!("{what}: the text block's width"));
            near(a.2.1, b.2.1, &format!("{what}: the text block's height"));
        };
        same(&mut made, &mut turned, "dropped");
        for (row, (dx, dy)) in pair.drags {
            run(&mut made, "shape.move_control", json!({"id": down, "row": row, "dx": dx, "dy": dy}));
            run(&mut turned, "shape.move_control", json!({"id": up, "row": row, "dx": dx, "dy": dy}));
            same(&mut made, &mut turned, &format!("with handle {row} dragged"));
        }
        for (s, id) in [(&mut made, down), (&mut turned, up)] {
            let (left, bottom) = corner(s, id);
            run(s, "shape.resize", json!({"id": id, "x": left, "y": bottom, "width": WIDE * 1.5, "height": HIGH * 1.4}));
        }
        same(&mut made, &mut turned, "resized");
    }
}

/// What say of a ribbon dropped on a blank metric page: `flipped` for the Down master, whose places on the page are the Up master's turned over.
fn holds_the_vector(s: &mut Session, id: u32, pair: &Pair, flipped: bool) {
    let master = if flipped { pair.down } else { pair.up };
    let frame = shape_frame(s.document().unwrap(), page_of(s), id).unwrap();
    assert_eq!((frame.flip_x, frame.flip_y), (false, flipped), "{master}");
    near(frame.width, WIDE, master);
    near(frame.height, HIGH, master);
    near(cell(s, id, "FlipY"), if flipped { 1.0 } else { 0.0 }, &format!("{master}: FlipY"));
    for lock in LOCKS {
        let held = run(s, "sheet.cell", json!({"id": id, "cell": lock}))["value"].as_f64().unwrap_or(0.0);
        assert_eq!(held, 0.0, "{master}: {lock}");
    }
    let (left, bottom) = corner(s, id);
    // The page height of a height in the shape's own frame: top and bottom change places when it is turned over.
    let up_the_page = |y: f64| bottom + if flipped { HIGH - y } else { y };

    let points = connection_points(s.document().unwrap(), page_of(s), id);
    assert_eq!(points.len(), 4, "{master}");
    let places = if flipped { pair.down_points } else { pair.points };
    for (point, (x, y)) in points.iter().zip(places) {
        near(point.x, left + x * WIDE, &format!("{master}: point {}'s x", point.index));
        near(point.y, bottom + y * HIGH, &format!("{master}: point {}'s y", point.index));
    }

    let listed = handles(s, id);
    assert_eq!(listed.len(), pair.handles_mm.len(), "{master}");
    for (handle, (x, y)) in listed.iter().zip(pair.handles_mm) {
        near(number(handle, "local_x"), x * MM, &format!("{master}: a handle's own x"));
        near(number(handle, "local_y"), y * MM, &format!("{master}: a handle's own y"));
        near(number(handle, "x"), left + x * MM, &format!("{master}: a handle's x on the page"));
        near(number(handle, "y"), up_the_page(y * MM), &format!("{master}: a handle's y on the page"));
    }

    // The text block: 45 by 24 mm, its pin 18 mm up the shape's own frame, and the word upright.
    near(cell(s, id, "TxtPinY"), 18.0 * MM, &format!("{master}: TxtPinY"));
    near(cell(s, id, "TxtAngle"), 0.0, &format!("{master}: TxtAngle"));
    let ((x, y), direction, (width, height)) = text_block(s, id);
    near(x, left + 37.5 * MM, &format!("{master}: the text block's x"));
    near(y, up_the_page(18.0 * MM), &format!("{master}: the text block's middle on the page"));
    near(direction, 0.0, &format!("{master}: the word is upright"));
    near(width, 45.0 * MM, &format!("{master}: the text block's width"));
    near(height, 24.0 * MM, &format!("{master}: the text block's height"));

    if pair.curved {
        near(cell(s, id, "User.Fold1Pcnt"), 0.325, &format!("{master}: Fold1Pcnt"));
        near(cell(s, id, "User.Fold2Pcnt"), 0.2, &format!("{master}: Fold2Pcnt"));
        let path = run(s, "sheet.cell", json!({"id": id, "cell": "User.PntOnPath"})).to_string();
        assert!(path.contains("0.7728") && path.contains("0.2094"), "{master}: PntOnPath, {path}");
    }
}

/// The Up masters hold the measured box, text block, handles, points and `User` rows, and no flip.
#[test]
fn the_up_ribbons_hold_the_measured_text_block_controls_and_points() {
    for pair in &PAIRS {
        let mut s = metric();
        let id = dropped(&mut s, pair.up, (4.0, 6.0));
        holds_the_vector(&mut s, id, pair, false);
    }
}

fn master_shape(doc: &Document, id: u32) -> Shape {
    let page_shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    (**doc.master(page_shape.master.unwrap()).unwrap().shapes.get(0).unwrap()).clone()
}

/// A Down master dropped on a blank metric page holds `FlipY` 1, so its points, handles and text block stand turned over on the page, and every other cell of its Up master.
#[test]
fn a_down_ribbon_is_its_up_ribbon_with_flip_y_on_the_root() {
    for pair in &PAIRS {
        let mut s = metric();
        let up = dropped(&mut s, pair.up, (4.0, 8.0));
        let down = dropped(&mut s, pair.down, (4.0, 5.0));
        holds_the_vector(&mut s, down, pair, true);

        let doc = s.document().unwrap();
        let (a, b) = (master_shape(doc, up), master_shape(doc, down));
        let mut a_sheet = (*a.sheet).clone();
        let mut b_sheet = (*b.sheet).clone();
        let flip = |sheet: &mut diacraft_doc::Sheet| sheet.cells.remove(&CellName::new("FlipY")).and_then(|c| c.value.and_then(|v| v.number()));
        assert_eq!((flip(&mut a_sheet), flip(&mut b_sheet)), (Some(0.0), Some(1.0)), "{}", pair.down);
        assert_eq!(a_sheet, b_sheet, "{}: the group's other cells", pair.down);
        assert_eq!(a.children.len(), 1, "{}: one member", pair.up);
        assert_eq!(b.children.len(), 1, "{}: one member", pair.down);
        for (x, y) in a.children.iter().zip(b.children.iter()) {
            assert_eq!(x.sheet, y.sheet, "{}: the member's cells", pair.down);
        }
    }
}

/// Drawn, the tails of a Down Ribbon show above the front panel and the word is on the panel, at 0.4 of the height; an Up Ribbon's word is at 0.6 and its tails hang below.
#[test]
fn a_down_ribbon_draws_its_tails_above_the_panel_and_the_word_on_it() {
    for pair in &PAIRS {
        for (master, down) in [(pair.up, false), (pair.down, true)] {
            let mut s = metric();
            let id = dropped(&mut s, master, (4.0, 6.0));
            let (left, bottom) = corner(&s, id);
            let place = |(x, y): (f64, f64)| (left + x * WIDE, bottom + y * HIGH);
            let blank = [255, 255, 255];

            let bare = Picture::of(&s);
            let probe = place(pair.tail_only_down);
            assert_eq!(bare.at(probe.0, probe.1) != blank, down, "{master}: a tail at {:?} of the box", pair.tail_only_down);
            let mirrored = place((pair.tail_only_down.0, 1.0 - pair.tail_only_down.1));
            assert_eq!(bare.at(mirrored.0, mirrored.1) != blank, !down, "{master}: and none at the mirrored place");

            run(&mut s, "shape.set_text", json!({"id": id, "text": "HHHHHH"}));
            // Between the outlines of the panel and its bows, which lie at or beyond 0.2 and 0.8 of the height, only the word is dark.
            let (y, count) = Picture::of(&s).dark_middle((left + 0.3 * WIDE, left + 0.7 * WIDE), (bottom + 0.27 * HIGH, bottom + 0.73 * HIGH));
            assert!(count > 100, "{master}: the word is drawn ({count} dark pixels)");
            let want = bottom + if down { 0.4 } else { 0.6 } * HIGH;
            assert!((y - want).abs() < 0.06 * HIGH, "{master}: the word's middle is at {} of the height", (y - bottom) / HIGH);
        }
    }
}

/// Dropped, labelled, saved and read again as `file`: the flip is kept, the picture and the points are the same, and the word is still at 0.4 of the height.
fn reads_back_turned(pair: &Pair, file: &str) {
    let what = format!("{} {file}", pair.down);
    let mut s = metric();
    let id = dropped(&mut s, pair.down, (4.0, 6.0));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Title"}));
    let dir = Dir::new();
    let path = dir.path(file);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path": path}));
    let read = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let frame = shape_frame(again.document().unwrap(), page_of(&again), read).unwrap();
    assert!(frame.flip_y && !frame.flip_x, "{what}: the flip is kept");
    assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &what);
    let (_, bottom) = corner(&again, read);
    let ((_, y), direction, _) = text_block(&mut again, read);
    near(y, bottom + 0.4 * HIGH, &format!("{what}: the word's middle"));
    near(direction, 0.0, &format!("{what}: the word is upright"));
}

#[test]
fn a_down_ribbon_reads_back_from_vsdx_and_diacraft_files_turned_over() {
    for pair in &PAIRS {
        reads_back_turned(pair, "a.vsdx");
        reads_back_turned(pair, "a.diacraft");
    }
}

#[test]
fn a_down_ribbon_reads_back_from_an_odg_file_turned_over() {
    for pair in &PAIRS {
        reads_back_turned(pair, "a.odg");
    }
}
