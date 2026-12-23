//! The eighteen decorative callout designs of `docs/design/decorative-sets/0.2.6/MANIFEST.md` (boards `callouts-01` and `callouts-02`), through the same commands as the fourteen basic
//! tiles. The table below is written from the manifest's recipe rows: the board and place of each design and the inks its drawing uses. The strokes are in logical pixels of the recipe (a pixel is
//! 1/96 inch): 2 for a contour and 1.5 for a leader where the recipe names none, 1 for a "thin" or "fine" guide rule, and the width the recipe states otherwise.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

const PX: f64 = 1.0 / 96.0;
const EPS: f64 = 1.0e-6;

const PAPER: &str = "#efe9dc";
const INK: &str = "#0b0b0c";
const TEAL: &str = "#007a8c";
const MIST: &str = "#c3dcd6";
const RUST: &str = "#ae6549";

const SPECS: [Spec; 18] = [
    spec("tern_whisper", "Tern Whisper", "callouts-01", 1, 1, &[PAPER], &[(TEAL, 2.0)], TEAL),
    spec("pebble_reply", "Pebble Reply", "callouts-01", 1, 2, &[MIST], &[(INK, 2.0)], INK),
    spec("reed_leader", "Reed Leader", "callouts-01", 1, 3, &[TEAL], &[(INK, 1.5), (INK, 1.0)], INK),
    spec("salt_bracket", "Salt Bracket", "callouts-01", 2, 1, &[RUST], &[(INK, 3.0), (INK, 1.0)], INK),
    spec("folded_husk", "Folded Husk", "callouts-01", 2, 2, &[PAPER, RUST], &[(INK, 2.0)], INK),
    spec("lantern_pin", "Lantern Pin", "callouts-01", 2, 3, &[TEAL, PAPER, INK], &[(INK, 1.5)], INK),
    spec("quay_elbow", "Quay Elbow", "callouts-01", 3, 1, &[PAPER], &[(TEAL, 2.0)], TEAL),
    spec("shell_murmur", "Shell Murmur", "callouts-01", 3, 2, &[PAPER], &[(TEAL, 2.0)], TEAL),
    spec("tide_pennant", "Tide Pennant", "callouts-01", 3, 3, &[TEAL, INK], &[(INK, 1.5)], PAPER),
    spec("ink_spur", "Ink Spur", "callouts-02", 1, 1, &[INK], &[(PAPER, 1.0)], PAPER),
    spec("mooring_tag", "Mooring Tag", "callouts-02", 1, 2, &[MIST, TEAL, PAPER], &[(INK, 2.0), (TEAL, 2.0)], INK),
    spec("split_sprig", "Split Sprig", "callouts-02", 1, 3, &[RUST], &[(TEAL, 1.5), (INK, 1.0)], INK),
    spec("bay_aperture", "Bay Aperture", "callouts-02", 2, 1, &[PAPER], &[(INK, 2.0), (TEAL, 2.0), (TEAL, 1.5)], INK),
    spec("net_float", "Net Float", "callouts-02", 2, 2, &[PAPER], &[(RUST, 2.0), (INK, 1.5)], INK),
    spec("pearl_slip", "Pearl Slip", "callouts-02", 2, 3, &[PAPER, TEAL], &[(INK, 2.0), (INK, 1.0)], INK),
    spec("crease_flag", "Crease Flag", "callouts-02", 3, 1, &[RUST, PAPER], &[(INK, 1.5)], INK),
    spec("marsh_post", "Marsh Post", "callouts-02", 3, 2, &[PAPER, TEAL], &[(INK, 2.0)], INK),
    spec("cove_brace", "Cove Brace", "callouts-02", 3, 3, &[INK], &[(TEAL, 3.0), (INK, 1.5), (INK, 1.0)], INK),
];

/// The width and the height of the recipe's logical annotation, in inches.
const SIZE: (f64, f64) = (160.0 * PX, 90.0 * PX);

/// One design as the manifest gives it, and the drawing it comes to.
struct Spec {
    id: &'static str,
    name: &'static str,
    board: &'static str,
    row: u64,
    column: u64,
    /// The colours its filled paths are painted.
    fills: &'static [&'static str],
    /// The colour and the width, in logical pixels, of its strokes.
    lines: &'static [(&'static str, f64)],
    /// The colour of its text.
    text: &'static str,
}

/// A geometry section of one of the callout's parts, as painted: its points in the page's inches and what paints it.
#[derive(Clone, Debug)]
struct Path {
    filled: Option<String>,
    stroked: Option<(String, f64)>,
    /// `(row type, X, Y, A, B)` of each row, the coordinates in page inches (a relative cubic scaled by the part's box).
    rows: Vec<(String, f64, f64, f64, f64)>,
}

// ---- Quay Elbow, as the clarification has it -------------------------------------------------------------------------------------

/// A circle drawn: its centre, its radius in logical pixels and what paints it.
type Circle = ((f64, f64), f64, Path);

/// An open path of straight segments: its points, and the colour and width of its stroke.
type Open = (Vec<(f64, f64)>, (String, f64));

#[expect(clippy::too_many_arguments, reason = "a row of the manifest's table")]
const fn spec(
    id: &'static str,
    name: &'static str,
    board: &'static str,
    row: u64,
    column: u64,
    fills: &'static [&'static str],
    lines: &'static [(&'static str, f64)],
    text: &'static str,
) -> Spec {
    Spec { id, name, board, row, column, fills, lines, text }
}

/// The shape that holds the words of callout `c` on page `page`: the callout, or the member on top of a design that is a group.
fn words_on(s: &mut Session, page: u32, c: u32) -> u32 {
    u32::try_from(run(s, "callout.list", json!({"id": c, "page": page}))["text_shape"].as_u64().unwrap()).unwrap()
}

fn words(s: &mut Session, c: u32) -> u32 {
    words_on(s, 1, c)
}

fn made(s: &mut Session, params: Json) -> u32 {
    u32::try_from(run(s, "callout.insert", params)["id"].as_u64().unwrap()).unwrap()
}

/// A callout of `style` tied to nothing, in the middle of the page.
fn free(s: &mut Session, style: &str) -> u32 {
    made(s, json!({"style": style, "x": 4.0, "y": 5.0}))
}

/// The callout's shape on the first page and every shape inside it, each with the place of its cells.
fn parts(d: &Document, id: u32) -> Vec<(SheetRef, &Shape)> {
    parts_on(d, 1, id)
}

fn parts_on(d: &Document, page: u32, id: u32) -> Vec<(SheetRef, &Shape)> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    let mut out = Vec::new();
    let mut stack: Vec<ShapeRef> = vec![at];
    while let Some(at) = stack.pop() {
        let shape: &Shape = d.shape(&at).unwrap();
        for n in 0..shape.children.len() {
            stack.push(at.child(u32::try_from(n).unwrap()));
        }
        out.push((SheetRef::Shape(at), shape));
    }
    out
}

fn value(d: &Document, sheet: &SheetRef, addr: CellAddr) -> Option<(f64, String)> {
    let res = Resolver::new(d);
    let found = res.resolve(sheet, &addr)?;
    let held = found.value.cell.and_then(|c| c.value.as_ref())?;
    Some((held.number().unwrap_or(f64::NAN), held.text().to_ascii_lowercase()))
}

fn number(d: &Document, sheet: &SheetRef, name: &str) -> f64 {
    value(d, sheet, CellAddr::direct(name)).unwrap_or_else(|| panic!("no cell {name}")).0
}

/// Every geometry section of the callout and its members on the first page, in drawing order (the callout's own first, then its members').
fn paths(d: &Document, id: u32) -> Vec<Path> {
    paths_on(d, 1, id)
}

fn paths_on(d: &Document, page: u32, id: u32) -> Vec<Path> {
    let whole = parts_on(d, page, id);
    let origin = |sheet: &SheetRef| -> (f64, f64) {
        (number(d, sheet, "PinX") - number(d, sheet, "LocPinX"), number(d, sheet, "PinY") - number(d, sheet, "LocPinY"))
    };
    let at_page = origin(&whole[0].0);
    let mut out = Vec::new();
    // The callout itself is first; the stack gives its members last first, so they are read the other way round, in their order.
    let ordered = std::iter::once((0, &whole[0])).chain(whole.iter().skip(1).rev().map(|p| (1, p)));
    for (level, (sheet, shape)) in ordered {
        let offset = if level == 0 { at_page } else { (at_page.0 + origin(sheet).0, at_page.1 + origin(sheet).1) };
        let (w, h) = (number(d, sheet, "Width"), number(d, sheet, "Height"));
        let paint_fill = value(d, sheet, CellAddr::direct("FillPattern")).is_some_and(|(n, _)| n != 0.0);
        let paint_line = value(d, sheet, CellAddr::direct("LinePattern")).is_some_and(|(n, _)| n != 0.0);
        let fill = value(d, sheet, CellAddr::direct("FillForegnd")).map(|(_, t)| t);
        let line = value(d, sheet, CellAddr::direct("LineColor")).map(|(_, t)| t);
        let weight = value(d, sheet, CellAddr::direct("LineWeight")).map_or(0.0, |(n, _)| n);
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
            let flag = |name: &str| section.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0) != 0.0;
            if flag("NoShow") {
                continue;
            }
            let mut rows = Vec::new();
            for row in &section.rows {
                let kind = row.row_type.as_deref().unwrap_or("").to_owned();
                let key = RowKey::Ix(row.ix.unwrap_or(0));
                let get = |cell: &str| value(d, sheet, CellAddr::in_row("Geometry", section.ix, key.clone(), cell)).map_or(0.0, |(n, _)| n);
                let (x, y, a, b) = (get("X"), get("Y"), get("A"), get("B"));
                let (sx, sy) = if kind.starts_with("Rel") { (w, h) } else { (1.0, 1.0) };
                rows.push((kind, offset.0 + x * sx, offset.1 + y * sy, offset.0 + a * sx, offset.1 + b * sy));
            }
            out.push(Path {
                filled: (paint_fill && !flag("NoFill")).then(|| fill.clone().unwrap_or_default()),
                stroked: (paint_line && !flag("NoLine")).then(|| (line.clone().unwrap_or_default(), (weight / PX * 1000.0).round() / 1000.0)),
                rows,
            });
        }
    }
    out
}

fn tip(s: &mut Session, id: u32) -> (f64, f64) {
    let t = run(s, "callout.list", json!({"id": id}))["tip"].clone();
    (t[0].as_f64().unwrap(), t[1].as_f64().unwrap())
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS
}

/// The circles drawn: centre, radius in logical pixels, and what paints each.
fn circles(paths: &[Path]) -> Vec<((f64, f64), f64, Path)> {
    paths
        .iter()
        .flat_map(|p| {
            p.rows.iter().filter(|r| r.0 == "Ellipse").map(|r| ((r.1, r.2), (r.3 - r.1).hypot(r.4 - r.2) / PX, p.clone())).collect::<Vec<_>>()
        })
        .collect()
}

// ---- the list ---------------------------------------------------------------------------------------------------------------------

#[test]
fn the_gallery_lists_the_eighteen_decorative_designs_after_the_fourteen_basic_ones_with_their_names_and_board_places() {
    let mut s = blank_session();
    let answer = run(&mut s, "callout.styles", json!({}));
    let all = answer["styles"].as_array().unwrap();
    assert_eq!(all.len(), 32, "fourteen basic and eighteen decorative");
    assert!(all[..14].iter().all(|t| t["collection"] == "basic"), "the fourteen come first");
    assert_eq!(all[0]["id"], "text_line", "the first tile, which `callout.insert` takes by default, is the one it was");
    assert_eq!(all[13]["id"], "double_box");
    for (entry, want) in all[14..].iter().zip(&SPECS) {
        assert_eq!(entry["id"], want.id);
        assert_eq!(entry["name"], want.name, "{}", want.id);
        assert_eq!(entry["collection"], "decorative", "{}", want.id);
        assert_eq!(entry["board"], want.board, "{}", want.id);
        assert_eq!(entry["row"], want.row, "{}", want.id);
        assert_eq!(entry["column"], want.column, "{}", want.id);
        assert!((entry["width"].as_f64().unwrap() - SIZE.0).abs() < EPS && (entry["height"].as_f64().unwrap() - SIZE.1).abs() < EPS, "{entry}");
    }
    let ids: BTreeSet<&str> = all.iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 32, "the ids differ");
    // The size a basic callout is made at, which callers read, is that of the default tile in the drawing's units: 1 by 5/16 in in a US drawing, as a blank one is.
    let (width, height) = (answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap());
    assert!((width - 1.0).abs() < EPS && (height - 0.3125).abs() < EPS, "{width} x {height}");
}

// ---- what is inserted -------------------------------------------------------------------------------------------------------------

#[test]
fn each_design_inserts_an_editable_callout_of_the_recipe_size_with_its_text_and_exactly_its_inks() {
    for want in &SPECS {
        let mut s = blank_session();
        let c = free(&mut s, want.id);
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), c).unwrap();
        let sheet = SheetRef::Shape(at.clone());
        assert!(
            (number(d, &sheet, "Width") - SIZE.0).abs() < EPS && (number(d, &sheet, "Height") - SIZE.1).abs() < EPS,
            "{}: the box is 160 by 90 logical pixels",
            want.id
        );
        let drawn = paths(d, c);
        assert!(!drawn.is_empty(), "{}: something is drawn", want.id);
        let fills: BTreeSet<String> = drawn.iter().filter_map(|p| p.filled.clone()).collect();
        let lines: BTreeSet<(String, String)> = drawn.iter().filter_map(|p| p.stroked.clone()).map(|(c, w)| (c, format!("{w:.3}"))).collect();
        assert_eq!(fills, want.fills.iter().map(|f| (*f).to_owned()).collect(), "{}: the fills", want.id);
        assert_eq!(lines, want.lines.iter().map(|(c, w)| ((*c).to_owned(), format!("{w:.3}"))).collect(), "{}: the strokes", want.id);
        // Every number of the figure is a formula of the box (or the tip), so a person edits it and a resize draws it again.
        for (_, shape) in parts(d, c) {
            for section in shape.sheet.sections.iter().filter(|x| x.name.as_str() == "Geometry") {
                for row in &section.rows {
                    assert!(
                        row.cells.iter().filter(|(n, _)| ["X", "Y"].contains(&n.as_str())).all(|(_, c)| c.formula.text().is_some()),
                        "{}: a place with no formula: {row:?}",
                        want.id
                    );
                }
            }
        }
        // The words are live in the callout's text shape, in the design's ink: the callout itself, or the top member of a design that is a group, which holds none of its own.
        let w = words(&mut s, c);
        let d = doc(&s);
        assert_eq!(diacraft_engine::draw::text_view(d, 1, w).unwrap().chars, "Text", "{}", want.id);
        let group = d.shape(&d.find_shape(Owner::Page(1), c).unwrap()).unwrap();
        assert_eq!(group.children.is_empty(), w == c, "{}", want.id);
        if w != c {
            assert!(group.text.is_none(), "{}: a group holds no words of its own", want.id);
            assert_eq!(group.children.iter().next_back().map(|m| m.id), Some(w), "{}: the words are on top", want.id);
        }
        let held = SheetRef::Shape(d.find_shape(Owner::Page(1), w).unwrap());
        let colour = value(d, &held, CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")).map(|(_, t)| t);
        assert_eq!(colour.as_deref(), Some(want.text), "{}: the text colour", want.id);
        let listed = run(&mut s, "callout.list", json!({"id": c}));
        assert_eq!(
            (listed["is_callout"].clone(), listed["style"].clone(), listed["target"].clone()),
            (json!(true), json!(want.id), Json::Null),
            "{}",
            want.id
        );
        check_session(&s).unwrap();
    }
}

/// The leader of Quay Elbow: the one open path of two straight segments, and the open ring round the tip.
fn quay(d: &Document, c: u32) -> (Vec<(f64, f64)>, Circle) {
    let drawn = paths(d, c);
    let leader: Vec<Vec<(f64, f64)>> = drawn
        .iter()
        .filter(|p| p.filled.is_none() && p.rows.len() == 3 && p.rows.iter().skip(1).all(|r| r.0 == "LineTo"))
        .map(|p| p.rows.iter().map(|r| (r.1, r.2)).collect())
        .collect();
    assert_eq!(leader.len(), 1, "one leader of two segments: {drawn:#?}");
    let rings = circles(&drawn);
    assert_eq!(rings.len(), 1, "one open circle");
    (leader[0].clone(), rings[0].clone())
}

fn assert_quay_leader(s: &mut Session, c: u32, what: &str) {
    let tip = tip(s, c);
    let (leader, (centre, radius, ring)) = quay(doc(s), c);
    assert!(close(centre, tip), "{what}: the ring is round the end of the leader: {centre:?} against {tip:?}");
    assert!((radius - 4.0).abs() < 1.0e-6, "{what}: a ring of 4 pixels: {radius}");
    assert!(ring.filled.is_none() && ring.stroked.is_some(), "{what}: the circle is open");
    let (a, b, end) = (leader[0], leader[1], leader[2]);
    // Two axis-aligned segments of some length, and the last stops at the ring.
    assert!((a.1 - b.1).abs() < EPS && (a.0 - b.0).abs() > 0.05, "{what}: the first segment runs across: {leader:?}");
    assert!((b.0 - end.0).abs() < EPS && (b.1 - end.1).abs() > 0.05, "{what}: the second runs up or down: {leader:?}");
    assert!(((end.0 - tip.0).hypot(end.1 - tip.1) - 4.0 * PX).abs() < EPS, "{what}: the leader stops at the ring: {end:?} against {tip:?}");
}

#[test]
fn quay_elbow_has_a_two_segment_leader_to_an_open_circle_and_both_follow_the_callout_when_it_moves_and_resizes() {
    let mut s = blank_session();
    let c = free(&mut s, "quay_elbow");
    assert_quay_leader(&mut s, c, "made");
    // The lower right: the tip is below the box's middle and right of it, and the paper square is at the left.
    let (t, d) = (tip(&mut s, c), doc(&s));
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), c).unwrap());
    assert!(t.0 > number(d, &sheet, "PinX") && t.1 < number(d, &sheet, "PinY"), "the tip is to the lower right: {t:?}");
    let square = paths(d, c).into_iter().find(|p| p.filled.is_some()).expect("the paper square");
    let xs: Vec<f64> = square.rows.iter().map(|r| r.1).collect();
    let ys: Vec<f64> = square.rows.iter().map(|r| r.2).collect();
    let span = |v: &[f64]| v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min);
    assert!((span(&xs) - span(&ys)).abs() < EPS, "a square: {} by {}", span(&xs), span(&ys));
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.5, "dy": 0.25}));
    // A callout tied to nothing keeps the end where it was in its own frame, so the end goes with it.
    assert!(close(tip(&mut s, c), (t.0 + 0.5, t.1 + 0.25)));
    assert_quay_leader(&mut s, c, "moved");
    run(&mut s, "shape.resize", json!({"id": c, "x": 2.0, "y": 2.0, "width": 3.0, "height": 1.8}));
    assert_quay_leader(&mut s, c, "resized");
    check_session(&s).unwrap();
}

// ---- attach, follow, delete, undo -------------------------------------------------------------------------------------------------

#[test]
fn each_design_ties_to_a_shape_follows_it_resizes_is_deleted_with_it_and_undo_restores_every_step() {
    for want in &SPECS {
        let mut s = blank_session();
        let t = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let before = s.document().cloned();
        let answer = run(&mut s, "callout.insert", json!({"ids": [t], "style": want.id, "text": "Note"}));
        let c = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        assert_eq!(answer["targets"], json!([t]), "{}", want.id);
        assert_eq!(answer["style"], want.id);
        let tied = tip(&mut s, c);
        let drawn = paths(doc(&s), c);
        // The target moves: the callout goes with it, and its end with it too.
        run(&mut s, "shape.move", json!({"ids": [t], "dx": 1.0, "dy": -0.5}));
        assert!(close(tip(&mut s, c), (tied.0 + 1.0, tied.1 - 0.5)), "{}: the end follows the target", want.id);
        let after = paths(doc(&s), c);
        assert_eq!(after.len(), drawn.len(), "{}: the same parts", want.id);
        for (a, b) in after.iter().zip(&drawn) {
            assert_eq!(a.rows.len(), b.rows.len(), "{}: the same rows", want.id);
            for (x, y) in a.rows.iter().zip(&b.rows) {
                assert!((x.1 - y.1 - 1.0).abs() < EPS && (x.2 - y.2 + 0.5).abs() < EPS, "{}: the figure went along: {x:?} {y:?}", want.id);
            }
        }
        // A callout moved alone keeps its tie: the end stays on the edge of the target, the nearest to where the callout is now.
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.75, "dy": 0.75}));
        let end_now = tip(&mut s, c);
        let corners = diacraft_engine::draw::shape_corners(doc(&s), 1, t).unwrap();
        let (xs, ys) = (corners.map(|p| p.0), corners.map(|p| p.1));
        let (x0, x1) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
        let (y0, y1) = (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max));
        let on_edge = (end_now.0 - x0).abs() < EPS || (end_now.0 - x1).abs() < EPS || (end_now.1 - y0).abs() < EPS || (end_now.1 - y1).abs() < EPS;
        let in_box = end_now.0 >= x0 - EPS && end_now.0 <= x1 + EPS && end_now.1 >= y0 - EPS && end_now.1 <= y1 + EPS;
        assert!(on_edge && in_box, "{}: {end_now:?} is not on the edge of {:?}", want.id, (x0, y0, x1, y1));
        assert_eq!(run(&mut s, "callout.list", json!({"id": c}))["target"], json!(t), "{}", want.id);
        // Resized, the figure stays in the box it was given.
        run(&mut s, "shape.resize", json!({"id": c, "x": 4.0, "y": 6.0, "width": 2.5, "height": 1.25}));
        let d = doc(&s);
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), c).unwrap());
        assert!((number(d, &sheet, "Width") - 2.5).abs() < EPS && (number(d, &sheet, "Height") - 1.25).abs() < EPS, "{}", want.id);
        for (part, _) in parts(d, c) {
            assert!(
                (number(d, &part, "Width") - 2.5).abs() < EPS && (number(d, &part, "Height") - 1.25).abs() < EPS,
                "{}: a member keeps the box",
                want.id
            );
        }
        let w = words(&mut s, c);
        assert_eq!(diacraft_engine::draw::text_view(doc(&s), 1, w).unwrap().chars, "Note", "{}: the text is kept", want.id);
        check_session(&s).unwrap();
        // The target deleted takes the callout and everything in it.
        let ids_before: Vec<u32> = parts(doc(&s), c).iter().map(|(_, sh)| sh.id).collect();
        run(&mut s, "shape.delete", json!({"ids": [t]}));
        for id in &ids_before {
            assert!(doc(&s).find_shape(Owner::Page(1), *id).is_none(), "{}: shape {id} went with the target", want.id);
        }
        check_session(&s).unwrap();
        // Undo walks back every step to the drawing before the callout.
        for _ in 0..5 {
            run(&mut s, "edit.undo", json!({}));
        }
        assert_eq!(s.document().cloned(), before, "{}: undo restores the drawing", want.id);
    }
}

#[test]
fn a_copy_of_each_design_draws_by_its_own_cells_and_not_the_original_s() {
    for want in &SPECS {
        let mut s = blank_session();
        let c = free(&mut s, want.id);
        let copy = u32::try_from(run(&mut s, "shape.duplicate", json!({"ids": [c], "dx": 2.0, "dy": 0.0}))["ids"][0].as_u64().unwrap()).unwrap();
        assert_ne!(copy, c);
        let original = paths(doc(&s), c);
        let copied = paths(doc(&s), copy);
        assert_eq!(copied.len(), original.len(), "{}", want.id);
        // The end of the copy's leader moved: the original is as it was and the copy's figure follows its own end.
        let t = tip(&mut s, copy);
        run(&mut s, "callout.detach", json!({"id": copy, "x": t.0 + 0.5, "y": t.1 - 0.5}));
        for (a, b) in paths(doc(&s), c).iter().zip(&original) {
            assert_eq!(format!("{:?}", a.rows), format!("{:?}", b.rows), "{}: the original is not touched", want.id);
        }
        let drawn = paths(doc(&s), copy);
        assert_eq!(drawn.len(), copied.len(), "{}", want.id);
        if !["salt_bracket", "folded_husk", "pearl_slip", "crease_flag"].contains(&want.id) {
            let moved = tip(&mut s, copy);
            assert!(reaches(&drawn, moved), "{}: the copy's figure follows the copy's own end: {drawn:#?}", want.id);
        }
        check_session(&s).unwrap();
    }
}

// ---- markers, legs and the end they reach ----------------------------------------------------------------------------------------

/// The box of the callout on the page: its lower left corner and its size.
fn box_of(d: &Document, c: u32) -> ((f64, f64), (f64, f64)) {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), c).unwrap());
    let corner = (number(d, &sheet, "PinX") - number(d, &sheet, "LocPinX"), number(d, &sheet, "PinY") - number(d, &sheet, "LocPinY"));
    (corner, (number(d, &sheet, "Width"), number(d, &sheet, "Height")))
}

/// The open paths of straight segments.
fn open_lines(drawn: &[Path]) -> Vec<Open> {
    drawn
        .iter()
        .filter(|p| p.filled.is_none() && p.rows.len() >= 2 && p.rows.iter().skip(1).all(|r| r.0 == "LineTo"))
        .filter_map(|p| p.stroked.clone().map(|s| (p.rows.iter().map(|r| (r.1, r.2)).collect(), s)))
        .collect()
}

/// Whether the figure reaches the end of the leader: a corner or an end of a path, the end of a curve, the middle of a circle, or the middle between two circles (Split Sprig's two dots), or the
/// place a leader stops short of a ring of the end.
fn reaches(drawn: &[Path], tip: (f64, f64)) -> bool {
    let places: Vec<(f64, f64)> = drawn.iter().flat_map(|p| p.rows.iter().map(|r| (r.1, r.2))).collect();
    let centres: Vec<(f64, f64)> = circles(drawn).iter().map(|c| c.0).collect();
    places.iter().chain(&centres).any(|p| close(*p, tip))
        || centres.iter().any(|a| centres.iter().any(|b| a != b && close(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), tip)))
}

/// The radii, in logical pixels and rounded to a hundredth, of the circles of a design at its own size, largest first.
fn radii(drawn: &[Path]) -> Vec<f64> {
    let mut out: Vec<f64> = circles(drawn).iter().map(|c| (c.1 * 100.0).round() / 100.0).collect();
    out.sort_by(|a, b| b.total_cmp(a));
    out
}

#[test]
fn each_design_has_the_markers_its_recipe_gives_at_their_radii() {
    // The radius of every circle drawn, in pixels, at the size a callout is made: anchors of 4, Lantern Pin's badge of 36 and its disc of 0.52 of it, Shell Murmur's ellipse and three bubbles,
    // Mooring Tag's hole of 0.12 and 0.06 of the height, Bay Aperture's ring of 15, Pearl Slip's roundel of 0.15 of the height, Marsh Post's head of 7.
    let want: [(&str, &[f64]); 18] = [
        ("tern_whisper", &[]),
        ("pebble_reply", &[]),
        ("reed_leader", &[4.0]),
        ("salt_bracket", &[4.0]),
        ("folded_husk", &[]),
        ("lantern_pin", &[18.72, 4.0]),
        ("quay_elbow", &[4.0]),
        ("shell_murmur", &[64.0, 9.0, 6.0, 4.0]),
        ("tide_pennant", &[4.0]),
        ("ink_spur", &[]),
        ("mooring_tag", &[10.8, 5.4]),
        ("split_sprig", &[4.0, 4.0]),
        ("bay_aperture", &[15.0]),
        ("net_float", &[]),
        ("pearl_slip", &[13.5]),
        ("crease_flag", &[]),
        ("marsh_post", &[7.0]),
        ("cove_brace", &[4.0]),
    ];
    for (id, expected) in want {
        let mut s = blank_session();
        let c = free(&mut s, id);
        assert_eq!(radii(&paths(doc(&s), c)), expected, "{id}");
    }
}

#[test]
fn a_design_that_points_reaches_its_end_wherever_it_is_put_and_one_that_does_not_stays_as_it_was() {
    let silent = ["salt_bracket", "folded_husk", "pearl_slip", "crease_flag"];
    for want in &SPECS {
        let mut s = blank_session();
        let c = free(&mut s, want.id);
        let start = paths(doc(&s), c);
        let ((x0, y0), (w, h)) = box_of(doc(&s), c);
        let first = tip(&mut s, c);
        assert_eq!(reaches(&start, first), !silent.contains(&want.id), "{}: as made", want.id);
        // Places on each side of the box, where a drag of the handle could leave the end.
        for (tx, ty) in
            [(x0 - 0.7, y0 - 0.5), (x0 + w + 0.6, y0 - 0.4), (x0 + w + 0.6, y0 + h + 0.5), (x0 - 0.5, y0 + h + 0.6), (x0 + w * 0.5, y0 - 0.6)]
        {
            run(&mut s, "callout.detach", json!({"id": c, "x": tx, "y": ty}));
            let now = paths(doc(&s), c);
            assert!(close(tip(&mut s, c), (tx, ty)), "{}", want.id);
            if silent.contains(&want.id) {
                assert_eq!(
                    format!("{:?}", now.iter().map(|p| &p.rows).collect::<Vec<_>>()),
                    format!("{:?}", start.iter().map(|p| &p.rows).collect::<Vec<_>>()),
                    "{}",
                    want.id
                );
            } else {
                assert!(reaches(&now, (tx, ty)), "{}: the figure reaches the end at ({tx}, {ty}): {now:#?}", want.id);
            }
            // No number is lost on the way.
            assert!(
                now.iter().flat_map(|p| &p.rows).all(|r| r.1.is_finite() && r.2.is_finite() && r.3.is_finite() && r.4.is_finite()),
                "{}",
                want.id
            );
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn the_leaders_of_the_designs_have_the_legs_their_recipes_give() {
    let mut s = blank_session();
    let axis = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < EPS || (a.1 - b.1).abs() < EPS;
    let long = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) > 0.01;
    // Reed Leader: one elbow of two segments, ink, ending at the anchor, and two rules at the other end.
    let c = free(&mut s, "reed_leader");
    let t = tip(&mut s, c);
    let lines = open_lines(&paths(doc(&s), c));
    let leader: Vec<_> = lines.iter().filter(|l| l.0.len() == 3).collect();
    assert_eq!(leader.len(), 1, "{lines:?}");
    let l = &leader[0].0;
    assert!(axis(l[0], l[1]) && axis(l[1], l[2]) && long(l[0], l[1]) && long(l[1], l[2]) && close(l[2], t), "{l:?} {t:?}");
    assert_eq!(leader[0].1, (INK.to_owned(), 1.5));
    let rules: Vec<_> = lines.iter().filter(|l| l.0.len() == 2 && (l.0[0].1 - l.0[1].1).abs() < EPS).collect();
    assert_eq!(rules.len(), 2, "two horizontal rules: {lines:?}");
    assert!(rules.iter().all(|r| r.0.iter().all(|p| p.0 < t.0)), "at the end opposite the anchor");

    // Net Float: two segments from the end, across and then down to the diamond's point.
    let c = free(&mut s, "net_float");
    let t = tip(&mut s, c);
    let lines = open_lines(&paths(doc(&s), c));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let l = &lines[0].0;
    assert_eq!(l.len(), 3);
    assert!(close(l[0], t) && (l[0].1 - l[1].1).abs() < EPS && (l[1].0 - l[2].0).abs() < EPS && long(l[0], l[1]) && long(l[1], l[2]), "{l:?}");

    // Split Sprig: a trunk and two legs from its fork, to the two dots, and one rule.
    let c = free(&mut s, "split_sprig");
    let t = tip(&mut s, c);
    let drawn = paths(doc(&s), c);
    let lines = open_lines(&drawn);
    let teal: Vec<_> = lines.iter().filter(|l| l.1.0 == TEAL).collect();
    assert_eq!(teal.len(), 3, "{lines:?}");
    let fork = teal[0].0[1];
    assert!(close(teal[1].0[0], fork) && close(teal[2].0[0], fork), "the legs leave the fork");
    let dots: Vec<(f64, f64)> = circles(&drawn).iter().map(|c| c.0).collect();
    assert!(dots.iter().all(|d| teal[1..].iter().any(|l| close(l.0[1], *d))), "each leg ends at a dot: {dots:?} {teal:?}");
    assert!(
        (dots[0].1 - dots[1].1).abs() > 0.05 && close(((dots[0].0 + dots[1].0) / 2.0, (dots[0].1 + dots[1].1) / 2.0), t),
        "the dots stand about the end"
    );
    assert_eq!(lines.iter().filter(|l| l.1.0 == INK && (l.0[0].1 - l.0[1].1).abs() < EPS).count(), 1, "one rule");

    // Cove Brace: a bracket of four points, one leader to the dot at the end and two rules to the left of the brace.
    let c = free(&mut s, "cove_brace");
    let t = tip(&mut s, c);
    let lines = open_lines(&paths(doc(&s), c));
    let brace = lines.iter().find(|l| l.0.len() == 4).expect("the brace");
    assert_eq!(brace.1, (TEAL.to_owned(), 3.0));
    let right = brace.0.iter().map(|p| p.0).fold(f64::MIN, f64::max);
    let leader = lines.iter().find(|l| l.1 == (INK.to_owned(), 1.5)).expect("the leader");
    assert!(close(leader.0[1], t) && (leader.0[0].0 - right).abs() < EPS, "from the brace to the dot: {leader:?}");
    let rules: Vec<_> = lines.iter().filter(|l| l.1 == (INK.to_owned(), 1.0)).collect();
    assert_eq!(rules.len(), 2);
    assert!(rules.iter().all(|r| r.0.iter().all(|p| p.0 < right)), "left of the brace");

    // Salt Bracket: the bracket, its dot at the middle of its side, and two rules to its right.
    let c = free(&mut s, "salt_bracket");
    let ((x0, y0), (_, h)) = box_of(doc(&s), c);
    let drawn = paths(doc(&s), c);
    let dot = circles(&drawn)[0].0;
    assert!(close(dot, (x0 + 4.0 * PX, y0 + h * 0.5)), "{dot:?}");
    let lines = open_lines(&drawn);
    let brace = lines.iter().find(|l| l.0.len() == 4).expect("the bracket");
    assert!(brace.0.iter().filter(|p| (p.0 - dot.0).abs() < EPS).count() == 2, "the dot is on the bracket's side");
    assert_eq!(lines.iter().filter(|l| l.1 == (INK.to_owned(), 1.0)).count(), 2);

    // The two fine strokes of Ink Spur and of Pearl Slip, and the single leader of Lantern Pin from the badge to the dot.
    for (id, colour) in [("ink_spur", PAPER), ("pearl_slip", INK)] {
        let c = free(&mut s, id);
        let lines = open_lines(&paths(doc(&s), c));
        assert_eq!(lines.len(), 2, "{id}: {lines:?}");
        assert!(lines.iter().all(|l| l.0.len() == 2 && l.1 == (colour.to_owned(), 1.0) && (l.0[0].1 - l.0[1].1).abs() < EPS), "{id}");
    }
    let c = free(&mut s, "lantern_pin");
    let t = tip(&mut s, c);
    let lines = open_lines(&paths(doc(&s), c));
    assert_eq!(lines.len(), 1);
    assert!(close(lines[0].0[1], t) && (lines[0].0[0].0 - t.0).abs() < EPS, "the stem stands upright over the dot: {lines:?}");
}

// ---- themes, layers and the three formats ------------------------------------------------------------------------------------------

/// What a person sees of a design: what it paints, where, the text and the ties.
fn seen(s: &mut Session, page: u32, c: u32) -> Json {
    let info = run(s, "callout.list", json!({"id": c, "page": page}));
    let w = words_on(s, page, c);
    let d = doc(s);
    let drawn: Vec<Json> = paths_on(d, page, c)
        .into_iter()
        .map(|p| {
            let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
            json!({
                "filled": p.filled,
                "stroked": p.stroked.map(|(c, w)| (c, round(w))),
                "rows": p.rows.iter().map(|r| json!([r.0, round(r.1), round(r.2), round(r.3), round(r.4)])).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "style": info["style"], "target": info["target"],
        "text": diacraft_engine::draw::text_view(d, page, w).map(|t| t.chars),
        "drawn": drawn,
    })
}

#[test]
fn a_theme_on_the_page_leaves_each_design_its_inks_and_a_new_active_layer_takes_every_part() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let notes = run(&mut s, "layer.add", json!({"name": "Notes", "active": true}))["id"].as_u64().unwrap().to_string();
    for want in &SPECS {
        let c = free(&mut s, want.id);
        let d = doc(&s);
        let drawn = paths(d, c);
        let fills: BTreeSet<String> = drawn.iter().filter_map(|p| p.filled.clone()).collect();
        assert_eq!(fills, want.fills.iter().map(|f| (*f).to_owned()).collect(), "{}", want.id);
        for (sheet, _) in parts(d, c) {
            assert_eq!(
                value(d, &sheet, CellAddr::direct("LayerMember")).map(|(_, text)| text),
                Some(notes.clone()),
                "{}: every part is on the Notes layer",
                want.id
            );
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn every_design_comes_back_from_each_format_as_it_was_and_still_follows_its_shape() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let mut made_here = Vec::new();
        for (n, want) in (0_u32..).zip(SPECS.iter()) {
            let (x, y) = (1.5 + 2.5 * f64::from(n % 3), 1.5 + 1.6 * f64::from(n / 3));
            let t = drop_shape(&mut s, "rectangle", x, y);
            let c = made(&mut s, json!({"ids": [t], "style": want.id, "text": format!("Note {n}")}));
            made_here.push((t, c));
        }
        let page = s.document().unwrap().pages.iter().next().unwrap().id;
        let want: Vec<Json> = made_here.iter().map(|(_, c)| seen(&mut s, page, *c)).collect();
        let dir = crate::support::odg_build::Dir::new();
        let path = dir.path(&format!("designs.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let page = back.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        for (n, (_, c)) in made_here.iter().enumerate() {
            let got = seen(&mut back, page, *c);
            for key in ["style", "target", "text", "drawn"] {
                assert_eq!(got[key], want[n][key], "{ext}: {}: {key}", SPECS[n].id);
            }
        }
        // A shape moved after the reopen takes its callout and the whole figure along.
        let ids: Vec<u32> = made_here.iter().map(|(t, _)| *t).collect();
        let before: Vec<Vec<Path>> = made_here.iter().map(|(_, c)| paths_on(back.document().unwrap(), page, *c)).collect();
        run(&mut back, "shape.move", json!({"ids": ids, "page": page, "dx": 0.25, "dy": -0.25}));
        for (n, (_, c)) in made_here.iter().enumerate() {
            let after = paths_on(back.document().unwrap(), page, *c);
            assert_eq!(after.len(), before[n].len(), "{ext}: {}: the same parts", SPECS[n].id);
            for (a, b) in after.iter().zip(&before[n]) {
                assert_eq!(a.rows.len(), b.rows.len(), "{ext}: {}: the same rows", SPECS[n].id);
                for (x, y) in a.rows.iter().zip(&b.rows) {
                    assert!(
                        (x.1 - y.1 - 0.25).abs() < 1.0e-5 && (x.2 - y.2 + 0.25).abs() < 1.0e-5,
                        "{ext}: {}: the figure went along: {x:?} {y:?}",
                        SPECS[n].id
                    );
                }
            }
        }
    }
}

/// The pixels of page 1 at 40 pixels to the inch.
fn pixels(s: &Session) -> Vec<u8> {
    let d = doc(s);
    let page = d.pages.iter().next().unwrap().id;
    let view = diacraft_render::View::fit_page(d, page, 40.0).unwrap();
    crate::support::untimed::renderer().render(d, page, &view).rgba_premul
}

#[test]
fn a_theme_put_on_the_page_after_the_designs_changes_none_of_what_they_paint() {
    let mut s = blank_session();
    // No words, so that a theme's face does not change what is drawn.
    let mut made_here = Vec::new();
    for (n, want) in (0_u32..).zip(SPECS.iter()) {
        let c = made(&mut s, json!({"style": want.id, "x": 1.5 + 2.5 * f64::from(n % 3), "y": 1.5 + 1.6 * f64::from(n / 3), "text": ""}));
        made_here.push(c);
    }
    let plain = pixels(&s);
    let themes = run(&mut s, "theme.list", json!({}));
    let ids: Vec<String> = themes["themes"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    assert!(ids.len() > 3, "{themes}");
    for theme in &ids {
        for variant in [0, 3] {
            run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
            let themed = pixels(&s);
            assert_eq!(themed.len(), plain.len());
            let differ = themed.iter().zip(&plain).filter(|(a, b)| a != b).count();
            assert_eq!(differ, 0, "{theme}, variant {variant}: {differ} bytes differ");
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn a_design_pasted_on_another_page_draws_by_the_cells_of_that_page() {
    let mut s = blank_session();
    for want in &SPECS {
        let c = free(&mut s, want.id);
        run(&mut s, "edit.copy", json!({"ids": [c], "page": 1}));
        let page = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
        let pasted = u32::try_from(run(&mut s, "edit.paste", json!({"page": page, "x": 4.0, "y": 4.0}))["ids"][0].as_u64().unwrap()).unwrap();
        let before = paths(doc(&s), c);
        let there = paths_on(doc(&s), page, pasted);
        assert_eq!(there.len(), before.len(), "{}", want.id);
        let words = words_on(&mut s, page, pasted);
        assert_eq!(diacraft_engine::draw::text_view(doc(&s), page, words).unwrap().chars, "Text", "{}", want.id);
        // The end of the copy moved: the first page is as it was.
        let t = run(&mut s, "callout.list", json!({"id": pasted, "page": page}))["tip"].clone();
        run(&mut s, "callout.detach", json!({"id": pasted, "page": page, "x": t[0].as_f64().unwrap() + 0.5, "y": t[1].as_f64().unwrap() + 0.5}));
        let moved = run(&mut s, "callout.list", json!({"id": pasted, "page": page}))["tip"].clone();
        assert!(
            close((moved[0].as_f64().unwrap(), moved[1].as_f64().unwrap()), (t[0].as_f64().unwrap() + 0.5, t[1].as_f64().unwrap() + 0.5)),
            "{}: the copy's tip moved",
            want.id
        );
        assert_eq!(format!("{:?}", paths(doc(&s), c)), format!("{before:?}"), "{}: the original is not touched", want.id);
        run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    }
    check_session(&s).unwrap();
}

#[test]
fn designs_added_to_a_drawing_opened_from_each_format_are_kept_by_a_save_in_its_own_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut plain = blank_session();
        drop_shape(&mut plain, "rectangle", 1.0, 1.0);
        let dir = crate::support::odg_build::Dir::new();
        let source = dir.path(&format!("source.{ext}"));
        run(&mut plain, "file.save_as", json!({ "path": source }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": source }));
        let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        let mut made_here = Vec::new();
        for (n, want) in (0_u32..).zip(SPECS.iter()) {
            let (x, y) = (1.5 + 2.5 * f64::from(n % 3), 2.5 + 1.4 * f64::from(n / 3));
            // A shape made in this session takes a tie in every format; the file's own shape takes one only where its format keeps `ID`s for formulas.
            let t = id_of(&run(&mut s, "shape.drop", json!({"master": "ellipse", "page": page, "x": x, "y": y})));
            let c = made(&mut s, json!({"ids": [t], "page": page, "style": want.id, "text": format!("Note {n}")}));
            made_here.push(c);
        }
        let want: Vec<Json> = made_here.iter().map(|c| seen(&mut s, page, *c)).collect();
        run(&mut s, "file.save", json!({}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": source }));
        let page = back.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        for (n, c) in made_here.iter().enumerate() {
            let got = seen(&mut back, page, *c);
            for key in ["style", "target", "text", "drawn"] {
                assert_eq!(got[key], want[n][key], "{ext}: {}: {key}", SPECS[n].id);
            }
        }
        // And a second save of the reopened drawing, with a design moved and typed in again, keeps them all.
        let words = words_on(&mut back, page, made_here[2]);
        run(&mut back, "shape.set_text", json!({"id": words, "page": page, "text": "Typed again"}));
        run(&mut back, "shape.move", json!({"ids": [made_here[2]], "page": page, "dx": 0.25, "dy": 0.25}));
        run(&mut back, "file.save", json!({}));
        let mut third = Session::isolated();
        run(&mut third, "file.open", json!({ "path": source }));
        let page = third.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        assert_eq!(seen(&mut third, page, made_here[2])["text"], json!("Typed again"), "{ext}");
    }
}

// ---- found on the page pictures: paints that overlap and pointers that cross the words ------------------------------------------------

/// The box of a path's rows in the page's inches.
fn extent(p: &Path) -> (f64, f64, f64, f64) {
    let radius = |r: &(String, f64, f64, f64, f64)| if r.0 == "Ellipse" { (r.3 - r.1).hypot(r.4 - r.2) } else { 0.0 };
    p.rows.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, r| {
        let k = radius(r);
        (b.0.min(r.1 - k), b.1.min(r.2 - k), b.2.max(r.1 + k), b.3.max(r.2 + k))
    })
}

#[test]
fn no_part_fills_two_paths_over_one_another() {
    // Two filled paths of one shape that overlap leave a hole where they do (the odd-crossings rule of a shape's geometry), so every paint that may overlap another is a part of its own.
    for want in &SPECS {
        let mut s = blank_session();
        let c = free(&mut s, want.id);
        // Within each part: every pair of its filled paths has boxes apart.
        let d = doc(&s);
        for (sheet, shape) in parts(d, c) {
            let on = |name: &str| value(d, &sheet, CellAddr::direct(name)).is_some_and(|(n, _)| n != 0.0);
            if !on("FillPattern") {
                continue;
            }
            let mut boxes = Vec::new();
            for section in shape.sheet.sections.iter().filter(|x| x.name.as_str() == "Geometry") {
                let flag = |name: &str| section.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0) != 0.0;
                if flag("NoFill") || flag("NoShow") {
                    continue;
                }
                let rows = section
                    .rows
                    .iter()
                    .map(|row| {
                        let key = RowKey::Ix(row.ix.unwrap_or(0));
                        let get = |cell: &str| value(d, &sheet, CellAddr::in_row("Geometry", section.ix, key.clone(), cell)).map_or(0.0, |(n, _)| n);
                        (row.row_type.as_deref().unwrap_or("").to_owned(), get("X"), get("Y"), get("A"), get("B"))
                    })
                    .collect();
                boxes.push(extent(&Path { filled: None, stroked: None, rows }));
            }
            for (i, a) in boxes.iter().enumerate() {
                for b in boxes.iter().skip(i + 1) {
                    let apart = a.2 <= b.0 + EPS || b.2 <= a.0 + EPS || a.3 <= b.1 + EPS || b.3 <= a.1 + EPS;
                    assert!(apart, "{}: shape {}: two filled paths overlap: {a:?} {b:?}", want.id, shape.id);
                }
            }
        }
    }
}

#[test]
fn a_pointer_whose_end_is_to_the_left_leaves_by_the_left_and_does_not_cross_the_words() {
    // Pebble Reply's hook, Split Sprig's fork and Cove Brace's leader leave their figures on the side their end is on: an end at the lower left gets a hook, fork or leader that keeps to the left or to the
    // bottom of the figure.
    let mut s = blank_session();
    let move_end = |s: &mut Session, c: u32| {
        let ((x0, y0), _) = box_of(doc(s), c);
        run(s, "callout.detach", json!({"id": c, "x": x0 - 0.8, "y": y0 - 0.6}));
        (x0 - 0.8, y0 - 0.6)
    };
    // Pebble Reply: the hook's two ends on the capsule are left of its middle.
    let c = free(&mut s, "pebble_reply");
    let t = move_end(&mut s, c);
    let ((x0, _), (w, _)) = box_of(doc(&s), c);
    let body = paths(doc(&s), c).remove(0);
    let at = body.rows.iter().position(|r| r.0.starts_with("Rel") && close((r.1, r.2), t)).expect("the curve to the end");
    let (before, after) = (&body.rows[at - 1], &body.rows[at + 1]);
    assert!(before.1 < x0 + w * 0.5 && after.1 < x0 + w * 0.5, "the hook is on the left: {before:?} {after:?}");
    // Split Sprig: the fork is on the left.
    let c = free(&mut s, "split_sprig");
    move_end(&mut s, c);
    let ((x0, _), (w, _)) = box_of(doc(&s), c);
    let lines = open_lines(&paths(doc(&s), c));
    let fork = lines.iter().find(|l| l.1.0 == TEAL).expect("the trunk").0[1];
    assert!(fork.0 < x0 + w * 0.5, "the fork is on the left: {fork:?}");
    // Cove Brace: the leader leaves the bottom end of the brace, below the rules.
    let c = free(&mut s, "cove_brace");
    let t = move_end(&mut s, c);
    let ((_, y0), (_, h)) = box_of(doc(&s), c);
    let lines = open_lines(&paths(doc(&s), c));
    let leader = lines.iter().find(|l| l.1 == (INK.to_owned(), 1.5) && close(l.0[1], t)).expect("the leader");
    assert!((leader.0[0].1 - y0).abs() < EPS && h > 0.0, "from the foot of the brace: {leader:?}");
    // As made, each is where the recipe has it.
    let c = free(&mut s, "cove_brace");
    let ((_, y0), (_, h)) = box_of(doc(&s), c);
    let lines = open_lines(&paths(doc(&s), c));
    let leader = lines.iter().find(|l| l.1 == (INK.to_owned(), 1.5)).expect("the leader");
    assert!((leader.0[0].1 - (y0 + h * 0.5)).abs() < EPS, "from the middle of the brace: {leader:?}");
    check_session(&s).unwrap();
}

/// Points along the cubic from `from` through the controls of the relative cubic row `r`.
fn along(from: (f64, f64), r: &(String, f64, f64, f64, f64), d: (f64, f64)) -> Vec<(f64, f64)> {
    let (c1, c2, to) = ((r.3, r.4), d, (r.1, r.2));
    (0..=60)
        .map(|n| {
            let t = f64::from(n) / 60.0;
            let u = 1.0 - t;
            let mix = |a: f64, b: f64, c: f64, e: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * e;
            (mix(from.0, c1.0, c2.0, to.0), mix(from.1, c1.1, c2.1, to.1))
        })
        .collect()
}

/// Whether the segments `a`-`b` and `c`-`d` cross, each between its ends.
fn crosses(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let side = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

#[test]
fn pebble_replys_hook_does_not_cross_itself_wherever_its_end_is_put() {
    let mut s = blank_session();
    let c = free(&mut s, "pebble_reply");
    let ((x0, y0), (w, h)) = box_of(doc(&s), c);
    // The end as made, then far off to each side and below, and above.
    let places = [
        None,
        Some((x0 - 1.5, y0 - 0.8)),
        Some((x0 + w + 1.5, y0 - 0.8)),
        Some((x0 + w * 0.5, y0 - 1.2)),
        Some((x0 - 0.3, y0 - 0.1)),
        Some((x0 + w + 0.3, y0 - 0.1)),
        Some((x0 - 1.0, y0 + h + 0.9)),
        Some((x0 + w + 1.0, y0 + h + 0.9)),
        // Round the end as made, on each side of it and a little further.
        Some((x0 + w * 0.855 + 0.05, y0)),
        Some((x0 + w * 0.855 - 0.05, y0)),
        Some((x0 + w * 0.855, y0 - 0.05)),
        Some((x0 + w * 0.855, y0 + 0.05)),
        Some((x0 + w * 0.76, y0 - 0.02)),
        Some((x0 + w * 0.97, y0 + 0.15)),
        Some((x0 + w * 0.145 - 0.05, y0 - 0.02)),
    ];
    for place in places {
        if let Some((x, y)) = place {
            run(&mut s, "callout.detach", json!({"id": c, "x": x, "y": y}));
        }
        // The two curves of the hook, with their second controls read from the cells.
        let d = doc(&s);
        let (sheet, shape) = parts(d, c).remove(0);
        let section = shape.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap();
        let rows = paths(d, c).remove(0).rows;
        let width = number(d, &sheet, "Width");
        let height = number(d, &sheet, "Height");
        let (ox, oy) = (number(d, &sheet, "PinX") - number(d, &sheet, "LocPinX"), number(d, &sheet, "PinY") - number(d, &sheet, "LocPinY"));
        let curves: Vec<Vec<(f64, f64)>> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.0.starts_with("Rel"))
            .map(|(n, r)| {
                let key = RowKey::Ix(section.rows.get(n).and_then(|row| row.ix).unwrap());
                let get = |cell: &str| value(d, &sheet, CellAddr::in_row("Geometry", section.ix, key.clone(), cell)).unwrap().0;
                let second = (ox + get("C") * width, oy + get("D") * height);
                along((rows[n - 1].1, rows[n - 1].2), r, second)
            })
            .collect();
        assert_eq!(curves.len(), 2);
        let (first, second) = (&curves[0], &curves[1]);
        // They meet at the end of the hook (the first one's last point, the second one's first): any other crossing is a knot.
        for i in 0..first.len() - 1 {
            for j in 0..second.len() - 1 {
                assert!(!crosses(first[i], first[i + 1], second[j], second[j + 1]), "the hook crosses itself with the end at {place:?}");
            }
        }
    }
}

// ---- Bay Aperture's and Quay Elbow's legs at the ring -------------------------------------------------------------

/// The shortest distance from `p` to the segment from `a` to `b`.
fn off(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len <= 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0) };
    (p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t)
}

/// The open path of straight segments of a callout, as its points.
fn leader_points(d: &Document, c: u32) -> Vec<(f64, f64)> {
    let mut lines = open_lines(&paths(d, c));
    assert_eq!(lines.len(), 1, "one leader: {lines:?}");
    lines.remove(0).0
}

/// A callout of `style` in the middle of the page whose leader's end is at the share `(x, y)` of its box.
fn with_end_at(style: &str, x: f64, y: f64) -> (Session, u32) {
    let mut s = blank_session();
    let c = free(&mut s, style);
    let (corner, size) = box_of(doc(&s), c);
    let at = (corner.0 + size.0 * x, corner.1 + size.1 * y);
    run(&mut s, "callout.detach", json!({"id": c, "x": at.0, "y": at.1}));
    let t = tip(&mut s, c);
    assert!(close(t, at), "the end is where it was put: {t:?} against {at:?}");
    (s, c)
}

#[test]
fn bay_aperture_has_no_leader_while_the_ring_overlaps_the_note() {
    let ring = 15.0 * PX;
    // The note is the lower right of the box: its top is at 0.46 of the height and its left side at 0.33 of the width. The end 8 pixels above it: the ring reaches into the note.
    let (mut s, c) = with_end_at("bay_aperture", 0.65, 0.46 + 8.0 * PX / SIZE.1);
    let leader = leader_points(doc(&s), c);
    let long: f64 = leader.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    assert!(long < EPS, "no leader: {leader:?}");
    let t = tip(&mut s, c);
    assert!(circles(&paths(doc(&s), c)).iter().any(|(centre, _, _)| close(*centre, t)), "the ring is where it was put");
    // Well above the note the leader runs from the note to the ring and stops at it.
    let (mut s, c) = with_end_at("bay_aperture", 0.65, 1.2);
    let leader = leader_points(doc(&s), c);
    let t = tip(&mut s, c);
    let (from, to) = (leader[0], *leader.last().unwrap());
    // The note is the lower right of the box: its top is at 0.46 of the height and its left side at 0.33 of the width.
    let ((x0, y0), (w, h)) = box_of(doc(&s), c);
    let (note_left, note_top) = (x0 + 0.33 * w, y0 + 0.46 * h);
    let nearest = (t.0.clamp(note_left, x0 + w), t.1.clamp(y0, note_top));
    assert!(close(from, nearest), "starts at the note's nearest place: {from:?} against {nearest:?}");
    assert!(from.0 >= note_left - EPS && from.0 <= x0 + w + EPS && from.1 >= y0 - EPS && from.1 <= note_top + EPS, "starts on the note: {from:?}");
    assert!(((to.0 - t.0).hypot(to.1 - t.1) - ring).abs() < EPS, "stops at the ring: {leader:?} against {t:?}");
    assert!(to.1 > from.1, "toward the ring: {leader:?}");
}

#[test]
fn quay_elbow_stops_at_the_ring_whichever_leg_meets_it() {
    let radius = 4.0 * PX;
    // The square's centre line is at Height - side/2, side = MIN(0.85 Height, 0.55 Width).
    let side = (0.85 * SIZE.1).min(0.55 * SIZE.0);
    let centre_line = (SIZE.1 - side * 0.5) / SIZE.1;
    let middle = side * 0.5 / SIZE.0;
    let cases = [
        ("on the centre line", 0.9, centre_line),
        ("just above it", 0.9, centre_line + 2.0 * PX / SIZE.1),
        ("just below it", 0.9, centre_line - 2.0 * PX / SIZE.1),
        ("well above it", 0.9, 1.2),
        ("above the square's middle", middle, 1.4),
        ("a little right of the square's middle", middle + 2.0 * PX / SIZE.0, -0.4),
        ("a little left of it", middle - 2.0 * PX / SIZE.0, 1.4),
    ];
    for (what, x, y) in cases {
        let (mut s, c) = with_end_at("quay_elbow", x, y);
        let leader = leader_points(doc(&s), c);
        let t = tip(&mut s, c);
        for w in leader.windows(2) {
            assert!(off(t, w[0], w[1]) > radius - 1.0e-6, "{what}: no leg runs into the ring: {leader:?} against {t:?}");
        }
        let end = *leader.last().unwrap();
        assert!(((end.0 - t.0).hypot(end.1 - t.1) - radius).abs() < 1.0e-6, "{what}: the leader ends on the ring: {leader:?} against {t:?}");
    }
}
