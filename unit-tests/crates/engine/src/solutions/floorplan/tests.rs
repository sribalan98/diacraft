//! The floor-plan behaviours against and the rules of the Building Plan specs they build (item 5),
//! through the commands a person's program runs, on a metric page at 1:100 as the Floor Plan template has it. Lengths here are millimetres of the drawing unless they say otherwise.

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, FormulaSlot, Owner, Resolver, SheetRef};
use serde_json::{Value, json};

use super::kinds::{DIMENSIONS, FIXTURES, OPENINGS, SLABS, SPACES, WALLS};
use crate::Session;
use crate::draw::Reader;
use crate::stencil::find_master;

/// Drawing inches to a paper inch on the page at 1:100.
const SCALE: f64 = 100.0;
/// Millimetres a test allows a length to be out by.
const NEAR_MM: f64 = 1.0e-3;

// ---- round trips ---------------------------------------------------------------------------------------------------------------------

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

type P = (f64, f64);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-floorplan-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A metric drawing at 1:100 with the stencils the tests drop from open.
fn plan() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    for stencil in ["walls-shell-structure", "walls-doors-windows", "electrical-telecom", "space-plan-resources"] {
        run(&mut s, "stencil.open", json!({"id": stencil}));
    }
    s
}

/// Millimetres of the drawing as paper inches, which the commands take.
fn paper(mm: f64) -> f64 {
    mm / 25.4 / SCALE
}

fn mm(inches: f64) -> f64 {
    inches * 25.4
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id: {answer}"))).unwrap()
}

/// Drops a master at a place of the drawing (millimetres).
fn drop_at(s: &mut Session, stencil: &str, master: &str, at: P) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": paper(at.0), "y": paper(at.1)})))
}

/// A Wall of Walls, Shell and Structure from `b` to `e` (millimetres).
fn wall(s: &mut Session, b: P, e: P) -> u32 {
    let id = drop_at(s, "walls-shell-structure", "walls-shell-structure.wall", ((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0));
    run(s, "shape.set_end", json!({"id": id, "end": "begin", "x": paper(b.0), "y": paper(b.1)}));
    run(s, "shape.set_end", json!({"id": id, "end": "end", "x": paper(e.0), "y": paper(e.1)}));
    id
}

/// A cell of a shape of page 1 as a number (inches for a length, radians for an angle).
fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("{cell} of {id} holds no number"))
}

/// The formula a shape's own cell holds, if any.
fn formula(s: &Session, id: u32, cell: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id)?;
    match &doc.shape(&at)?.sheet.cell(cell)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

fn pin_mm(s: &Session, id: u32) -> P {
    (mm(number(s, id, "PinX")), mm(number(s, id, "PinY")))
}

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= NEAR_MM, "{what}: {a} is not {b}");
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, crate::history::History::undo_len)
}

/// The stretches the wall draws of its own outline, in its frame (millimetres), or `None` while it keeps the master's drawing.
fn own_outline(s: &Session, id: u32) -> Option<Vec<(P, P)>> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    // The Wall's master draws its band in the sections 0 and 1: the outline is the section after them.
    let section = shape.sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry" && sec.ix.is_some_and(|ix| ix >= 2))?;
    let value =
        |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let mut out = Vec::new();
    let mut pen: Option<P> = None;
    for row in section.rows.iter() {
        let p = (mm(value(row, "X")), mm(value(row, "Y")));
        if row.row_type.as_deref() == Some("LineTo") {
            out.push((pen.unwrap(), p));
        }
        pen = Some(p);
    }
    Some(out)
}

/// The same stretches on the page (millimetres).
fn outline_on_page(s: &Session, id: u32) -> Vec<(P, P)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let pose = Reader::new(doc).pose(&SheetRef::Shape(at));
    let up = |p: P| {
        let q = pose.up((p.0 / 25.4, p.1 / 25.4));
        (mm(q.0), mm(q.1))
    };
    own_outline(s, id).unwrap_or_else(|| panic!("wall {id} draws the master's band")).into_iter().map(|(a, b)| (up(a), up(b))).collect()
}

/// Whether the page point `p` (millimetres) is inside the band of wall `id`, by more than a hundredth of a millimetre.
fn strictly_in_band(s: &Session, id: u32, p: P) -> bool {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let pose = Reader::new(doc).pose(&SheetRef::Shape(at));
    let (x, y) = pose.down((p.0 / 25.4, p.1 / 25.4));
    let (x, y, w, h) = (mm(x), mm(y), mm(number(s, id, "Width")), mm(number(s, id, "Height")));
    let e = 0.01;
    x > e && x < w - e && y > e && y < h - e
}

/// Whether a stretch of `a`'s outline runs inside `b`'s band.
fn crosses(s: &Session, a: u32, b: u32) -> Option<(P, P)> {
    outline_on_page(s, a).into_iter().find(|(p, q)| {
        (1..100).any(|k| {
            let t = f64::from(k) / 100.0;
            strictly_in_band(s, b, (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t))
        })
    })
}

/// The text a shape shows, its fields' text in their places.
fn shown(s: &Session, id: u32) -> String {
    let view = crate::draw::text_view(s.document().unwrap(), 1, id).unwrap_or_else(|| panic!("no text view of {id}"));
    let mut text = view.chars.clone();
    for field in view.fields.iter().rev() {
        let at = text.char_indices().nth(field.at).map_or(text.len(), |(i, _)| i);
        text.insert_str(at, &field.text);
    }
    text
}

fn drawn_length(stretches: &[(P, P)]) -> f64 {
    stretches.iter().map(|(p, q)| (q.0 - p.0).hypot(q.1 - p.1)).sum()
}

/// Whether a shape's cell names the shape `wall` in its formula.
fn names(s: &Session, id: u32, cell: &str, wall: u32) -> bool {
    formula(s, id, cell).is_some_and(|f| f.contains(&format!("Sheet.{wall}!")))
}

// ---- the masters this module knows ---------------------------------------------------------------------------------------------------

#[test]
fn every_master_the_floor_plan_names_is_a_built_in_master_and_the_walls_and_dimensions_are_drawn_along_a_line() {
    for id in WALLS.iter().chain(&OPENINGS).chain(&FIXTURES).chain(&SPACES).chain(&SLABS).chain(&DIMENSIONS) {
        let spec = find_master(id).unwrap_or_else(|| panic!("{id} is no built-in master"));
        let one_d = WALLS.contains(id) || DIMENSIONS.contains(id);
        assert_eq!(spec.is_fixed_1d(), one_d, "{id}");
    }
}

/// A Wall 3 m long at 45 degrees from (2000, 2000), and its middle.
fn wall_at_45(s: &mut Session) -> (u32, P) {
    let (b, k) = ((2000.0, 2000.0), 3000.0 * std::f64::consts::FRAC_1_SQRT_2);
    let e = (b.0 + k, b.1 + k);
    (wall(s, b, e), ((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0))
}

#[test]
fn maps_common_v4_a_door_dropped_on_the_middle_of_a_wall_at_45_degrees_turns_glues_takes_its_thickness_and_opens_the_band() {
    let mut s = plan();
    let (w, middle) = wall_at_45(&mut s);
    near(mm(number(&s, w, "Width")), 3000.0, "the wall's length");
    near(mm(number(&s, w, "Height")), 100.0, "the wall's thickness");
    let steps = undo_steps(&s);
    let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", middle);
    assert_eq!(undo_steps(&s), steps + 1, "the drop is one undo step");
    assert!((number(&s, door, "Angle") - std::f64::consts::FRAC_PI_4).abs() < 1e-9, "the door turned to the wall: {}", number(&s, door, "Angle"));
    near(mm(number(&s, door, "Height")), 100.0, "the door takes the wall's thickness");
    near(mm(number(&s, door, "Width")), 900.0, "the door keeps its width");
    let pin = pin_mm(&s, door);
    near(pin.0, middle.0, "the door's pin x");
    near(pin.1, middle.1, "the door's pin y");
    for cell in ["PinX", "PinY", "Angle", "Height"] {
        assert!(names(&s, door, cell, w), "the door's {cell} is held by the wall: {:?}", formula(&s, door, cell));
    }
    // The band is open across the door's 900 mm, from 1050 to 1950 mm along the wall, and closed at its two edges.
    let outline = own_outline(&s, w).expect("the wall draws its own outline");
    for (p, q) in &outline {
        let (lo, hi) = (p.0.min(q.0), p.0.max(q.0));
        let across = (q.0 - p.0).abs() <= NEAR_MM;
        assert!(across || hi <= 1050.0 + NEAR_MM || lo >= 1950.0 - NEAR_MM, "a line runs across the door: {p:?} to {q:?}");
    }
    for (side, y) in [("right", 0.0), ("left", 100.0)] {
        let along: f64 = outline.iter().filter(|(p, q)| (p.1 - y).abs() < NEAR_MM && (q.1 - y).abs() < NEAR_MM).map(|(p, q)| (q.0 - p.0).abs()).sum();
        near(along, 2100.0, &format!("the {side} side drawn either side of the door"));
    }
    let jambs = outline.iter().filter(|(p, q)| (q.0 - p.0).abs() <= NEAR_MM && [1050.0, 1950.0].iter().any(|x| (p.0 - x).abs() < NEAR_MM)).count();
    assert_eq!(jambs, 2, "{outline:?}");
}

#[test]
fn wss_r10_the_door_moves_with_its_wall_and_the_wall_closes_again_when_the_door_goes() {
    let mut s = plan();
    let (w, middle) = wall_at_45(&mut s);
    let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", middle);
    run(&mut s, "shape.move", json!({"ids": [w], "dx": paper(1000.0), "dy": paper(-500.0)}));
    let pin = pin_mm(&s, door);
    near(pin.0, middle.0 + 1000.0, "the door went with the wall");
    near(pin.1, middle.1 - 500.0, "the door went with the wall");
    assert!(own_outline(&s, w).is_some(), "the wall is still open where the door is");
    // Moved along the wall, the door slides in it; moved off it, the door lets go and keeps where it was put.
    let way = std::f64::consts::FRAC_1_SQRT_2;
    run(&mut s, "shape.move", json!({"ids": [door], "dx": paper(500.0 * way), "dy": paper(500.0 * way)}));
    assert!(names(&s, door, "PinX", w), "moved along the wall the door is still in it");
    near(pin_mm(&s, door).0, middle.0 + 1000.0 + 500.0 * way, "the door slid along the wall");
    run(&mut s, "shape.move", json!({"ids": [door], "dx": paper(3000.0), "dy": 0.0}));
    for cell in ["PinX", "PinY", "Angle", "Height"] {
        assert!(!names(&s, door, cell, w), "the door let go of the wall: {cell} {:?}", formula(&s, door, cell));
    }
    near(mm(number(&s, door, "Height")), 100.0, "a door let go keeps its height");
    assert!(own_outline(&s, w).is_none(), "the wall with no door is drawn as its master is");
}

#[test]
fn wss_r10_reverse_left_right_and_in_out_mirror_the_leaf_and_flip_wall_mirrors_the_band_each_in_one_undo_step() {
    let mut s = plan();
    let w = wall(&mut s, (2000.0, 2000.0), (5000.0, 2000.0));
    let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", (3500.0, 2000.0));
    for (row, cell) in [("ReverseLeftRightOpening", "FlipX"), ("ReverseInOutOpening", "FlipY")] {
        let steps = undo_steps(&s);
        run(&mut s, "shape.run_action", json!({"id": door, "page": 1, "row": row}));
        assert_eq!(number(&s, door, cell), 1.0, "{row}");
        assert_eq!(undo_steps(&s), steps + 1, "{row}");
    }
    // A wall centred on its line is the same flipped: no change, no undo step.
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": w, "page": 1, "row": "FlipWallonReferenceLine"}));
    assert_eq!(answer["changed"], false, "{answer}");
    assert_eq!(undo_steps(&s), steps);
    // A wall whose band lies on the left of its line has it on the right after the flip, its ends where they were; the door in it goes with the band.
    run(&mut s, "sheet.set_cell", json!({"id": w, "page": 1, "cell": "LocPinY", "formula": "0"}));
    near(pin_mm(&s, door).1, 2050.0, "the door is in the band's middle");
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": w, "page": 1, "row": "FlipWallonReferenceLine"}));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(undo_steps(&s), steps + 1);
    near(mm(number(&s, w, "LocPinY")), 100.0, "the line is the band's other side");
    near(mm(number(&s, w, "BeginY")), 2000.0, "the begin stays");
    near(mm(number(&s, w, "EndX")), 5000.0, "the end stays");
    near(pin_mm(&s, door).1, 1950.0, "the door went with the band");
}

#[test]
fn maps_door_3_a_door_whose_wall_is_deleted_keeps_where_it_is() {
    let mut s = plan();
    let w = wall(&mut s, (2000.0, 2000.0), (5000.0, 2000.0));
    let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", (3000.0, 2000.0));
    run(&mut s, "shape.delete", json!({"ids": [w]}));
    let pin = pin_mm(&s, door);
    near(pin.0, 3000.0, "the door stays");
    near(pin.1, 2000.0, "the door stays");
    assert!(number(&s, door, "Angle").abs() < 1e-9);
    for cell in ["PinX", "PinY", "Angle", "Height"] {
        assert!(!names(&s, door, cell, w), "{cell} names a wall that went: {:?}", formula(&s, door, cell));
    }
}

#[test]
fn wss_r9_two_walls_at_a_corner_draw_one_outline_and_no_line_across_each_other() {
    let mut s = plan();
    let a = wall(&mut s, (2000.0, 2000.0), (5000.0, 2000.0));
    let b = wall(&mut s, (5000.0, 2000.0), (5000.0, 4000.0));
    assert_eq!(crosses(&s, a, b), None, "a line of the first wall runs inside the second");
    assert_eq!(crosses(&s, b, a), None, "a line of the second wall runs inside the first");
    let mut all = outline_on_page(&s, a);
    all.extend(outline_on_page(&s, b));
    // The L's outline: 3 m and 2 m, each with half the thickness past the corner, once round.
    near(drawn_length(&all), 2.0 * 3050.0 + 2.0 * 2050.0, "the corner's outline is drawn once");
    let lone = wall(&mut s, (2000.0, 8000.0), (5000.0, 8000.0));
    assert!(own_outline(&s, lone).is_none(), "a wall that meets no other keeps the master's drawing");
}

#[test]
fn wdw_r9_two_walls_at_a_t_draw_one_outline_and_no_line_across_each_other() {
    let mut s = plan();
    let a = wall(&mut s, (2000.0, 6000.0), (8000.0, 6000.0));
    let id = drop_at(&mut s, "walls-doors-windows", "walls-doors-windows.wall", (5000.0, 7500.0));
    run(&mut s, "shape.set_end", json!({"id": id, "end": "begin", "x": paper(5000.0), "y": paper(6000.0)}));
    run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": paper(5000.0), "y": paper(9000.0)}));
    let b = id;
    assert_eq!(crosses(&s, a, b), None, "a line of the wall runs inside the stem");
    assert_eq!(crosses(&s, b, a), None, "a line of the stem runs inside the wall");
    let mut all = outline_on_page(&s, a);
    all.extend(outline_on_page(&s, b));
    near(drawn_length(&all), 2.0 * 6000.0 + 2.0 * 100.0 + 2.0 * 2950.0 + 100.0 - 100.0, "the T's outline is drawn once");
    // Moved away, the stem and the wall are two plain walls again.
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": paper(1000.0)}));
    assert!(own_outline(&s, a).is_none() && own_outline(&s, b).is_none());
}

#[test]
fn wss_r9_the_length_of_a_wall_is_what_the_size_readouts_give_and_follows_a_resize() {
    let mut s = plan();
    let w = wall(&mut s, (2000.0, 2000.0), (5000.0, 2000.0));
    let placed = run(&mut s, "shape.placement", json!({"ids": [w], "page": 1}));
    assert!(placed.to_string().contains("\"one_d\":true"), "{placed}");
    let width = placed["shapes"][0]["width"].as_f64().unwrap_or_else(|| panic!("{placed}"));
    assert!((width - paper(3000.0)).abs() < 1e-9, "the length the Size and Position pane shows: {placed}");
    run(&mut s, "shape.set_end", json!({"id": w, "end": "end", "x": paper(6000.0)}));
    near(mm(number(&s, w, "Width")), 4000.0, "the length follows the end");
}

#[test]
fn et_r9_a_socket_outlet_dropped_on_a_wall_at_30_degrees_turns_to_it_and_glues() {
    let mut s = plan();
    let (b, angle) = ((3000.0, 3000.0), 30.0_f64.to_radians());
    let e = (b.0 + 3000.0 * angle.cos(), b.1 + 3000.0 * angle.sin());
    let w = wall(&mut s, b, e);
    let middle = ((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0);
    let socket = drop_at(&mut s, "electrical-telecom", "electrical-telecom.socket-outlet", middle);
    assert!((number(&s, socket, "Angle") - angle).abs() < 1e-9, "turned to the wall: {}", number(&s, socket, "Angle"));
    assert!(names(&s, socket, "PinX", w) && names(&s, socket, "Angle", w));
    // Against the band's left side: the pin is out from the line by half the band and half the socket.
    let (pin, out) = (pin_mm(&s, socket), 50.0 + mm(number(&s, socket, "Height")) / 2.0);
    near(pin.0, middle.0 - angle.sin() * out, "the socket's pin x");
    near(pin.1, middle.1 + angle.cos() * out, "the socket's pin y");
    // A fixture dropped on the line of a wall drawn the other way is on that wall's left-hand side too: turned half a turn from it, out from the line the other way.
    let other = wall(&mut s, (9000.0, 9000.0), (9000.0, 6000.0));
    let turned = drop_at(&mut s, "electrical-telecom", "electrical-telecom.socket-outlet", (9000.0, 7500.0));
    near(pin_mm(&s, turned).0, 9000.0 + out, "on the left-hand side of a wall drawn downwards");
    assert!(
        (number(&s, turned, "Angle") + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "turned to the wall drawn downwards: {}",
        number(&s, turned, "Angle")
    );
    assert!(names(&s, turned, "PinX", other));
    run(&mut s, "shape.rotate", json!({"ids": [w], "by": 15.0}));
    assert!((number(&s, socket, "Angle") - 45.0_f64.to_radians()).abs() < 1e-9, "the socket turns with the wall");
}

// ----, the spaces' menu ---------------------------------------------------------------------------------------------------------

#[test]
fn rs_r9_auto_size_fills_the_room_four_walls_close_round_the_space() {
    let mut s = plan();
    let corners = [(2000.0, 2000.0), (6000.0, 2000.0), (6000.0, 5000.0), (2000.0, 5000.0)];
    for k in 0..4 {
        wall(&mut s, corners[k], corners[(k + 1) % 4]);
    }
    let space = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.space", (3000.0, 3000.0));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": space, "page": 1, "row": "AutoSize"}));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(undo_steps(&s), steps + 1);
    near(mm(number(&s, space, "Width")), 3900.0, "the room's inner width");
    near(mm(number(&s, space, "Height")), 2900.0, "the room's inner depth");
    let pin = pin_mm(&s, space);
    near(pin.0, 4000.0, "the room's middle");
    near(pin.1, 3500.0, "the room's middle");
    // A space no walls close round is left as it is.
    let outside = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.space", (12000.0, 12000.0));
    let answer = run(&mut s, "shape.run_action", json!({"id": outside, "page": 1, "row": "AutoSize"}));
    assert_eq!(answer["changed"], false, "{answer}");
}

/// Two 3 m spaces, the second 2 m right of the first: they overlap 1 m.
fn two_spaces(s: &mut Session) -> (u32, u32) {
    let a = drop_at(s, "walls-shell-structure", "walls-shell-structure.space", (3000.0, 3000.0));
    let b = drop_at(s, "walls-shell-structure", "walls-shell-structure.space", (5000.0, 3000.0));
    near(mm(number(s, a, "Width")), 3000.0, "a space at 1:100");
    (a, b)
}

#[test]
fn rs_r9_union_subtract_and_intersect_of_two_spaces_each_in_one_undo_step() {
    for (row, width, x, kept) in [("Union", 5000.0, 4000.0, false), ("Subtract", 2000.0, 2500.0, true), ("Intersect", 1000.0, 4000.0, true)] {
        let mut s = plan();
        let (a, b) = two_spaces(&mut s);
        let steps = undo_steps(&s);
        run(&mut s, "shape.run_action", json!({"id": a, "page": 1, "row": row}));
        assert_eq!(undo_steps(&s), steps + 1, "{row}");
        near(mm(number(&s, a, "Width")), width, row);
        near(mm(number(&s, a, "Height")), 3000.0, row);
        near(pin_mm(&s, a).0, x, row);
        assert_eq!(s.document().unwrap().find_shape(Owner::Page(1), b).is_some(), kept, "{row}: the other space");
        let data = run(&mut s, "shapedata.list", json!({"id": a, "page": 1}));
        assert!(data["fields"].as_array().is_some_and(|f| !f.is_empty()), "{row}: the space keeps its data");
    }
    // With nothing overlapping it, the item changes nothing.
    let mut s = plan();
    let lone = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.space", (3000.0, 3000.0));
    let answer = run(&mut s, "shape.run_action", json!({"id": lone, "page": 1, "row": "Union"}));
    assert_eq!(answer["changed"], false, "{answer}");
}

// ---- dimensions (item 5) ------------------------------------------------------------------------------------------------------

#[test]
fn maps_dim_add_a_dimension_ties_one_to_the_wall_and_a_length_typed_into_it_resizes_the_wall() {
    let mut s = plan();
    let w = wall(&mut s, (2000.0, 2000.0), (5000.0, 2000.0));
    let steps = undo_steps(&s);
    run(&mut s, "shape.run_action", json!({"id": w, "page": 1, "row": "AddaDimension"}));
    assert_eq!(undo_steps(&s), steps + 1, "Add a Dimension is one undo step");
    let doc = s.document().unwrap();
    let dim = doc.page(1).unwrap().shapes.iter().map(|sh| sh.id).max().unwrap();
    assert_ne!(dim, w);
    for cell in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert!(names(&s, dim, cell, w), "the dimension's {cell} is tied to the wall: {:?}", formula(&s, dim, cell));
    }
    near(mm(number(&s, dim, "Width")), 3000.0, "the dimension measures the wall");
    assert!(mm(number(&s, dim, "BeginY")) > 2050.0, "the dimension is out from the wall");
    let text = shown(&s, dim);
    assert!(text.contains("3000"), "the dimension shows the length: {text}");
    let steps = undo_steps(&s);
    run(&mut s, "shape.set_text", json!({"id": dim, "page": 1, "text": "4 m"}));
    assert_eq!(undo_steps(&s), steps + 1, "typing the length is one undo step");
    near(mm(number(&s, w, "Width")), 4000.0, "the wall took the length typed");
    near(mm(number(&s, w, "BeginX")), 2000.0, "the wall's begin stays");
    near(mm(number(&s, dim, "Width")), 4000.0, "the dimension follows the wall");
    let text = shown(&s, dim);
    assert!(text.contains("4000"), "the dimension shows the new length: {text}");
    // Text that is no length is the dimension's text.
    run(&mut s, "shape.set_text", json!({"id": dim, "page": 1, "text": "north wall"}));
    near(mm(number(&s, w, "Width")), 4000.0, "words are no length");
}

#[test]
fn a_door_in_a_wall_is_saved_and_read_back_in_each_format() {
    for format in ["diacraft", "vsdx", "odg"] {
        let mut s = plan();
        let (w, middle) = wall_at_45(&mut s);
        let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", middle);
        let outline = own_outline(&s, w).unwrap();
        let dir = Dir::new();
        let path = dir.path(&format!("plan.{format}"));
        if let Err(why) = s.execute("file.save_as", &json!({"path": path})) {
            // A refusal in words is allowed; a silent loss is not.
            assert!(!why.to_string().trim().is_empty(), "{format}");
            continue;
        }
        let mut back = Session::new();
        run(&mut back, "file.open", json!({"path": path}));
        let pin = pin_mm(&back, door);
        near(pin.0, middle.0, format);
        near(pin.1, middle.1, format);
        assert!((number(&back, door, "Angle") - std::f64::consts::FRAC_PI_4).abs() < 1e-6, "{format}");
        near(mm(number(&back, door, "Height")), 100.0, format);
        let back_outline = own_outline(&back, w).unwrap_or_else(|| panic!("{format}: the wall lost its opening"));
        assert_eq!(back_outline.len(), outline.len(), "{format}");
        if format != "odg" {
            assert!(names(&back, door, "PinX", w), "{format}: the door is still held by the wall");
        }
    }
}

/// Union does not take in or replace a space whose geometry it cannot read: it is refused in words and every section is kept.
#[test]
fn union_is_refused_for_a_space_with_a_section_of_more_rows_than_an_area_is_read_from() {
    use diacraft_doc::{Cell, CellName, Row, Section, Value as CellValue};
    for crowded in [0, 1] {
        let mut s = plan();
        let (a, b) = two_spaces(&mut s);
        let victim = [a, b][crowded];
        s.edit("test: a crowded section", move |d| {
            let at = d.find_shape(Owner::Page(1), victim).unwrap();
            let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = std::sync::Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
            let mut section = Section::new("Geometry", Some(5));
            for flag in ["NoFill", "NoLine", "NoShow"] {
                section.put_cell(&CellName::new(flag), Cell::constant(CellValue::from_text("0"))).unwrap();
            }
            for n in 1..=4_097_u32 {
                let kind = if n == 1 { "MoveTo" } else { "LineTo" };
                let mut row = Row { ix: Some(n), row_type: Some(std::sync::Arc::from(kind)), ..Row::default() };
                row.put_cell(&CellName::new("X"), Cell::constant(CellValue::from_text(&f64::from(n % 7).to_string()))).unwrap();
                row.put_cell(&CellName::new("Y"), Cell::constant(CellValue::from_text(&f64::from(n % 5).to_string()))).unwrap();
                section.append_row(std::sync::Arc::new(row));
            }
            std::sync::Arc::make_mut(&mut shape.sheet).sections.push(std::sync::Arc::new(section));
            Ok(())
        })
        .unwrap();
        let before = s.document().cloned();
        let e = s.execute("shape.run_action", &json!({"id": a, "page": 1, "row": "Union"})).unwrap_err().to_string();
        assert!(e.contains("Geometry") && e.contains("rows") && e.contains(&victim.to_string()) && e.contains("nothing was changed"), "{e}");
        assert_eq!(s.document().cloned(), before, "the sections and the other space are kept");
    }
}

/// The rules that follow an edit of a wall or a door (`follow`) read the floor-plan shapes of the page: each shape is looked up on the page a bounded
/// number of times, so an edit of one door on a page of a file that holds thousands of doors costs what the page holds and not the doors times the page.
#[test]
fn an_edit_of_one_door_on_a_page_of_many_doors_looks_each_shape_of_the_page_up_a_bounded_number_of_times() {
    const COPIES: u32 = 1_500;
    let mut s = plan();
    wall(&mut s, (0.0, 0.0), (8_000.0, 0.0));
    let door = drop_at(&mut s, "walls-doors-windows", "walls-doors-windows.door", (4_000.0, 0.0));
    let mut before = s.document().unwrap().clone();
    let at = before.find_shape(Owner::Page(1), door).unwrap();
    let shape: diacraft_doc::Shape = (**before.shape(&at).unwrap()).clone();
    let page = crate::draw::page_mut(&mut before, 1).unwrap();
    for k in 0..COPIES {
        let mut copy = shape.clone();
        copy.id = 100_000 + k;
        page.push_shape(std::sync::Arc::new(copy));
    }
    let shapes = u64::try_from(before.page(1).unwrap().shapes.len()).unwrap();
    // The edit: the first door is written again, as a move of it writes it.
    let mut after = before.clone();
    let _ = crate::draw::shape_mut(&mut after, 1, &at.path).unwrap();
    diacraft_doc::work::reset();
    super::follow(&mut after, &before).unwrap();
    let visits = diacraft_doc::work::finds_visited();
    let linear = 64 * shapes;
    assert!(
        visits <= linear,
        "the rules after an edit of one door of {} on a page of {shapes} shapes visited {visits} shapes looking them up, more than {linear}",
        COPIES + 1
    );
}

// ---- when the walls are drawn again ------------------------------------------------------------------------------------------------

#[test]
fn a_door_given_another_text_leaves_the_walls_as_drawn() {
    let mut s = plan();
    wall(&mut s, (0.0, 0.0), (4000.0, 0.0));
    let door = drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", (2000.0, 0.0));
    let drawn_again = |before: &diacraft_doc::Document, s: &Session| {
        let after = s.document().unwrap();
        super::kinds::page_changed(after, before, 1, &super::kinds::masters_of(after))
    };
    let before = s.document().unwrap().clone();
    run(&mut s, "shape.set_text", json!({"id": door, "text": "D1", "page": 1}));
    assert!(!drawn_again(&before, &s), "nothing the walls are drawn from changed");
    let before = s.document().unwrap().clone();
    run(&mut s, "shape.move", json!({"ids": [door], "dx": paper(500.0), "dy": 0.0, "page": 1}));
    assert!(drawn_again(&before, &s), "the door opens its wall in another place");
}

#[test]
fn a_line_colour_given_to_one_wall_works_out_no_wall() {
    let mut s = plan();
    let first = wall(&mut s, (0.0, 0.0), (4000.0, 0.0));
    wall(&mut s, (0.0, 3000.0), (4000.0, 3000.0));
    crate::tally::draw::reset();
    run(&mut s, "shape.format", json!({"ids": [first], "line": "#cc0000", "page": 1}));
    assert_eq!(crate::tally::draw::walls_worked(), 0, "no wall is drawn from its line colour");
    crate::tally::draw::reset();
    run(&mut s, "shape.move", json!({"ids": [first], "dx": 0.0, "dy": paper(500.0), "page": 1}));
    assert_eq!(crate::tally::draw::walls_worked(), 2, "a wall moved draws the page's walls again");
}

#[test]
fn doors_pasted_onto_a_page_are_looked_for_in_one_walk_of_the_page_as_it_was() {
    let mut s = plan();
    wall(&mut s, (0.0, 0.0), (20_000.0, 0.0));
    let doors: Vec<u32> =
        (0..8).map(|k| drop_at(&mut s, "walls-shell-structure", "walls-shell-structure.door", (1000.0 + 2000.0 * f64::from(k), 0.0))).collect();
    run(&mut s, "edit.copy", json!({"ids": doors, "page": 1}));
    crate::tally::draw::reset();
    run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(crate::tally::draw::old_page_walks(), 1, "one walk for all eight doors");
}
