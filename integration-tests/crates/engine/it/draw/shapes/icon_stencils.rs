//! The seven Icons stencils (`/`: Accessibility, Body Parts, Bugs, Holidays, Landscape, Process, Puzzles and Games)
//! reached through the commands a person and a program use: `stencil.list`, `stencil.open`, `stencil.quick`, `stencil.search`, `shape.drop`,
//! `shape.actions`, `shape.run_action`, `edit.undo` and the saves. Each spec's inventory (SV1), units (SV2) and every master's M20 vector are checked
//! against the numbers the specs give (`icon_stencils/vectors.rs`), never against DiaCraft's own tables.

mod vectors;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_frame, shown_text_view};
use diacraft_engine::stencil::work;
use serde_json::{Value, json};

use crate::snapshot;
use crate::stencil::store::stencil_open::Dir;
use vectors::{FIRST_WORDS, KEYS, STENCILS, VECTORS};

const MM: f64 = 25.4;

/// A mapped master and an own drawing of each stencil that has both, and two mapped masters of the stencils that have no drawing of DiaCraft's.
const SAMPLES: [&str; 14] = [
    "icons-accessibility.blind",
    "icons-accessibility.speaker-phone",
    "icons-body-parts.bone",
    "icons-body-parts.skeleton",
    "icons-bugs.bug-under-magnifying-glass",
    "icons-bugs.ladybug",
    "icons-holidays.jack-o-lantern",
    "icons-holidays.candy-cane",
    "icons-landscape.lighthouse-scene",
    "icons-landscape.waterfall-scene",
    "icons-process.lightbulb-and-gear",
    "icons-process.cause-and-effect",
    "icons-games.dice",
    "icons-games.slot-machine-lose",
];

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A blank drawing of `units` (`us` or `metric`), whose page is unscaled.
fn blank(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

fn stencil_of(master: &str) -> &str {
    master.split('.').next().unwrap()
}

/// Drops master `master` of `stencil` at `(x, y)` and gives its id.
fn drop(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    id_of(&run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": x, "y": y, "page": page })))
}

/// Opens the built-in stencil and gives its entry of `stencil.list`, with its masters.
fn opened(s: &mut Session, stencil: &str) -> Value {
    run(s, "stencil.open", json!({ "id": stencil }));
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is open: {listed}")).clone()
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect()
}

/// A cell of the shape `id` on `page`, worked out (in inches for a length).
fn cell(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

fn direct(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    cell(doc, page, id, &CellAddr::direct(name)).unwrap_or_else(|| panic!("{id}: no {name}"))
}

/// The `Geometry` sections of the shape, as it holds them or inherits them.
fn geometry(doc: &Document, page: u32, id: u32) -> Vec<SectionKey> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    Resolver::new(doc).effective_sections(&SheetRef::Shape(at), "Geometry").unwrap_or_default()
}

/// The ids and names of the shape's members, in order (the outline form, then the glyph). An instance's member holds no name of its own: its name is
/// its master member's.
fn members(doc: &Document, page: u32, id: u32) -> Vec<(u32, String)> {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap();
    let master = shape.master.and_then(|m| doc.master(m));
    let name_of = |m: &diacraft_doc::Shape| {
        m.name.as_deref().map(str::to_owned).or_else(|| {
            let top = master?.shapes.get(0)?;
            let from = m.master_shape?;
            top.children.iter().find(|c| c.id == from).and_then(|c| c.name.as_deref().map(str::to_owned))
        })
    };
    shape.children.iter().map(|m| (m.id, name_of(m).unwrap_or_default())).collect()
}

/// The member of the shape named `name`.
fn member(doc: &Document, page: u32, id: u32, name: &str) -> u32 {
    members(doc, page, id).into_iter().find(|(_, n)| n == name).unwrap_or_else(|| panic!("{id}: no member {name}")).0
}

/// The sheets that draw the shape's picture: its members, or itself when it has none.
fn drawers(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let held: Vec<u32> = members(doc, page, id).into_iter().map(|(m, _)| m).collect();
    if held.is_empty() { vec![id] } else { held }
}

/// Whether a section of the shape draws: it has a line or a fill.
fn drawn(doc: &Document, page: u32, id: u32, key: &SectionKey) -> bool {
    let flag = |name: &str| cell(doc, page, id, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0);
    !(flag("NoLine") == 1.0 && flag("NoFill") == 1.0)
}

/// The row types of each `Geometry` section that draws, of the shape or its members.
fn row_types(doc: &Document, page: u32, id: u32) -> Vec<Vec<String>> {
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    for sheet in drawers(doc, page, id) {
        let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), sheet).unwrap());
        for key in geometry(doc, page, sheet).iter().filter(|key| drawn(doc, page, sheet, key)) {
            out.push(res.effective_rows(&at, key).unwrap().iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect());
        }
    }
    out
}

/// The `NoFill` of each `Geometry` section of one sheet.
fn no_fills(doc: &Document, page: u32, id: u32) -> Vec<f64> {
    geometry(doc, page, id).iter().map(|key| cell(doc, page, id, &CellAddr::in_section("Geometry", key.ix, "NoFill")).unwrap_or(0.0)).collect()
}

/// The locks of a sheet that are on.
fn locks_on(doc: &Document, page: u32, id: u32) -> Vec<&'static str> {
    ["LockWidth", "LockHeight", "LockAspect", "LockMoveX", "LockMoveY", "LockRotate", "LockDelete", "LockGroup", "LockTextEdit"]
        .into_iter()
        .filter(|lock| cell(doc, page, id, &CellAddr::direct(lock)).unwrap_or(0.0) != 0.0)
        .collect()
}

// ---- SV1: the inventory --------------------------------------------------------------------------------------------------------------------

#[test]
fn sv1_the_icons_category_holds_the_seven_stencils_closed_with_the_specs_masters_in_order() {
    let mut s = blank("metric");
    let listed = run(&mut s, "stencil.list", json!({}));
    let mut total = 0;
    for (stencil, title, order, _) in &STENCILS {
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == *stencil).unwrap_or_else(|| panic!("{stencil}: {listed}"));
        assert_eq!(entry["name"], *title, "{stencil}");
        assert_eq!(entry["category"], "Icons", "{stencil}");
        assert!(!ids(&listed["stencils"]).iter().any(|id| id == stencil), "{stencil}: closed in a new session");
        let opened = opened(&mut s, stencil);
        assert_eq!(ids(&opened["masters"]), *order, "{stencil}: DiaCraft's order");
        for m in opened["masters"].as_array().unwrap() {
            let (_, _, name) = KEYS.iter().find(|(_, id, _)| m["id"] == *id).unwrap();
            assert_eq!(m["name"], *name, "{m}");
            assert_ne!(m["hidden"], true, "{m}: every icon is shown");
        }
        total += order.len();
    }
    assert_eq!(total, 160, "the seven specs' masters");
}

#[test]
fn sv1_the_quick_shapes_are_the_four_the_reference_shows_above_its_divider() {
    let mut s = blank("metric");
    for (stencil, _, _, names) in &STENCILS {
        let quick = run(&mut s, "stencil.quick", json!({ "stencil": stencil }));
        let got: Vec<String> = ids(&quick["stencils"][0]["masters"]);
        let want: Vec<&str> = names
            .iter()
            .map(|n| {
                let flat = |t: &str| t.replace(' ', "").to_lowercase();
                KEYS.iter().find(|(r, id, name)| stencil_of(id) == *stencil && (flat(r) == flat(n) || flat(name) == flat(n))).unwrap().1
            })
            .collect();
        assert_eq!(got, want, "{stencil}: {quick}");
    }
}

#[test]
fn sv1_search_finds_each_master_by_its_name_its_first_word_and_its_import_key_while_it_is_closed() {
    let mut s = blank("metric");
    for (reference, id, name) in &KEYS {
        let stencil = stencil_of(id);
        let word = FIRST_WORDS.iter().find(|(m, _)| m == id).unwrap().1;
        for text in [*name, word, *reference] {
            let found = run(&mut s, "stencil.search", json!({ "text": text }));
            let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == stencil).unwrap_or_else(|| panic!("{text}: {found}"));
            assert!(ids(&group["masters"]).iter().any(|m| m == id), "{text} finds {id}: {group}");
        }
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the icon table's fixture index is below 160, exact in f64")]
fn sv1_a_drawing_that_names_the_reference_master_drops_diacrafts() {
    let mut s = blank("metric");
    for (n, (reference, id, name)) in KEYS.iter().enumerate() {
        let shape = drop(&mut s, stencil_of(id), reference, 1.0 + (n % 10) as f64, 1.0 + (n / 10) as f64);
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page(&s)), shape).unwrap();
        let master = doc.shape(&at).unwrap().master.unwrap();
        assert_eq!(doc.master(master).unwrap().name.as_deref(), Some(*name), "{reference} is {id}");
    }
}

// ---- SV2: the units --------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the icon table's fixture index is below 160, exact in f64")]
fn sv2_with_no_us_size_known_each_master_drops_at_its_metric_size_in_a_us_drawing_too() {
    for units in ["us", "metric"] {
        let mut s = blank(units);
        for (n, (_, _, master, w, h)) in VECTORS.iter().enumerate() {
            let shape = drop(&mut s, stencil_of(master), master, 0.5 + (n % 10) as f64, 0.5 + (n / 10) as f64 * 0.6);
            let f = shape_frame(s.document().unwrap(), page(&s), shape).unwrap();
            assert!(
                (f.width * MM - w).abs() < 0.006 && (f.height * MM - h).abs() < 0.006,
                "{units} {master}: {} × {} mm",
                f.width * MM,
                f.height * MM
            );
        }
    }
}

// ---- the M20 vectors --------------------------------------------------------------------------------------------------------------------

#[test]
fn m20_each_master_drops_at_its_box_with_four_points_the_first_at_the_middle_of_its_right_side_and_only_lockgroup_on() {
    let mut bad = Vec::new();
    for (spec, vector, master, w, h) in &VECTORS {
        let mut s = blank("metric");
        let id = drop(&mut s, stencil_of(master), master, 4.0, 4.0);
        let (doc, p) = (s.document().unwrap().clone(), page(&s));
        let f = shape_frame(&doc, p, id).unwrap();
        if (f.width * MM - w).abs() >= 0.006 || (f.height * MM - h).abs() >= 0.006 {
            bad.push(format!("{spec} {vector} {master}: a box of {:.3} × {:.3} mm", f.width * MM, f.height * MM));
        }
        let points = connection_points(&doc, p, id);
        let share = |x: f64, y: f64| ((x - (f.pin_x - f.width / 2.0)) / f.width, (y - (f.pin_y - f.height / 2.0)) / f.height);
        let got: Vec<(f64, f64)> = points.iter().map(|pt| share(pt.x, pt.y)).collect();
        let want = [(1.0, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)];
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
        if got.len() != 4 || !got.iter().zip(want).all(|(a, b)| near(*a, b)) {
            bad.push(format!("{spec} {vector} {master}: points at {got:?}"));
        }
        let locks = locks_on(&doc, p, id);
        if locks != ["LockGroup"] {
            bad.push(format!("{spec} {vector} {master}: locks {locks:?}"));
        }
        // M4: a group of two members, the glyph and its outline form, each the group's box and with no lock of its own.
        let held = members(&doc, p, id);
        let names: Vec<&str> = held.iter().map(|(_, n)| n.as_str()).collect();
        if names != ["Outline form", "Glyph"] {
            bad.push(format!("{spec} {vector} {master}: members {names:?}"));
        }
        for (m, name) in &held {
            let mf = shape_frame(&doc, p, *m).unwrap();
            if (mf.width - f.width).abs() > 1e-9 || (mf.height - f.height).abs() > 1e-9 || !locks_on(&doc, p, *m).is_empty() {
                bad.push(format!("{spec} {vector} {master}: member {name} is {} × {} with locks {:?}", mf.width, mf.height, locks_on(&doc, p, *m)));
            }
        }
    }
    assert!(bad.is_empty(), "{} vectors fail:\n{}", bad.len(), bad.join("\n"));
}

// ---- the picture: editable geometry, the drawing mode, the caption ----------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the icon table's fixture index is below 160, exact in f64")]
fn each_master_draws_its_picture_as_editable_relative_rows_inside_its_box_with_no_text_on_drop() {
    let mut s = blank("metric");
    for (n, (_, _, master, _, _)) in VECTORS.iter().enumerate() {
        let id = drop(&mut s, stencil_of(master), master, 0.5 + (n % 10) as f64, 0.5 + (n / 10) as f64 * 0.6);
        let (doc, p) = (s.document().unwrap(), page(&s));
        let types = row_types(doc, p, id);
        assert!(!types.is_empty() && types.len() <= 64, "{master}: {} sections", types.len());
        for section in &types {
            assert_eq!(section.first().map(String::as_str), Some("RelMoveTo"), "{master}");
            assert!(
                section.iter().all(|t| matches!(t.as_str(), "RelMoveTo" | "RelLineTo" | "RelQuadBezTo" | "RelCubBezTo")),
                "{master}: {section:?}"
            );
        }
        // Every point of the picture is a share of the box, and the stroke stays inside it.
        let res = Resolver::new(doc);
        let weight = direct(doc, p, id, "LineWeight");
        let (w, h) = (direct(doc, p, id, "Width"), direct(doc, p, id, "Height"));
        for sheet in drawers(doc, p, id) {
            let at = SheetRef::Shape(doc.find_shape(Owner::Page(p), sheet).unwrap());
            assert_eq!(direct(doc, p, sheet, "LineWeight"), weight, "{master}: one weight");
            assert_eq!(direct(doc, p, sheet, "LineCap"), 0.0, "{master}: round ends");
            for key in geometry(doc, p, sheet).iter().filter(|key| drawn(doc, p, sheet, key)) {
                for row in res.effective_rows(&at, key).unwrap() {
                    for (name, side) in [("X", w), ("Y", h), ("A", w), ("B", h), ("C", w), ("D", h)] {
                        if let Some(v) = cell(doc, p, sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name)) {
                            // A curve's control point may stand a little outside the box the curve keeps to.
                            assert!((-0.25..=1.25).contains(&v), "{master}: {name} {v}");
                            if name == "X" || name == "Y" {
                                assert!(v * side >= weight / 2.0 - 1e-6 && v * side <= side - weight / 2.0 + 1e-6, "{master}: {name} {v} of {side}");
                            }
                        }
                    }
                }
            }
        }
        assert!(geometry(doc, p, id).is_empty(), "{master}: the group draws through its members");
        assert!(weight > 0.0 && weight < 0.1, "{master}: the stroke is {weight} in");
        let shown = shown_text_view(doc, p, id).map(|v| v.chars).unwrap_or_default();
        assert!(shown.trim().is_empty(), "{master}: no text on drop, not {shown:?}");
    }
}

/// **Typing on a dropped icon puts the words on the group** : the group is the text edit target, so `shape.set_text`
/// on it keeps the words there, and no member holds them.
#[test]
fn typing_on_a_dropped_icon_puts_the_words_on_the_group() {
    let mut s = blank("metric");
    let id = drop(&mut s, "icons-landscape", "icons-landscape.lighthouse-scene", 3.0, 3.0);
    let (doc, p) = (s.document().unwrap(), page(&s));
    assert_eq!(direct(doc, p, id, "IsTextEditTarget"), 1.0, "the group takes the words");
    for (m, name) in members(doc, p, id) {
        let held = doc.shape(&doc.find_shape(Owner::Page(p), m).unwrap()).unwrap();
        assert!(held.sheet.cell("TxtWidth").is_none(), "the {name} holds no text block");
    }
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Harbour" }));
    assert_eq!(shown_text_view(s.document().unwrap(), p, id).unwrap().chars, "Harbour");
    for (m, name) in members(s.document().unwrap(), p, id) {
        assert!(shown_text_view(s.document().unwrap(), p, m).is_none_or(|v| v.chars.is_empty()), "the {name} holds none of it");
    }
}

#[test]
fn the_caption_block_hangs_under_the_picture_an_inch_wide_and_the_group_holds_the_words() {
    let mut s = blank("metric");
    let id = drop(&mut s, "icons-bugs", "icons-bugs.bee", 3.0, 3.0);
    let (doc, p) = (s.document().unwrap(), page(&s));
    // The words are the group's : the group is the text edit target, and no member holds a block.
    let group = doc.shape(&doc.find_shape(Owner::Page(p), id).unwrap()).unwrap().clone();
    assert!(group.sheet.cell("IsTextEditTarget").is_none(), "the group takes typing by default");
    assert_eq!(direct(doc, p, id, "IsTextEditTarget"), 1.0, "typing on the group stays on the group");
    assert!((direct(doc, p, id, "TxtWidth") - 1.0).abs() < 1e-9);
    assert!((direct(doc, p, id, "TxtHeight") - 0.311).abs() < 1e-9);
    assert_eq!(direct(doc, p, id, "TxtPinY"), 0.0, "pinned to the bottom edge");
    assert!((direct(doc, p, id, "TxtLocPinY") - 0.311).abs() < 1e-9, "the block hangs from its top");
    assert!((direct(doc, p, id, "TxtPinX") - direct(doc, p, id, "Width") / 2.0).abs() < 1e-9);
    assert_eq!(direct(doc, p, id, "VerticalAlign"), 0.0, "a longer caption grows down from the picture");
    for (m, name) in members(doc, p, id) {
        let held = doc.shape(&doc.find_shape(Owner::Page(p), m).unwrap()).unwrap();
        for cell in ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinY", "VerticalAlign"] {
            assert!(held.sheet.cell(cell).is_none(), "the {name} holds no caption, and not {cell}");
        }
    }
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Pollinator" }));
    assert_eq!(shown_text_view(s.document().unwrap(), p, id).unwrap().chars, "Pollinator");
}

/// The menu items of the shape: `(label, row, checked)`.
fn menu(s: &mut Session, id: u32) -> Vec<(String, String, bool)> {
    let answer = run(s, "shape.actions", json!({ "id": id }));
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["label"].as_str().unwrap().to_owned(), i["row"].as_str().unwrap().to_owned(), i["checked"] == true))
        .collect()
}

#[test]
fn solid_line_and_monoline_fill_or_open_the_closed_shapes_one_undo_step_each_and_a_refused_item_changes_nothing() {
    let mut s = blank("metric");
    // The dice's box is a closed shape; its pips are dots the stroke draws whole.
    let id = drop(&mut s, "icons-games", "icons-games.dice", 3.0, 3.0);
    let p = page(&s);
    let items = menu(&mut s, id);
    let labels: Vec<(&str, bool)> = items.iter().map(|(l, _, c)| (l.as_str(), *c)).collect();
    assert_eq!(labels, [("Solid Line", true), ("Monoline", false)], "Solid Line is checked on drop");
    let (outline, glyph) = (member(s.document().unwrap(), p, id, "Outline form"), member(s.document().unwrap(), p, id, "Glyph"));
    let fills = no_fills(s.document().unwrap(), p, outline);
    assert_eq!(fills, [0.0], "the outline form holds the box, filled: {fills:?}");
    assert!(no_fills(s.document().unwrap(), p, glyph).iter().all(|f| *f == 1.0), "the glyph's pips never fill");
    let steps = snapshot(&s).undo_steps;
    let monoline = items.iter().find(|(l, ..)| l == "Monoline").unwrap().1.clone();
    run(&mut s, "shape.run_action", json!({ "id": id, "row": monoline }));
    assert!(no_fills(s.document().unwrap(), p, outline).iter().all(|f| *f == 1.0), "Monoline fills nothing");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    let checked: Vec<bool> = menu(&mut s, id).iter().map(|(_, _, c)| *c).collect();
    assert_eq!(checked, [false, true]);
    // The checked item again changes nothing and records no step.
    let before = snapshot(&s);
    run(&mut s, "shape.run_action", json!({ "id": id, "row": monoline }));
    assert_eq!((snapshot(&s).undo_steps, snapshot(&s).document == before.document), (before.undo_steps, true));
    // An item the shape does not have is refused, and nothing changes.
    assert!(s.execute("shape.run_action", &json!({ "id": id, "row": "NoSuchRow" })).is_err());
    assert_eq!((snapshot(&s).undo_steps, snapshot(&s).document == before.document), (before.undo_steps, true));
    let solid = items.iter().find(|(l, ..)| l == "Solid Line").unwrap().1.clone();
    run(&mut s, "shape.run_action", json!({ "id": id, "row": solid }));
    assert_eq!(no_fills(s.document().unwrap(), p, outline), fills, "Solid Line fills the box again");
    assert_eq!(snapshot(&s).undo_steps, steps + 2);
    run(&mut s, "edit.undo", json!({}));
    assert!(no_fills(s.document().unwrap(), p, outline).iter().all(|f| *f == 1.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(no_fills(s.document().unwrap(), p, outline), fills);
}

// ---- the lazy catalogue -------------------------------------------------------------------------------------------------------------------

#[test]
fn listing_and_searching_the_icons_build_no_geometry_and_a_drop_builds_one_master() {
    let mut s = blank("metric");
    work::reset();
    for (stencil, ..) in &STENCILS {
        run(&mut s, "stencil.open", json!({ "id": stencil }));
    }
    run(&mut s, "stencil.list", json!({}));
    for text in ["bug", "skull", "Wheel Chair Access", "Spider web", "puzzle"] {
        run(&mut s, "stencil.search", json!({ "text": text }));
    }
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing and a search make no master: {c:?}");
    drop(&mut s, "icons-holidays", "icons-holidays.pumpkin", 3.0, 3.0);
    assert_eq!(work::counts().masters, 1, "a drop makes its master alone: {:?}", work::counts());
}

// ---- files -----------------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the icon table's fixture index is below 160, exact in f64")]
fn each_sample_reopens_from_diacraft_vsdx_and_odg_as_its_group_of_two_with_its_strokes_as_editable_geometry_and_its_caption() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank("metric");
        let mut want = Vec::new();
        for (n, master) in SAMPLES.iter().enumerate() {
            let id = drop(&mut s, stencil_of(master), master, 1.0 + (n % 5) as f64 * 1.5, 1.0 + (n / 5) as f64 * 1.5);
            let (doc, p) = (s.document().unwrap(), page(&s));
            let f = shape_frame(doc, p, id).unwrap();
            let names: Vec<String> = members(doc, p, id).into_iter().map(|(_, n)| n).collect();
            want.push((id, *master, f.width, f.height, names, row_types(doc, p, id).len()));
        }
        let captioned = want[0].0;
        run(&mut s, "shape.set_text", json!({ "id": captioned, "text": "Seen" }));
        let dir = Dir::new();
        let path = dir.path(&format!("icons.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let (doc, p) = (back.document().unwrap(), page(&back));
        for (id, master, w, h, names, sections) in want {
            let f = shape_frame(doc, p, id).unwrap_or_else(|| panic!("{ext} {master}: the shape is back"));
            assert!((f.width - w).abs() < 1e-3 && (f.height - h).abs() < 1e-3, "{ext} {master}: {} × {}", f.width, f.height);
            let back_names: Vec<String> = members(doc, p, id).into_iter().map(|(_, n)| n).collect();
            assert_eq!(back_names.len(), 2, "{ext} {master}: a group of two members, not {back_names:?}");
            if ext != "odg" {
                assert_eq!(back_names, names, "{ext} {master}: the glyph and its outline form");
            }
            let types = row_types(doc, p, id);
            assert!(!types.is_empty(), "{ext} {master}: geometry");
            let rows: usize = types.iter().map(Vec::len).sum();
            assert!(rows > 3, "{ext} {master}: {rows} rows, each a cell a person can edit");
            if ext != "odg" {
                assert_eq!(types.len(), sections, "{ext} {master}: the same sections");
            }
            assert!(types.iter().all(|t| t.first().is_some_and(|r| r.ends_with("MoveTo"))), "{ext} {master}: {types:?}");
        }
        assert_eq!(shown_text_view(doc, p, captioned).map(|v| v.chars).as_deref(), Some("Seen"), "{ext}: the caption is back on the group");
    }
}

/// **An icon's caption on the group rides through an `.odg` on both writer paths** : the model writer (Save As
/// to an `.odg`) and a save into an opened `.odg` each keep the group's words on the group, in its face and nowhwere else.
#[test]
fn an_icons_caption_on_the_group_rides_through_an_odg_on_both_writer_paths() {
    let dir = Dir::new();
    let mut s = blank("metric");
    let id = drop(&mut s, "icons-bugs", "icons-bugs.bee", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Seen" }));
    let path = dir.path("icons-model.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let p = page(&back);
    assert_eq!(
        shown_text_view(back.document().unwrap(), p, id).map(|v| v.chars).as_deref(),
        Some("Seen"),
        "the model writer keeps the group's caption"
    );
    run(&mut back, "shape.set_text", json!({ "id": id, "text": "Typed" }));
    let saved = run(&mut back, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    let p = page(&again);
    assert_eq!(
        shown_text_view(again.document().unwrap(), p, id).map(|v| v.chars).as_deref(),
        Some("Typed"),
        "the file writer keeps the group's caption"
    );
}

/// **An icon's caption on the group rides through `.vsdx` and `.diacraft`** .
#[test]
fn an_icons_caption_on_the_group_rides_through_vsdx_and_diacraft() {
    for ext in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let mut s = blank("metric");
        let id = drop(&mut s, "icons-process", "icons-process.arrow-circle", 3.0, 3.0);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "Back" }));
        let path = dir.path(&format!("icons.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let p = page(&back);
        assert_eq!(shown_text_view(back.document().unwrap(), p, id).map(|v| v.chars).as_deref(), Some("Back"), "{ext}: the caption is on the group");
    }
}
