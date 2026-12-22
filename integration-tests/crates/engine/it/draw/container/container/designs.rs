//! The fifteen decorative container designs of `docs/design/decorative-sets/0.2.6/MANIFEST.md` (boards `containers-01` and `containers-02`), put on a page through the same
//! commands as the other container styles (`container.add`, `container.style`, `container.heading`). Through `Session::execute`, as the control channel, the command line and MCP call. A
//! design is drawn in units of the boards' nominal 240 by 130 container: one unit is 1/72 inch on paper, so a page at the default scale holds `units / 72` inches.

mod proportions;

use diacraft_doc::{Document, Owner, Shape, ShapeType, TextPart};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, boxed, info, members, near, ties};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The names, boards and places of the fifteen designs, in board order, with the side their heading starts on.
const DESIGNS: [(&str, &str, &str, u32, u32, &str); 15] = [
    ("marsh-header", "Marsh Header", "containers-01", 1, 1, "top"),
    ("folio-tab", "Folio Tab", "containers-01", 1, 2, "top"),
    ("quarry-lane", "Quarry Lane", "containers-01", 1, 3, "left"),
    ("reed-sleeve", "Reed Sleeve", "containers-01", 2, 1, "left"),
    ("lacuna-rim", "Lacuna Rim", "containers-01", 2, 2, "top"),
    ("sail-canopy", "Sail Canopy", "containers-01", 2, 3, "top"),
    ("pier-posts", "Pier Posts", "containers-01", 3, 1, "top"),
    ("dune-pocket", "Dune Pocket", "containers-01", 3, 2, "top"),
    ("sounding-bay", "Sounding Bay", "containers-02", 1, 1, "top"),
    ("elm-ledger", "Elm Ledger", "containers-02", 1, 2, "top"),
    ("harbor-hinge", "Harbor Hinge", "containers-02", 1, 3, "left"),
    ("tern-nest", "Tern Nest", "containers-02", 2, 1, "top"),
    ("coil-frame", "Coil Frame", "containers-02", 2, 2, "top"),
    ("silt-terrace", "Silt Terrace", "containers-02", 2, 3, "top"),
    ("polder-rail", "Polder Rail", "containers-02", 3, 1, "top"),
];

/// The six shared inks of the boards, as the cells hold them.
const PAPER: &str = "#efe9dc";
const INK: &str = "#0b0b0c";
const TEAL: &str = "#007a8c";
const MIST: &str = "#c3dcd6";
const RUST: &str = "#ae6549";

/// A nominal unit of the boards, in inches.
const UNIT: f64 = 1.0 / 72.0;
/// The nominal container of the boards, in inches.
const W: f64 = 240.0 * UNIT;
const H: f64 = 130.0 * UNIT;

/// A design's id, the fills its members show and their outlines (a colour and a width in points).
type Inks = (&'static str, &'static [&'static str], &'static [(&'static str, &'static str)]);

/// A design's id, its title's region (left, bottom, right, top) in units, the ink of the words and the angle they are written at.
type Region = (&'static str, (f64, f64, f64, f64), &'static str, i32);

// ---- reading what was made ---------------------------------------------------------------------------------------------------------------------------------------------------------------------

fn shape_of(d: &Document, id: u32) -> &Shape {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    d.shape(&at).unwrap_or_else(|| panic!("no shape {id}"))
}

/// A `User` row's text on a shape.
fn user(shape: &Shape, name: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The members of a design container by the part each is, in the order the group holds them.
fn parts(d: &Document, id: u32) -> Vec<(String, u32)> {
    shape_of(d, id).children.iter().map(|c| (user(c, "DiaCraftContainerPart").unwrap_or_default(), c.id)).collect()
}

fn part_id(d: &Document, id: u32, part: &str) -> u32 {
    parts(d, id).into_iter().find(|(p, _)| p == part).unwrap_or_else(|| panic!("{id} has no part {part}: {:?}", parts(d, id))).1
}

/// The text a cell of a shape holds.
fn text_of(d: &Document, id: u32, cell: &str) -> String {
    shape_of(d, id).sheet.cell(cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn formula_of(d: &Document, id: u32, cell: &str) -> String {
    shape_of(d, id).sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
}

/// The text the title member shows.
fn title_words(d: &Document, id: u32) -> String {
    let title = part_id(d, id, "title");
    shape_of(d, title)
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Every point of the geometry of the shape `id`, section by section, in inches of its own frame: the row type and the `X` and `Y` (for an `Ellipse`, its centre).
fn paths(d: &Document, id: u32) -> Vec<Vec<(String, f64, f64)>> {
    shape_of(d, id)
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|s| {
            s.rows
                .iter()
                .map(|r| {
                    let n = |c: &str| r.cells.get(c).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN);
                    (r.row_type.as_deref().unwrap_or("").to_owned(), n("X"), n("Y"))
                })
                .collect()
        })
        .collect()
}

/// The box of the points of the geometry of the part `part` of the container `id`: left, bottom, right, top, in units of the boards, measured in the container's own frame.
fn part_box(d: &Document, id: u32, part: &str) -> (f64, f64, f64, f64) {
    let member = part_id(d, id, part);
    let (dx, dy) = (num(d, member, "PinX") - num(d, member, "LocPinX"), num(d, member, "PinY") - num(d, member, "LocPinY"));
    let points: Vec<(f64, f64)> = paths(d, member).into_iter().flatten().map(|(_, x, y)| ((x + dx) / UNIT, (y + dy) / UNIT)).collect();
    assert!(!points.is_empty(), "{part} has no geometry");
    points.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |a, p| (a.0.min(p.0), a.1.min(p.1), a.2.max(p.0), a.3.max(p.1)))
}

/// A point of the part's geometry, in units, lies within a hundredth of a unit of `want`.
fn has_point(d: &Document, id: u32, part: &str, want: (f64, f64)) -> bool {
    let member = part_id(d, id, part);
    paths(d, member).into_iter().flatten().any(|(_, x, y)| (x / UNIT - want.0).abs() < 0.01 && (y / UNIT - want.1).abs() < 0.01)
}

fn close(got: (f64, f64, f64, f64), want: (f64, f64, f64, f64), what: &str) {
    let ok = (got.0 - want.0).abs() < 0.01 && (got.1 - want.1).abs() < 0.01 && (got.2 - want.2).abs() < 0.01 && (got.3 - want.3).abs() < 0.01;
    assert!(ok, "{what}: got {got:?}, want {want:?}");
}

/// A design container of the nominal size in the middle of a blank page.
fn nominal(style: &str) -> (Session, u32) {
    let mut s = blank_session();
    let c = add_container(&mut s, json!({"style": style, "heading": "Title", "x": 4.25, "y": 5.5}));
    (s, c)
}

// ---- the table -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_designs_are_listed_apart_from_the_old_styles_with_their_boards_places_and_heading_sides() {
    let mut s = blank_session();
    let styles = run(&mut s, "container.styles", json!({}));
    assert_eq!(styles["styles"].as_array().unwrap().len(), 14, "the styles a program listed before are the same list: {styles}");
    let designs: Vec<(String, String, String, u32, u32, String)> = styles["designs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let text = |k: &str| d[k].as_str().unwrap().to_owned();
            let n = |k: &str| u32::try_from(d[k].as_u64().unwrap()).unwrap();
            (text("id"), text("name"), text("board"), n("row"), n("column"), text("heading"))
        })
        .collect();
    let want: Vec<(String, String, String, u32, u32, String)> =
        DESIGNS.iter().map(|d| (d.0.to_owned(), d.1.to_owned(), d.2.to_owned(), d.3, d.4, d.5.to_owned())).collect();
    assert_eq!(designs, want);
    // The fifteen ids are none of the fourteen.
    for style in styles["styles"].as_array().unwrap() {
        assert!(DESIGNS.iter().all(|d| d.0 != style["id"].as_str().unwrap()), "{style}");
    }
}

#[test]
fn each_design_is_a_group_of_real_shapes_with_a_title_member_a_role_and_four_connection_points() {
    for (id, name, _, _, _, side) in DESIGNS {
        let (mut s, c) = nominal(id);
        let all = info(&mut s, &[c]);
        assert_eq!(all[0]["style"], id, "{name}");
        assert_eq!(all[0]["heading"], side, "{name}");
        assert_eq!(all[0]["title"], "Title", "{name}");
        assert_eq!(all[0]["members"], json!([]), "{name}");
        let d = doc(&s);
        let group = shape_of(d, c);
        assert_eq!(group.kind, ShapeType::Group, "{name}");
        assert_eq!(group.master, None, "{name}");
        assert_eq!(user(group, "msvStructureType").as_deref(), Some("Container"), "{name}");
        assert!(group.text.is_none(), "{name}: the title is a member's text, so that a saved drawing keeps it in every format");
        assert!(group.sheet.sections.iter().all(|s| s.name.as_str() != "Geometry"), "{name}: the group draws nothing of its own");
        assert_eq!(group.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map(|s| s.rows.len()), Some(4), "{name}");
        // The title member is the one typing goes to: the last, and the group sends typing to its members.
        assert_eq!(text_of(d, c, "IsTextEditTarget"), "0", "{name}");
        assert_eq!(parts(d, c).last().map(|p| p.0.as_str()), Some("title"), "{name}: {:?}", parts(d, c));
        assert_eq!(all[0]["text_shape"], json!(part_id(d, c, "title")), "{name}");
        assert_eq!(title_words(d, c), "Title", "{name}");
        // Every other member is a shape with its own geometry, and follows the group by guarded formulas.
        for (part, member) in parts(d, c) {
            let shape = shape_of(d, member);
            assert!(shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"), "{name} {part}");
            assert!(shape.foreign.is_none(), "{name} {part}: no picture");
            for cell in ["PinX", "PinY", "Width", "Height"] {
                let formula = formula_of(d, member, cell);
                assert!(formula.starts_with("GUARD(") && formula.contains(&format!("Sheet.{c}!")), "{name} {part} {cell}: {formula}");
            }
        }
        assert_box_is(&mut s, c, W, H, name);
        check_session(&s).unwrap();
    }
}

fn assert_box_is(s: &mut Session, id: u32, width: f64, height: f64, name: &str) {
    let b = boxed(doc(s), id);
    assert!(near(b.2 - b.0, width) && near(b.3 - b.1, height), "{name}: {b:?}, want {width} by {height}");
}

/// The fill colours the visible members of a design show, and the outline colours with their widths in points.
fn looks(d: &Document, c: u32) -> (std::collections::BTreeSet<String>, std::collections::BTreeSet<(String, String)>) {
    let mut fills = std::collections::BTreeSet::new();
    let mut lines = std::collections::BTreeSet::new();
    for (_, member) in parts(d, c) {
        if num(d, member, "FillPattern") != 0.0 {
            fills.insert(text_of(d, member, "FillForegnd"));
        }
        if num(d, member, "LinePattern") != 0.0 {
            lines.insert((text_of(d, member, "LineColor"), format!("{:.2}", num(d, member, "LineWeight") / UNIT)));
        }
    }
    (fills, lines)
}

#[test]
fn each_design_wears_the_inks_and_the_strokes_of_its_recipe() {
    let line = |c: &str, w: &str| (c.to_owned(), w.to_owned());
    let want: [Inks; 15] = [
        ("marsh-header", &[PAPER, TEAL], &[(INK, "2.00")]),
        ("folio-tab", &[PAPER, TEAL], &[(TEAL, "2.00"), (INK, "1.00")]),
        ("quarry-lane", &[PAPER, MIST], &[(INK, "2.00"), (INK, "1.00")]),
        ("reed-sleeve", &[PAPER, TEAL], &[(INK, "2.00"), (INK, "1.00")]),
        ("lacuna-rim", &[PAPER], &[(TEAL, "2.00"), (INK, "1.00")]),
        ("sail-canopy", &[PAPER, RUST], &[(INK, "2.00")]),
        ("pier-posts", &[PAPER, MIST, TEAL], &[(INK, "1.00")]),
        ("dune-pocket", &[PAPER, MIST], &[(INK, "2.00"), (INK, "1.00")]),
        ("sounding-bay", &[PAPER, MIST], &[(INK, "2.00"), (INK, "1.00"), (TEAL, "1.00")]),
        ("elm-ledger", &[PAPER, RUST], &[(INK, "2.00"), (TEAL, "1.00")]),
        ("harbor-hinge", &[PAPER, TEAL], &[(INK, "2.00"), (INK, "1.00")]),
        ("tern-nest", &[PAPER], &[(MIST, "3.00"), (TEAL, "1.50"), (TEAL, "1.00")]),
        ("coil-frame", &[PAPER], &[(INK, "2.00"), (TEAL, "2.00"), (TEAL, "1.00")]),
        ("silt-terrace", &[PAPER, TEAL], &[(INK, "2.00")]),
        ("polder-rail", &[MIST], &[(TEAL, "2.00")]),
    ];
    for (id, fills, lines) in want {
        let (s, c) = nominal(id);
        let got = looks(doc(&s), c);
        assert_eq!(got.0, fills.iter().map(|f| (*f).to_owned()).collect(), "{id}: fills");
        assert_eq!(got.1, lines.iter().map(|(c, w)| line(c, w)).collect(), "{id}: outlines");
    }
}

#[test]
fn each_design_draws_its_recipes_proportions_at_the_nominal_size() {
    proportions::checks_headers_tabs_and_columns();
    proportions::checks_corner_radii_and_parts_of_the_middle_designs();
    proportions::checks_coil_frame_silt_terrace_and_polder_rail();
}

// ---- size, undo and the title ------------------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn every_design_follows_a_resize_by_its_formulas_and_nothing_is_left_outside_the_box() {
    for (id, name, ..) in DESIGNS {
        let (mut s, c) = nominal(id);
        for (width, height) in [(6.0, 4.0), (1.5, 0.75), (8.0, 1.0)] {
            run(&mut s, "shape.resize", json!({"id": c, "x": 1.0, "y": 1.0, "width": width, "height": height}));
            let d = doc(&s);
            for (part, member) in parts(d, c) {
                if part != "title" {
                    assert!(near(num(d, member, "Width"), width) && near(num(d, member, "Height"), height), "{name} {part} at {width}x{height}");
                }
                let (dx, dy) = (num(d, member, "PinX") - num(d, member, "LocPinX"), num(d, member, "PinY") - num(d, member, "LocPinY"));
                for (kind, x, y) in paths(d, member).into_iter().flatten() {
                    assert!(x.is_finite() && y.is_finite(), "{name} {part} {kind} at {width}x{height}: {x} {y}");
                    let (x, y) = (x + dx, y + dy);
                    assert!(
                        (-1.0e-6..=width + 1.0e-6).contains(&x) && (-1.0e-6..=height + 1.0e-6).contains(&y),
                        "{name} {part} {kind} at {width}x{height}: {x} {y}"
                    );
                }
            }
            check_session(&s).unwrap();
        }
    }
}

#[test]
fn adding_and_styling_a_design_are_one_undo_step_each_and_redo_gives_them_back() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let plain = snapshot(&s);
    let made = run(&mut s, "container.add", json!({"ids": [a], "style": "harbor-hinge", "heading": "Hinge"}));
    let c = id_of(&made);
    let added = snapshot(&s);
    assert_eq!(added.undo_steps, plain.undo_steps + 1);
    run(&mut s, "container.style", json!({"ids": [c], "style": "coil-frame"}));
    let styled = snapshot(&s);
    assert_eq!(styled.undo_steps, added.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, added.document);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, plain.document);
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, styled.document);
    // The same style again changes nothing and is no step.
    assert_eq!(run(&mut s, "container.style", json!({"ids": [c], "style": "coil-frame"}))["styled"], json!(0));
    assert_eq!(snapshot(&s).undo_steps, styled.undo_steps);
}

#[test]
fn the_title_is_set_on_the_container_by_the_text_commands_and_lands_on_the_title_member() {
    let (mut s, c) = nominal("folio-tab");
    let title = part_id(doc(&s), c, "title");
    assert_eq!(run(&mut s, "shape.set_text", json!({"id": c, "text": "Stage two"}))["id"], json!(c));
    assert_eq!(title_words(doc(&s), c), "Stage two");
    assert!(shape_of(doc(&s), c).text.is_none());
    assert_eq!(info(&mut s, &[c])[0]["title"], "Stage two");
    // The same words are no step, and a range and an insert count the title's characters.
    let before = snapshot(&s).undo_steps;
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Stage two"}));
    assert_eq!(snapshot(&s).undo_steps, before);
    run(&mut s, "shape.set_text", json!({"id": c, "text": "S", "start": 0, "end": 1}));
    run(&mut s, "text.insert", json!({"id": c, "text": "!"}));
    assert_eq!(title_words(doc(&s), c), "Stage two!");
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Tail", "start": 0, "end": 5}));
    assert_eq!(title_words(doc(&s), c), "Tail two!");
    // Bold taken from the title by a format of the container, and its words stay.
    run(&mut s, "text.format", json!({"ids": [c], "italic": true}));
    let d = doc(&s);
    let italic = shape_of(d, title).sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap();
    assert!(
        italic.rows.iter().any(|r| r.cells.get("Style").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) == Some(3.0)),
        "{italic:?}"
    );
    assert_eq!(title_words(d, c), "Tail two!");
    check_session(&s).unwrap();
}

#[test]
fn the_title_text_stands_on_its_own_region_in_the_ink_that_reads_there() {
    // The heading's region (left, bottom, right, top) in units, the ink and whether the letters run up the box.
    let want: [Region; 15] = [
        ("marsh-header", (0.0, 106.6, 240.0, 130.0), PAPER, 0),
        ("folio-tab", (0.0, 104.0, 76.8, 130.0), PAPER, 0),
        ("quarry-lane", (0.0, 0.0, 48.0, 130.0), INK, 90),
        ("reed-sleeve", (0.0, 0.0, 28.8, 130.0), PAPER, 90),
        ("lacuna-rim", (18.0, 104.0, 222.0, 130.0), INK, 0),
        ("sail-canopy", (16.0, 104.0, 224.0, 130.0), PAPER, 0),
        ("pier-posts", (5.0, 104.0, 235.0, 130.0), INK, 0),
        ("dune-pocket", (0.0, 104.0, 100.8, 130.0), INK, 0),
        ("sounding-bay", (0.0, 97.5, 240.0, 130.0), INK, 0),
        ("elm-ledger", (44.0, 104.0, 240.0, 130.0), INK, 0),
        ("harbor-hinge", (0.0, 26.0, 28.8, 104.0), PAPER, 90),
        ("tern-nest", (5.0, 104.0, 235.0, 125.0), INK, 0),
        ("coil-frame", (0.0, 104.0, 204.0, 130.0), INK, 0),
        ("silt-terrace", (120.0, 104.0, 240.0, 130.0), PAPER, 0),
        ("polder-rail", (0.0, 95.0, 240.0, 121.0), INK, 0),
    ];
    for (id, region, ink, angle) in want {
        let (s, c) = nominal(id);
        let d = doc(&s);
        let t = part_id(d, c, "title");
        let (w, h) = (num(d, t, "Width"), num(d, t, "Height"));
        let (left, bottom) = (num(d, t, "PinX") - num(d, t, "LocPinX"), num(d, t, "PinY") - num(d, t, "LocPinY"));
        close((left / UNIT, bottom / UNIT, (left + w) / UNIT, (bottom + h) / UNIT), region, id);
        let colour =
            shape_of(d, t).sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap().rows.first().unwrap().cells.get("Color").unwrap();
        assert_eq!(colour.value.as_ref().unwrap().text(), ink, "{id}");
        // A heading along the top has the member's own box for its text and no angle cell.
        let turned = text_of(d, t, "TxtAngle").parse::<f64>().unwrap_or(0.0).to_degrees().round();
        assert_eq!(turned, f64::from(angle), "{id}: the letters");
        if angle != 0 {
            assert!(near(num(d, t, "TxtWidth"), h) && near(num(d, t, "TxtHeight"), w), "{id}: the block is turned within the member");
        }
        assert_eq!(num(d, t, "FillPattern"), 0.0, "{id}");
        assert_eq!(num(d, t, "LinePattern"), 0.0, "{id}");
    }
}

#[test]
fn rotate_heading_turns_every_design_through_all_four_sides_and_back() {
    for (id, name, ..) in DESIGNS {
        let (mut s, c) = nominal(id);
        let at_start = snapshot(&s).document;
        let start = info(&mut s, &[c])[0]["heading"].as_str().unwrap().to_owned();
        let order = ["top", "right", "bottom", "left"];
        let mut now = order.iter().position(|w| *w == start).unwrap();
        for _ in 0..4 {
            run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
            now = (now + 1) % 4;
            let all = info(&mut s, &[c]);
            assert_eq!(all[0]["heading"], order[now], "{name}");
            assert_eq!(all[0]["title"], "Title", "{name}");
            // The title's member is on the side the heading says.
            let d = doc(&s);
            let t = part_id(d, c, "title");
            let (cx, cy) = (num(d, t, "PinX") / num(d, c, "Width"), num(d, t, "PinY") / num(d, c, "Height"));
            let on_side = match order[now] {
                "top" => cy > 0.6,
                "bottom" => cy < 0.4,
                "left" => cx < 0.4,
                _ => cx > 0.6,
            };
            // A bay or a tab that sits off the middle along its side is still on that side.
            assert!(on_side, "{name} {}: the title's middle is at {cx:.2}, {cy:.2}", order[now]);
        }
        assert_eq!(snapshot(&s).document, at_start, "{name}: four turns are the drawing it was");
    }
}

#[test]
fn a_heading_turned_keeps_the_title_the_box_and_the_members() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a], "style": "marsh-header", "heading": "Keep"}));
    run(&mut s, "container.heading", json!({"ids": [c], "side": "left"}));
    assert_eq!(members(&mut s, c), [a]);
    assert_eq!(info(&mut s, &[c])[0]["title"], "Keep");
    let d = doc(&s);
    let (box_c, box_a) = (boxed(d, c), boxed(d, a));
    // A member never lies under the heading: the band is 18% of the width, at the left, and the margin is 10 units.
    let band = 0.18 * (box_c.2 - box_c.0);
    assert!(box_a.0 >= box_c.0 + band + 10.0 * UNIT - 1.0e-6, "{box_a:?} under the heading of {box_c:?}");
    check_session(&s).unwrap();
}

// ---- membership and size -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A member lies a margin from every side of the container but the heading's, and the margin and the heading's band from that one.
fn clear_of_the_heading(s: &mut Session, c: u32, share: f64, px: f64) {
    let all = info(s, &[c]);
    let side = all[0]["heading"].as_str().unwrap().to_owned();
    let margin = all[0]["margin"].as_f64().unwrap();
    let ids: Vec<u32> = all[0]["members"].as_array().unwrap().iter().map(|m| u32::try_from(m.as_u64().unwrap()).unwrap()).collect();
    let d = doc(s);
    let outer = boxed(d, c);
    let depth = if side == "left" || side == "right" { outer.2 - outer.0 } else { outer.3 - outer.1 };
    let band = share * depth + px * UNIT;
    let mut need = [margin; 4];
    // Left, bottom, right, top.
    need[match side.as_str() {
        "left" => 0,
        "bottom" => 1,
        "right" => 2,
        _ => 3,
    }] += band;
    for m in ids {
        let b = boxed(d, m);
        let gaps = [b.0 - outer.0, b.1 - outer.1, outer.2 - b.2, outer.3 - b.3];
        for (n, (gap, want)) in gaps.iter().zip(need).enumerate() {
            assert!(*gap >= want - 1.0e-6, "{side}: shape {m} is {gap} from edge {n}, needs {want} (band {band})");
        }
    }
}

#[test]
fn a_design_round_shapes_is_the_box_that_holds_them_with_its_margin_and_heading() {
    for (id, name, _, _, _, side) in DESIGNS {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
        let made = run(&mut s, "container.add", json!({"ids": [a, b], "style": id}));
        let c = id_of(&made);
        assert_eq!(made["members"], json!([a, b]), "{name}");
        assert_eq!(info(&mut s, &[c])[0]["heading"], side, "{name}");
        assert!(near(info(&mut s, &[c])[0]["margin"].as_f64().unwrap(), 10.0 * UNIT), "{name}: the recipe's 10 units of padding");
        assert_eq!(ties(doc(&s), a), format!("SUM(DEPENDSON(4,Sheet.{c}!SheetRef()))"), "{name}");
        let share = match id {
            "marsh-header" => 0.18,
            "reed-sleeve" | "harbor-hinge" => 0.12,
            "sounding-bay" => 0.25,
            _ => 0.2,
        };
        let px = if id == "polder-rail" { 9.0 } else { 0.0 };
        clear_of_the_heading(&mut s, c, share, px);
        // Fit to Contents leaves it as it is: it is that box already.
        assert_eq!(run(&mut s, "container.fit", json!({"ids": [c]}))["resized"], json!([]), "{name}");
        // It draws behind what it holds.
        assert_eq!(doc(&s).page(1).unwrap().shapes.iter().next().unwrap().id, c, "{name}");
        check_session(&s).unwrap();
    }
}

#[test]
fn members_join_and_leave_a_design_and_a_container_that_expands_keeps_them_off_its_heading() {
    for (id, share) in [("marsh-header", 0.18), ("reed-sleeve", 0.12), ("coil-frame", 0.2), ("sounding-bay", 0.25)] {
        for side in ["top", "right", "bottom", "left"] {
            let mut s = blank_session();
            let c = add_container(&mut s, json!({"style": id, "x": 4.25, "y": 5.5, "width": 5.0, "height": 4.0}));
            run(&mut s, "container.heading", json!({"ids": [c], "side": side}));
            let a = drop_shape(&mut s, "rectangle", 4.25, 5.5);
            assert_eq!(members(&mut s, c), [a], "{id} {side}: a shape dropped inside joins");
            // A shape added far beyond one edge by name: the container grows to hold it and every member stays clear of the heading.
            for (dx, dy) in [(3.0, 0.0), (-3.0, 0.0), (0.0, 2.5), (0.0, -2.5)] {
                let far = drop_shape(&mut s, "rectangle", 4.25 + dx * 2.0, 5.5 + dy * 2.0);
                run(&mut s, "container.add_member", json!({"ids": [far], "container": c}));
                clear_of_the_heading(&mut s, c, share, 0.0);
            }
            // One moved out leaves.
            run(&mut s, "shape.move", json!({"ids": [a], "dx": 30.0, "dy": 0.0}));
            assert!(!members(&mut s, c).contains(&a), "{id} {side}");
            check_session(&s).unwrap();
        }
    }
}

#[test]
fn a_design_moves_copies_deletes_and_disbands_as_a_container_does() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a], "style": "pier-posts", "heading": "Moves"}));
    let before = (num(doc(&s), a, "PinX"), num(doc(&s), c, "PinX"));
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.0}));
    assert!(near(num(doc(&s), a, "PinX"), before.0 + 1.0) && near(num(doc(&s), c, "PinX"), before.1 + 1.0));
    // A copy has its own members, which follow it.
    let page = run(&mut s, "shape.duplicate", json!({"ids": [c]}));
    let copied: Vec<u32> = page["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    let copy = copied.iter().copied().find(|id| !info(&mut s, &[*id]).is_empty()).unwrap();
    assert_ne!(copy, c);
    let d = doc(&s);
    assert_eq!(parts(d, copy).len(), parts(d, c).len());
    for (_, member) in parts(d, copy) {
        assert!(formula_of(d, member, "Width").contains(&format!("Sheet.{copy}!")), "{}", formula_of(d, member, "Width"));
    }
    assert_eq!(info(&mut s, &[copy])[0]["title"], "Moves");
    run(&mut s, "shape.resize", json!({"id": copy, "x": 1.0, "y": 1.0, "width": 5.0, "height": 3.0}));
    let d = doc(&s);
    for (part, member) in parts(d, copy) {
        if part != "title" {
            assert!(near(num(d, member, "Width"), 5.0), "{part}");
        }
    }
    // Disbanding removes the frame and its drawn members; the held shape stays.
    run(&mut s, "container.disband", json!({"ids": [copy]}));
    assert!(doc(&s).find_shape(Owner::Page(1), copy).is_none());
    // Deleting a design takes what it holds.
    run(&mut s, "shape.delete", json!({"ids": [c]}));
    assert!(doc(&s).find_shape(Owner::Page(1), a).is_none());
    assert!(doc(&s).find_shape(Owner::Page(1), c).is_none());
    check_session(&s).unwrap();
}

#[test]
fn a_design_is_not_ungrouped_into_pieces() {
    let (mut s, c) = nominal("elm-ledger");
    let before = snapshot(&s);
    let e = s.execute("shape.ungroup", &json!({"ids": [c]})).unwrap_err();
    assert!(e.to_string().contains("container") && e.to_string().contains("Disband"), "{e}");
    assert_eq!(snapshot(&s), before);
}

// ---- changing the style ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A drawing of an older kind: the old `strip` style round a shape, its title with a formatting of the person's own, and a connector glued to the container.
/// → (session, the member, the container, the connector, the shape at the other end)
fn old_container() -> (Session, u32, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a], "style": "strip", "heading": "Old words"}));
    run(&mut s, "text.format", json!({"ids": [c], "italic": true}));
    let other = drop_shape(&mut s, "rectangle", 8.0, 8.0);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": c}, "to": {"id": other}})));
    (s, a, c, line, other)
}

fn glued_to(d: &Document, line: u32) -> Vec<u32> {
    d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == line).map(|c| c.to_sheet).collect()
}

fn italic(d: &Document, id: u32) -> bool {
    shape_of(d, id)
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Character")
        .flat_map(|s| s.rows.iter())
        .any(|r| r.cells.get("Style").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).is_some_and(|n| n % 4.0 >= 2.0))
}

#[test]
fn an_old_container_takes_a_design_and_gives_it_back_with_its_words_members_settings_and_glue() {
    let (mut s, a, c, line, other) = old_container();
    run(&mut s, "container.margin", json!({"ids": [c], "margin": "wide"}));
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
    let old = snapshot(&s).document;
    let (box_before, margin_before) = (boxed(doc(&s), c), info(&mut s, &[c])[0]["margin"].clone());
    assert_eq!(run(&mut s, "container.style", json!({"ids": [c], "style": "marsh-header"}))["styled"], json!(1));
    let all = info(&mut s, &[c]);
    assert_eq!(all[0]["style"], "marsh-header");
    assert_eq!(all[0]["title"], "Old words");
    assert_eq!(all[0]["members"], json!([a]));
    assert_eq!(all[0]["margin"], margin_before, "the settings stay");
    assert_eq!(all[0]["resize"], "none");
    let d = doc(&s);
    assert_box_same(boxed(d, c), box_before);
    assert!(shape_of(d, c).text.is_none());
    assert!(
        shape_of(d, c).sheet.sections.iter().all(|s| !matches!(s.name.as_str(), "Geometry" | "Character" | "Paragraph")),
        "the old outline and text are on the members"
    );
    assert!(italic(d, part_id(d, c, "title")), "the person's italic stays on the words");
    assert_eq!(glued_to(d, line), [c, other]);
    check_session(&s).unwrap();
    // Back to an old style: one shape again, with the words and the italic, and no part left.
    run(&mut s, "container.style", json!({"ids": [c], "style": "strip"}));
    let d = doc(&s);
    let shape = shape_of(d, c);
    assert_eq!(shape.kind, ShapeType::Shape);
    assert!(shape.children.is_empty());
    assert!(italic(d, c));
    assert_eq!(info(&mut s, &[c])[0]["title"], "Old words");
    assert_eq!(info(&mut s, &[c])[0]["members"], json!([a]));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, old);
}

fn assert_box_same(got: (f64, f64, f64, f64), want: (f64, f64, f64, f64)) {
    assert!(near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3), "{got:?} vs {want:?}");
}

#[test]
fn a_design_changed_for_another_keeps_the_words_the_members_and_a_side_the_person_chose() {
    let (mut s, c) = nominal("marsh-header");
    let a = drop_shape(&mut s, "rectangle", 4.25, 5.3);
    assert_eq!(members(&mut s, c), [a]);
    let ids_before: Vec<u32> = parts(doc(&s), c).iter().map(|p| p.1).collect();
    // From a design's own side to the next one's own side: Marsh Header's top becomes Reed Sleeve's left.
    run(&mut s, "container.style", json!({"ids": [c], "style": "reed-sleeve"}));
    assert_eq!(info(&mut s, &[c])[0]["heading"], "left");
    // From Reed Sleeve's own side back to a top design's.
    run(&mut s, "container.style", json!({"ids": [c], "style": "sail-canopy"}));
    assert_eq!(info(&mut s, &[c])[0]["heading"], "top");
    // A side the person chose stays.
    run(&mut s, "container.heading", json!({"ids": [c], "side": "bottom"}));
    run(&mut s, "container.style", json!({"ids": [c], "style": "harbor-hinge"}));
    let all = info(&mut s, &[c]);
    assert_eq!(all[0]["heading"], "bottom");
    assert_eq!(all[0]["title"], "Title");
    assert_eq!(all[0]["members"], json!([a]));
    // The drawn members are the new design's, and the IDs are reused where they can be.
    let ids_after: Vec<u32> = parts(doc(&s), c).iter().map(|p| p.1).collect();
    assert!(ids_before.iter().any(|id| ids_after.contains(id)), "{ids_before:?} {ids_after:?}");
    check_session(&s).unwrap();
}

#[test]
fn a_title_colour_the_person_chose_stays_through_a_change_and_the_designs_own_follows_the_design() {
    let (mut s, c) = nominal("marsh-header");
    run(&mut s, "container.style", json!({"ids": [c], "style": "quarry-lane"}));
    let t = part_id(doc(&s), c, "title");
    assert_eq!(colour_of(doc(&s), t), INK, "the design's own ink follows the design");
    run(&mut s, "text.format", json!({"ids": [c], "color": "#112233"}));
    run(&mut s, "container.style", json!({"ids": [c], "style": "marsh-header"}));
    let t = part_id(doc(&s), c, "title");
    assert_eq!(colour_of(doc(&s), t), "#112233", "a colour the person chose stays");
    run(&mut s, "container.style", json!({"ids": [c], "style": "strip"}));
    assert_eq!(colour_of(doc(&s), c), "#112233");
}

fn colour_of(d: &Document, id: u32) -> String {
    shape_of(d, id)
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "Character")
        .and_then(|s| s.rows.first())
        .and_then(|r| r.cells.get("Color"))
        .and_then(|c| c.value.as_ref())
        .map(|v| v.text().to_owned())
        .unwrap_or_default()
}

#[test]
fn words_a_person_typed_on_a_drawn_member_are_never_lost_by_a_change() {
    // A second click picks a member, and typing there writes on it; a change of look or a turn draws the members again, so it is refused in words while one holds words of its own.
    let (mut s, c) = nominal("marsh-header");
    let body = part_id(doc(&s), c, "body");
    run(&mut s, "shape.set_text", json!({"id": body, "text": "Note on the body"}));
    let before = snapshot(&s);
    for (command, params) in [
        ("container.style", json!({"ids": [c], "style": "reed-sleeve"})),
        ("container.style", json!({"ids": [c], "style": "marsh-header"})),
        ("container.style", json!({"ids": [c], "style": "strip"})),
        ("container.heading", json!({"ids": [c], "rotate": true})),
    ] {
        let e = s.execute(command, &params).unwrap_err();
        assert!(e.to_string().contains(&format!("shape {body}")) && e.to_string().contains("words"), "{command} {params}: {e}");
        assert_eq!(snapshot(&s), before, "{command} {params}");
    }
    // The title stays the way to say the heading, and the words taken away, the change goes through.
    run(&mut s, "shape.set_text", json!({"id": body, "text": ""}));
    run(&mut s, "container.style", json!({"ids": [c], "style": "reed-sleeve"}));
    assert_eq!(info(&mut s, &[c])[0]["style"], "reed-sleeve");
}

#[test]
fn a_design_is_not_put_on_a_shape_that_is_no_container_or_on_a_swimlane_part() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let before = snapshot(&s);
    let e = s.execute("container.style", &json!({"ids": [a], "style": "marsh-header"})).unwrap_err();
    assert!(bad_params_msg(&e).contains("not a container"), "{e}");
    assert_eq!(snapshot(&s), before);
    let made = run(&mut s, "swimlane.create", json!({}));
    let lane = u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap();
    let before = snapshot(&s);
    let e = s.execute("container.style", &json!({"ids": [lane], "style": "marsh-header"})).unwrap_err();
    assert!(e.to_string().contains("swimlane"), "{e}");
    assert_eq!(snapshot(&s), before);
    assert_eq!(info(&mut s, &[lane])[0]["takes_designs"], false);
}

#[test]
fn an_unknown_design_name_is_refused_and_the_refusal_lists_both_sets() {
    let mut s = blank_session();
    let e = s.execute("container.add", &json!({"style": "marsh"})).unwrap_err();
    let words = bad_params_msg(&e);
    assert!(words.contains("no container style `marsh`") && words.contains("strip") && words.contains("marsh-header"), "{words}");
}

// ---- themes -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_design_on_a_themed_page_keeps_its_inks_and_its_corners_and_a_look_drawn_again_is_the_same() {
    // Tidepool gives every shape that follows its `Theme` style a rounding and its own colours; a design's inks and corners are its own.
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let (plain, c0) = nominal("marsh-header");
    let c = add_container(&mut s, json!({"style": "marsh-header", "heading": "Title", "x": 4.25, "y": 5.5}));
    assert_eq!(looks(doc(&s), c), looks(doc(&plain), c0));
    for (part, member) in parts(doc(&s), c) {
        assert_eq!(num(doc(&s), member, "Rounding"), 0.0, "{part}");
    }
    let links = |d: &Document| shape_of(d, c).children.iter().map(|m| m.sheet.links).collect::<Vec<_>>();
    let (before, drawing) = (links(doc(&s)), snapshot(&s));
    // The same look again is no step, and four turns are the drawing it was: the members follow the theme as a new shape does.
    assert_eq!(run(&mut s, "container.style", json!({"ids": [c], "style": "marsh-header"}))["styled"], json!(0));
    assert_eq!(snapshot(&s).undo_steps, drawing.undo_steps);
    for _ in 0..4 {
        run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
    }
    assert_eq!(links(doc(&s)), before);
    assert_eq!(snapshot(&s).document, drawing.document);
    // An older container changed to a design on the themed page follows it too, and back again keeps the theme's links.
    let old = add_container(&mut s, json!({"style": "strip", "x": 7.0, "y": 3.0}));
    run(&mut s, "container.style", json!({"ids": [old], "style": "marsh-header"}));
    assert!(shape_of(doc(&s), old).children.iter().all(|m| Some(&m.sheet.links) == before.first()), "{:?}", links(doc(&s)));
    check_session(&s).unwrap();
}

#[test]
fn every_drawn_member_sets_the_cells_a_theme_would_answer_and_that_change_what_it_draws() {
    // The `Theme` style leaves these to the theme: a line's cap and ends and the see-through of a line and a fill.
    let mut s = blank_session();
    for (n, (id, ..)) in (0_u32..).zip(DESIGNS.iter()) {
        let c = add_container(&mut s, json!({"style": id, "x": 2.0 + 3.6 * f64::from(n % 5), "y": 6.5 - 2.5 * f64::from(n / 5)}));
        for (part, member) in parts(doc(&s), c) {
            for cell in ["LineCap", "BeginArrow", "EndArrow", "LineColorTrans", "FillForegndTrans", "Rounding", "ShdwPattern", "FillGradientEnabled"]
            {
                let held = shape_of(doc(&s), member).sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
                assert_eq!(held, Some(0.0), "{id} {part} {cell}");
            }
        }
    }
}

/// The pixels of page 1, as a PNG export of it draws them.
fn pixels(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "dpi": 48, "page": 1}));
    std::fs::read(&path).unwrap()
}

#[test]
fn no_theme_or_variant_changes_a_designs_picture() {
    // A theme answers every themed cell a shape leaves unset (arrowheads, line caps, see-through): a design's members set theirs, so its picture is the one it had.
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"page": 1, "width": 20.0, "height": 8.0}));
    for (n, (id, ..)) in (0_u32..).zip(DESIGNS.iter()) {
        add_container(&mut s, json!({"style": id, "x": 2.0 + 3.6 * f64::from(n % 5), "y": 6.5 - 2.5 * f64::from(n / 5)}));
    }
    let plain = pixels(&mut s, &dir, "plain.png");
    let themes: Vec<String> =
        run(&mut s, "theme.list", json!({}))["themes"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    assert!(themes.len() > 4, "{themes:?}");
    let mut changed = Vec::new();
    for theme in &themes {
        for variant in 0..4 {
            run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
            if pixels(&mut s, &dir, &format!("{theme}-{variant}.png")) != plain {
                changed.push(format!("{theme} variant {variant}"));
            }
            run(&mut s, "edit.undo", json!({}));
        }
    }
    assert!(changed.is_empty(), "these themes change the picture: {changed:?}");
    // A design added to a themed page looks as one added to a plain page.
    let mut themed = blank_session();
    run(&mut themed, "page.size", json!({"page": 1, "width": 20.0, "height": 8.0}));
    run(&mut themed, "theme.apply", json!({"theme": "tidepool"}));
    for (n, (id, ..)) in (0_u32..).zip(DESIGNS.iter()) {
        add_container(&mut themed, json!({"style": id, "x": 2.0 + 3.6 * f64::from(n % 5), "y": 6.5 - 2.5 * f64::from(n / 5)}));
    }
    assert!(pixels(&mut themed, &dir, "added-themed.png") == plain, "a design added on a themed page draws as on a plain one");
}

// ---- files --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

/// Everything a design container draws, to four places (an `.odg` writes lengths to six): its answer, its box, each member's part, fill, line, formulas of the frame and points, and the title member's text
/// block.
fn drawn(s: &mut Session) -> Vec<Json> {
    let ids: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
    let four = |v: f64| (v * 1.0e4).round() / 1.0e4;
    ids.into_iter()
        .filter_map(|id| {
            let all = info(s, &[id]);
            let c = all.into_iter().next()?;
            let d = doc(s);
            let b = boxed(d, id);
            let members: Vec<Json> = parts(d, id)
                .into_iter()
                .map(|(part, member)| {
                    let points: Vec<Json> = paths(d, member).into_iter().flatten().map(|(k, x, y)| json!([k, four(x), four(y)])).collect();
                    // A colour counts only where it is drawn: a reader gives an undrawn fill or line its own.
                    let drawn =
                        |pattern: &str, colour: &str| (num(d, member, pattern) != 0.0).then(|| text_of(d, member, colour).to_ascii_lowercase());
                    json!([
                        part,
                        four(num(d, member, "Width")),
                        four(num(d, member, "Height")),
                        drawn("FillPattern", "FillForegnd"),
                        drawn("LinePattern", "LineColor"),
                        points
                    ])
                })
                .collect();
            Some(json!({"info": c, "box": [four(b.0), four(b.1), four(b.2), four(b.3)], "members": members}))
        })
        .collect()
}

/// A design to compare after a save and a reopening. An `.odg` reader numbers a group that nothing names by its place, so such a group's own `ID` is left out of the comparison there.
fn comparable(v: &Json, ext: &str) -> Json {
    let mut v = v.clone();
    let named = v["info"]["members"].as_array().is_some_and(|m| !m.is_empty());
    if ext == "odg"
        && !named
        && let Some(info) = v["info"].as_object_mut()
    {
        info.remove("id");
    }
    v
}

/// A drawing with all fifteen designs, three of them turned, one round two shapes.
fn gallery_page() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"page": 1, "width": 24.0, "height": 17.0}));
    for (n, (id, name, ..)) in (0_u32..).zip(DESIGNS.iter()) {
        let (column, row) = (n % 5, n / 5);
        let c = add_container(&mut s, json!({"style": id, "heading": name, "x": 2.5 + 4.5 * f64::from(column), "y": 14.0 - 3.0 * f64::from(row)}));
        if n % 5 == 0 {
            run(&mut s, "container.heading", json!({"ids": [c], "rotate": true}));
        }
    }
    let a = drop_shape(&mut s, "rectangle", 3.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    add_container(&mut s, json!({"ids": [a, b], "style": "silt-terrace", "heading": "Round two"}));
    s
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The design container whose heading says `title`.
fn titled(s: &mut Session, title: &str) -> u32 {
    let ids: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
    info(s, &ids)
        .iter()
        .find(|c| c["title"] == title)
        .map(|c| u32::try_from(c["id"].as_u64().unwrap()).unwrap())
        .unwrap_or_else(|| panic!("no `{title}`"))
}

fn first_design(s: &mut Session, style: &str) -> u32 {
    let ids: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
    info(s, &ids)
        .iter()
        .find(|c| c["style"] == style)
        .map(|c| u32::try_from(c["id"].as_u64().unwrap()).unwrap())
        .unwrap_or_else(|| panic!("no {style}"))
}

#[test]
fn designs_come_back_from_a_new_drawing_saved_in_each_format_and_follow_edits_after() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = gallery_page();
        let want = drawn(&mut s);
        assert_eq!(want.len(), 16);
        let dir = Dir::new();
        let path = dir.path(&format!("designs.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        // A `.diacraft`, a VSDX drawing and an `.odg` keep the members' formulas of the group (CONTAINER-DESIGN-FILES).
        let c = first_design(&mut back, "coil-frame");
        let member = part_id(doc(&back), c, "body");
        let held = formula_of(doc(&back), member, "Width");
        assert!(held.starts_with("GUARD("), "{ext}: {held}");
        let got = drawn(&mut back);
        assert_eq!(got.len(), want.len(), "{ext}");
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(comparable(g, ext), comparable(w, ext), "{ext}: {}", w["info"]["style"]);
        }
        // The formulas live on: a resize draws the design again, the title is typed and the heading turns.
        let c = first_design(&mut back, "coil-frame");
        run(&mut back, "shape.resize", json!({"id": c, "x": 1.0, "y": 1.0, "width": 6.0, "height": 4.0}));
        run(&mut back, "shape.set_text", json!({"id": c, "text": "After"}));
        run(&mut back, "container.heading", json!({"ids": [c], "side": "left"}));
        let d = doc(&back);
        for (part, member) in parts(d, c) {
            if part != "title" {
                assert!(near(num(d, member, "Width"), 6.0) && near(num(d, member, "Height"), 4.0), "{ext} {part}");
            }
        }
        assert_eq!(info(&mut back, &[c])[0]["title"], "After", "{ext}");
        check_session(&back).unwrap();
    }
}

#[test]
fn an_odg_save_writes_every_designs_outlines_for_other_programs_on_every_side() {
    // A part whose outline the writer cannot say is written as a rectangle, which hides the parts under it in another program (CONTAINER-DESIGN-FILES).
    for side in ["top", "right", "bottom", "left"] {
        let mut s = gallery_page();
        let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
        let designs: Vec<Json> = info(&mut s, &ids).iter().map(|c| c["id"].clone()).collect();
        assert_eq!(designs.len(), 16);
        run(&mut s, "container.heading", json!({"ids": designs, "side": side}));
        let dir = Dir::new();
        let saved = run(&mut s, "file.save_as", json!({"path": dir.path("sides.odg")}));
        assert_eq!(saved["warnings"], json!([]), "heading {side}");
    }
}

/// A save in place of an `.odg` is refused in words when the format cannot write the change, and writes nothing; Save As keeps it. A `.diacraft` and a VSDX drawing save every change. → the drawing to look at.
fn save_or_refuse(s: &mut Session, ext: &str, path: &str, dir: &Dir, what: &str) -> Session {
    let before = std::fs::read(path).unwrap();
    match s.execute("file.save", &json!({})) {
        Ok(_) => reopened(path),
        Err(e) => {
            assert_eq!(ext, "odg", "{what}: {e}");
            assert!(e.to_string().contains("could not be saved") || e.to_string().contains("not yet written"), "{what}: {e}");
            assert_eq!(std::fs::read(path).unwrap(), before, "{what}: nothing written");
            let other = dir.path("refused-as.diacraft");
            run(s, "file.save_as", json!({ "path": other }));
            reopened(&other)
        }
    }
}

#[test]
fn a_design_read_from_its_own_format_is_resized_in_place_and_its_other_changes_are_saved_or_refused_in_words() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = gallery_page();
        let dir = Dir::new();
        let path = dir.path(&format!("place.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        // A resize: the same shapes, drawn from the same formulas, in every format.
        let mut s = reopened(&path);
        let c = first_design(&mut s, "marsh-header");
        run(&mut s, "shape.resize", json!({"id": c, "x": 0.5, "y": 11.0, "width": 4.0, "height": 2.5}));
        let want = drawn(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        let got = drawn(&mut back);
        assert_eq!(
            got.iter().map(|v| comparable(v, ext)).collect::<Vec<_>>(),
            want.iter().map(|v| comparable(v, ext)).collect::<Vec<_>>(),
            "{ext}: the size"
        );
        // A title typed: an `.odg` read from a file cannot yet write every change of a container's words in place (nor an older container's), and says so.
        let mut s = reopened(&path);
        let c = first_design(&mut s, "marsh-header");
        run(&mut s, "shape.set_text", json!({"id": c, "text": "Typed"}));
        let mut back = save_or_refuse(&mut s, ext, &path, &dir, "a title");
        let c = first_design(&mut back, "marsh-header");
        assert_eq!(info(&mut back, &[c])[0]["title"], "Typed", "{ext}");
        // A change of look and a turn.
        let mut s = reopened(&path);
        let c = first_design(&mut s, "folio-tab");
        run(&mut s, "container.style", json!({"ids": [c], "style": "polder-rail"}));
        run(&mut s, "container.heading", json!({"ids": [c], "side": "right"}));
        let mut back = save_or_refuse(&mut s, ext, &path, &dir, "a look");
        let c = titled(&mut back, "Folio Tab");
        let all = info(&mut back, &[c]);
        assert_eq!((all[0]["style"].as_str(), all[0]["heading"].as_str()), (Some("polder-rail"), Some("right")), "{ext}");
        check_session(&back).unwrap();
    }
}

#[test]
fn a_drawing_read_from_an_odg_saves_these_design_changes_in_place_and_refuses_those_with_nothing_written() {
    // What the `.odg` writer can say in place (CONTAINER-DESIGN-FILES): a change of its own, not a change of a drawn member's cells or a new member of a group the file holds.
    let dir = Dir::new();
    let path = dir.path("limits.odg");
    let mut first = gallery_page();
    add_container(&mut first, json!({"x": 20.0, "y": 8.0, "style": "brackets", "heading": "Spare"}));
    run(&mut first, "file.save_as", json!({ "path": path }));
    let original = std::fs::read(&path).unwrap();
    type Step = fn(&mut Session);
    let saved: [(&str, Step); 7] = [
        ("resize", |s| {
            let c = first_design(s, "marsh-header");
            run(s, "shape.resize", json!({"id": c, "x": 0.5, "y": 11.0, "width": 4.0, "height": 2.5}));
        }),
        ("move", |s| {
            let c = first_design(s, "marsh-header");
            run(s, "shape.move", json!({"ids": [c], "dx": 0.25, "dy": 0.25}));
        }),
        ("margin", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "container.margin", json!({"ids": [c], "margin": 0.25}));
        }),
        ("lock", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "container.lock", json!({"ids": [c], "locked": true}));
        }),
        ("a new design", |s| {
            add_container(s, json!({"x": 20.0, "y": 12.0, "style": "sail-canopy", "heading": "New"}));
        }),
        ("delete", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "shape.delete", json!({"ids": [c]}));
        }),
        ("disband", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "container.disband", json!({"ids": [c]}));
        }),
    ];
    for (what, step) in saved {
        std::fs::write(&path, &original).unwrap();
        let mut s = reopened(&path);
        step(&mut s);
        let want: Vec<Json> = drawn(&mut s).iter().map(|v| comparable(v, "odg")).collect();
        s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{what}: {e}"));
        let got: Vec<Json> = drawn(&mut reopened(&path)).iter().map(|v| comparable(v, "odg")).collect();
        assert_eq!(got, want, "{what}");
    }
    let refused: [(&str, Step); 3] = [
        ("another design", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "container.style", json!({"ids": [c], "style": "polder-rail"}));
        }),
        ("a heading turn", |s| {
            let c = first_design(s, "folio-tab");
            run(s, "container.heading", json!({"ids": [c], "side": "right"}));
        }),
        ("an older container made a design", |s| {
            let c = first_design(s, "brackets");
            run(s, "container.style", json!({"ids": [c], "style": "sail-canopy"}));
        }),
    ];
    for (what, step) in refused {
        std::fs::write(&path, &original).unwrap();
        let mut s = reopened(&path);
        step(&mut s);
        let error = s.execute("file.save", &json!({})).expect_err(what).to_string();
        assert!(error.contains("saving does not yet write this change"), "{what}: {error}");
        assert_eq!(std::fs::read(&path).unwrap(), original, "{what}: nothing written");
    }
}

#[test]
fn a_drawing_made_before_the_designs_keeps_its_containers_and_takes_designs_after() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = blank_session();
        let a = drop_shape(&mut first, "rectangle", 3.0, 4.0);
        let old = add_container(&mut first, json!({"ids": [a], "style": "tint-strip", "heading": "Old"}));
        let empty = add_container(&mut first, json!({"x": 7.0, "y": 7.0, "style": "brackets"}));
        let dir = Dir::new();
        let path = dir.path(&format!("old.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        // Opened by this build, an old drawing holds its containers as they were; saved again with no edit, a `.diacraft` and a VSDX drawing are the bytes they were (an `.odg` writer writes a shape
        // with formula colours again, whatever it holds, as it does a plain filled rectangle).
        let mut s = reopened(&path);
        let before = std::fs::read(&path).unwrap();
        assert_eq!(info(&mut s, &[old])[0]["style"], "tint-strip", "{ext}");
        run(&mut s, "file.save", json!({}));
        if ext != "odg" {
            assert_eq!(std::fs::read(&path).unwrap(), before, "{ext}: no edit writes nothing new");
        }
        let mut s = reopened(&path);
        let before = std::fs::read(&path).unwrap();
        assert_eq!(info(&mut s, &[old])[0]["style"], "tint-strip", "{ext}: as it was after a save with no edit");
        let old_sheet = shape_of(doc(&s), old).clone();
        // A design added to it and the empty old container restyled; the other old one is as it was.
        let made = add_container(&mut s, json!({"x": 3.0, "y": 8.0, "style": "dune-pocket", "heading": "New"}));
        run(&mut s, "container.style", json!({"ids": [empty], "style": "sail-canopy"}));
        assert_eq!(shape_of(doc(&s), old), &old_sheet, "{ext}: the old container is untouched");
        let want = drawn(&mut s);
        let saved = s.execute("file.save", &json!({}));
        let mut back = match saved {
            Ok(_) => reopened(&path),
            Err(e) => {
                assert_eq!(ext, "odg", "{e}");
                assert_eq!(std::fs::read(&path).unwrap(), before, "nothing written");
                // A container of the file turned into a design is a group in the place of a shape, which no `.odg` save of this drawing writes yet.
                let other = dir.path("old-as.diacraft");
                run(&mut s, "file.save_as", json!({ "path": other }));
                reopened(&other)
            }
        };
        let got = drawn(&mut back);
        assert_eq!(got.iter().map(|v| comparable(v, ext)).collect::<Vec<_>>(), want.iter().map(|v| comparable(v, ext)).collect::<Vec<_>>(), "{ext}");
        let titles: Vec<Json> = got.iter().map(|v| v["info"]["title"].clone()).collect();
        assert!(titles.contains(&json!("New")), "{ext}: {titles:?} (the new container is {made})");
    }
}

#[test]
fn a_design_is_not_written_as_a_flat_odg_by_save_as_which_says_so() {
    let mut s = blank_session();
    add_container(&mut s, json!({"style": "tern-nest", "heading": "Flat"}));
    let want = drawn(&mut s);
    let dir = Dir::new();
    let path = dir.path("design.fodg");
    // No drawing is written as a flat file by Save As (an existing rule of the writer): the refusal says so and writes nothing, and the container is as it was.
    let e = s.execute("file.save_as", &json!({ "path": path })).unwrap_err();
    assert!(e.to_string().contains("not written by Save As"), "{e}");
    assert!(!std::path::Path::new(&path).exists());
    assert_eq!(drawn(&mut s), want);
}
