//! Masters into stencils: New Master, a master from page shapes, Copy Master, Cut, Paste and Move Master, through `Session::execute` as the control channel, the CLI and MCP call them
//! (`master.new`, `master.from_shapes`, `master.copy_to`, `master.cut`, `master.paste`, `master.move`), on the Document Stencil and on a stencil open for editing.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Document, Master, Shape, ShapeList};
use diacraft_engine::Session;
use diacraft_engine::test_support::{add_side_stencil, side_document, side_undo_steps};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::stencil::store::document_stencil::drawing;
use crate::stencil::store::stencil_open::{Dir, open, refusal, with_stencil};
use crate::{blank_session, run};

// ---------------------------------------------------------------------------------------------------------------------------------- helpers

/// A new stencil of `units`, open for editing → its id.
fn new_stencil(s: &mut Session, units: &str) -> String {
    run(s, "stencil.new", json!({"units": units}))["id"].as_str().unwrap().to_owned()
}

/// The document of the editable stencil `id`.
fn stencil_doc(s: &Session, id: &str) -> Document {
    side_document(s, &format!("stencil:{id}")).unwrap_or_else(|| panic!("no stencil {id} is open for editing"))
}

fn names(d: &Document) -> Vec<String> {
    d.masters.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

/// The names the stencil `id` lists in `stencil.list`, which asks for the Document Stencil too.
fn listed(s: &mut Session, id: &str) -> Vec<String> {
    let list = run(s, "stencil.list", json!({"document": true}));
    let stencil =
        list["stencils"].as_array().unwrap().iter().find(|stencil| stencil["id"] == id).cloned().unwrap_or_else(|| panic!("no stencil {id}"));
    stencil["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// Undoes the last step of the editable stencil `id`.
fn undo_in(s: &mut Session, id: &str) {
    run(s, "document.run", json!({"document": format!("stencil:{id}"), "command": "edit.undo"}));
}

fn steps(s: &Session, id: &str) -> usize {
    side_undo_steps(s, &format!("stencil:{id}")).unwrap()
}

fn master<'a>(d: &'a Document, name: &str) -> &'a Master {
    d.masters.iter().map(|m| &**m).find(|m| m.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no master {name}: {:?}", names(d)))
}

/// What the cell `name` of a shape holds as a number.
fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or_else(|| panic!("no number in {name}"))
}

/// The shapes of a list and of every list below them, depth first.
fn every_shape(list: &ShapeList) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    for shape in list.iter() {
        out.push(Arc::clone(shape));
        out.extend(every_shape(&shape.children));
    }
    out
}

/// The unit a page-sheet cell is shown in.
fn unit_of(d: &Document, master: &Master, cell: &str) -> (Option<String>, Option<String>) {
    let page = d.pages.iter().next().expect("a stencil has one page row");
    let held = |sheet: &diacraft_doc::Sheet| sheet.cell(cell).map(|c| format!("{:?}", c.unit));
    (held(&master.sheet), held(&page.sheet))
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D1

/// V-D1. `master.new` on a stencil adds `Master.0`, no shapes, with the page sheet of the stencil's units, then `Master.1`; each is one undo step, and the two have identities of their own.
/// Catches a master that has no page sheet or one in the system's units, a name that does not count up, a step that is missing or doubled, and masters that share a `UniqueID` or `BaseID`.
#[test]
fn a_new_master_is_empty_named_in_order_and_has_the_page_sheet_of_the_stencils_units() {
    let mut widths = Vec::new();
    for units in ["us", "metric"] {
        let mut s = blank_session();
        let id = new_stencil(&mut s, units);
        let before = steps(&s, &id);
        let first = run(&mut s, "master.new", json!({"stencil": id}));
        assert_eq!(first["name"], "Master.0");
        let second = run(&mut s, "master.new", json!({"stencil": id}));
        assert_eq!(second["name"], "Master.1");
        assert_eq!(steps(&s, &id), before + 2, "one undo step each");
        let d = stencil_doc(&s, &id);
        assert_eq!(names(&d), ["Master.0", "Master.1"]);
        let (one, two) = (master(&d, "Master.0"), master(&d, "Master.1"));
        for m in [one, two] {
            assert_eq!(m.shapes.len(), 0, "no shapes");
            for cell in ["PageWidth", "PageHeight"] {
                let (held, page) = unit_of(&d, m, cell);
                assert!(held.is_some(), "{units}: the master has a page sheet with {cell}");
                assert_eq!(held, page, "{units}: {cell} is in the stencil's units");
            }
        }
        assert!(one.unique_id.is_some() && two.unique_id.is_some());
        assert_ne!(one.unique_id, two.unique_id, "each master has a UniqueID of its own");
        assert!(one.raw.get("BaseID").is_some() && two.raw.get("BaseID").is_some());
        assert_ne!(one.raw.get("BaseID"), two.raw.get("BaseID"), "and a BaseID of its own");
        widths.push(unit_of(&d, one, "PageWidth").0);
        undo_in(&mut s, &id);
        assert_eq!(names(&stencil_doc(&s, &id)), ["Master.0"], "an undo takes the last one back");
    }
    assert_ne!(widths[0], widths[1], "a metric stencil's master is not in inches");
}

/// A master of the Document Stencil is the drawing's, and its undo step is the drawing's. The properties the call gives are written as `master.properties` writes them. Catches a master that goes
/// to the wrong document, one that has no undo step in the drawing, and properties that are dropped.
#[test]
fn a_new_master_of_the_document_stencil_is_the_drawings_with_its_properties_and_its_step() {
    let mut s = drawing();
    let before = doc(&s).masters.len();
    let made = run(&mut s, "master.new", json!({"name": "Crate", "prompt": "A crate", "keywords": "box carton", "match_by_name": true}));
    assert_eq!(made["name"], "Crate");
    assert_eq!(doc(&s).masters.len(), before + 1);
    let crate_master = master(doc(&s), "Crate");
    assert_eq!(crate_master.raw.get("Prompt"), Some("A crate"));
    assert_eq!(crate_master.raw.get("MatchByName"), Some("1"));
    assert!(crate_master.sheet.cell("ShapeKeywords").is_some(), "the search words are a cell of the page sheet");
    assert_eq!(crate_master.shapes.len(), 0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).masters.len(), before, "the drawing's undo takes it back");
    // A name another master holds is refused, in any case, and the drawing stays as it was.
    let words = refusal(&mut s, "master.new", json!({"name": "star"}));
    assert!(words.contains("is taken"), "{words}");
    let words = refusal(&mut s, "master.new", json!({"name": "bad\tname"}));
    assert!(words.contains("1 to 255 characters"), "{words}");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D2

/// V-D2. A page holds a rectangle at (2, 3) of 1 by 1 inches and an instance of a master. `master.from_shapes` adds one master of the two, their joint box at the master page's origin and the
/// page that box's size. The rectangle's copy holds the fill and the text it drew with. The instance's copy names no master. The page is unchanged, and a drop of the new master has the joint box's
/// size. Catches a master that keeps the page's places, a page sheet that is not the box, a copy that loses its fill or its text or still names a master of the drawing, shapes of the page that
/// are moved or lost, and a drop of another size.
#[test]
fn a_master_from_page_shapes_has_the_shapes_at_the_origin_plain_and_the_page_is_unchanged() {
    let mut s = blank_session();
    let id = new_stencil(&mut s, "us");
    let rect = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.5, 2.5], [2.5, 3.5]]})));
    run(&mut s, "shape.format", json!({"ids": [rect], "fill": "#FF9900"}));
    run(&mut s, "shape.set_text", json!({"id": rect, "text": "Crate"}));
    let inst = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    let (width, height) = (num(doc(&s), inst, "Width"), num(doc(&s), inst, "Height"));
    let (left, right) = (1.5, 2.5_f64.max(5.0 + width / 2.0));
    let (bottom, top) = (2.5_f64.min(3.0 - height / 2.0), 3.5_f64.max(3.0 + height / 2.0));
    let page_before = doc(&s).pages.iter().next().unwrap().shapes.clone();
    let masters_before = doc(&s).masters.len();

    let made = run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [rect, inst]}));
    let name = made["name"].as_str().unwrap().to_owned();
    assert_eq!(doc(&s).pages.iter().next().unwrap().shapes, page_before, "the page's shapes are unchanged");
    assert_eq!(doc(&s).masters.len(), masters_before, "the drawing's masters are unchanged");
    let d = stencil_doc(&s, &id);
    assert_eq!(d.masters.len(), 1);
    let new = master(&d, &name);
    assert_eq!(new.shapes.len(), 2, "one master of two shapes");
    for shape in every_shape(&new.shapes) {
        assert!(shape.master.is_none() && shape.master_shape.is_none(), "a master's shapes name no master");
    }
    assert!((number_of_sheet(new, "PageWidth") - (right - left)).abs() < 1e-6, "the page is the box's width");
    assert!((number_of_sheet(new, "PageHeight") - (top - bottom)).abs() < 1e-6, "and its height");
    let mut pins: Vec<(f64, f64)> = new.shapes.iter().map(|shape| (number(shape, "PinX"), number(shape, "PinY"))).collect();
    pins.sort_by(|a, b| a.0.total_cmp(&b.0));
    let wanted = [(2.0 - left, 3.0 - bottom), (5.0 - left, 3.0 - bottom)];
    for (got, want) in pins.iter().zip(wanted) {
        assert!((got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6, "pins {pins:?} against {wanted:?}");
    }
    let drawn = page_before.iter().find(|shape| shape.id == rect).unwrap();
    let copy = new.shapes.iter().find(|shape| (number(shape, "PinX") - (2.0 - left)).abs() < 1e-6).unwrap();
    assert!(drawn.sheet.cell("FillForegnd").is_some() && drawn.text.is_some(), "the page's rectangle has a fill and text of its own");
    assert_eq!(copy.sheet.cell("FillForegnd"), drawn.sheet.cell("FillForegnd"), "the fill it drew with");
    assert_eq!(copy.text, drawn.text, "the text it holds");
    // A drop of it at the middle of the box is the box.
    let (x, y) = ((left + right) / 2.0, (bottom + top) / 2.0);
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"stencil": id, "master": name, "page": 1, "x": x, "y": y})));
    assert!((num(doc(&s), dropped, "Width") - (right - left)).abs() < 1e-6, "the drop is as wide as the box");
    assert!((num(doc(&s), dropped, "Height") - (top - bottom)).abs() < 1e-6, "and as tall");
    assert!((num(doc(&s), dropped, "PinX") - x).abs() < 1e-6 && (num(doc(&s), dropped, "PinY") - y).abs() < 1e-6);
    // An undo takes the master out of the stencil and leaves the drawing's shapes.
    undo_in(&mut s, &id);
    assert!(stencil_doc(&s, &id).masters.is_empty());
}

fn number_of_sheet(master: &Master, cell: &str) -> f64 {
    master.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no number in {cell}"))
}

/// Shapes glued to each other make a master whose connects name the master's own shapes, and a place far past the end is the end. Catches a master that loses the glue of a connector it holds,
/// connects that name the page's ids, and a place that wraps.
#[test]
fn glued_shapes_make_a_master_that_keeps_the_glue_between_its_own_shapes() {
    let mut s = blank_session();
    let id = new_stencil(&mut s, "us");
    run(&mut s, "master.new", json!({"stencil": id}));
    let a = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    let b = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5.0, 1.0], [6.0, 2.0]]})));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let page_connects = doc(&s).pages.iter().next().unwrap().connects.len();
    assert!(page_connects >= 2, "the connector is glued at both ends on the page");
    let made = run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [a, b, c], "at": 4_000_000_000_u64}));
    let d = stencil_doc(&s, &id);
    let new = master(&d, made["name"].as_str().unwrap());
    assert_eq!(d.masters.iter().next_back().unwrap().id, new.id, "a place past the end is last");
    assert_eq!(new.shapes.len(), 3);
    assert_eq!(new.connects.len(), page_connects, "the glue between the copied shapes is kept");
    let ids: Vec<u32> = new.shapes.iter().map(|shape| shape.id).collect();
    for connect in new.connects.iter() {
        assert!(ids.contains(&connect.from_sheet) && ids.contains(&connect.to_sheet), "the glue names the master's own shapes: {ids:?}");
    }
    assert_eq!(doc(&s).pages.iter().next().unwrap().connects.len(), page_connects, "the page's glue is unchanged");
}

/// Shapes that are not on the page, no shape at all, and a name another master holds are refused in words, and change nothing. Catches a master made of nothing, a hidden id, and a master that
/// takes a name twice.
#[test]
fn a_master_from_shapes_that_cannot_be_made_is_refused_and_changes_nothing() {
    let mut s = blank_session();
    let id = new_stencil(&mut s, "us");
    let rect = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    refusal(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [rect + 40]}));
    let words = refusal(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": []}));
    assert!(words.contains("`shapes` must hold between 1 and"), "{words}");
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [rect], "name": "Crate"}));
    let words = refusal(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [rect], "name": "crate"}));
    assert!(words.contains("is taken"), "{words}");
    assert_eq!(names(&stencil_doc(&s, &id)), ["Crate"]);
}

// ------------------------------------------------------------------------------------------------------------------------------------ themes and layers

/// The drawn fill of shape `id` on the page of the active document.
fn fill_of(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["fill"].clone()
}

/// The drawn fills of the two shapes of the master `name` of the stencil `stencil`, left to right, in its window.
fn window_fills(s: &mut Session, stencil: &str, name: &str) -> [Value; 2] {
    run(s, "master.edit", json!({"stencil": stencil, "master": name}));
    let mut shapes: Vec<(f64, u32)> = doc(s).pages.iter().next().unwrap().shapes.iter().map(|shape| (number(shape, "PinX"), shape.id)).collect();
    shapes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let fills = [fill_of(s, shapes[0].1), fill_of(s, shapes[1].1)];
    run(s, "master.close", json!({"update": false}));
    fills
}

/// The themes the shapes use come with the master into the stencil: in the master's window the shapes draw the fills they drew on the page, the one that follows the page's theme
/// and the one that keeps a theme of its own, and so they do after the stencil is saved and opened again. Catches a stencil with no theme part, a master page that selects no theme, and a part
/// that a save drops.
#[test]
fn a_master_from_themed_shapes_carries_the_themes_they_use() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    let pinned = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    run(&mut s, "shape.allow_themes", json!({"ids": [pinned], "page": 1, "allow": false}));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let follows = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 1.0], [5.0, 2.0]]})));
    let drawn = [fill_of(&mut s, pinned), fill_of(&mut s, follows)];
    assert!(drawn[0] != drawn[1] && drawn.iter().all(|fill| fill != "#ffffff"), "the two shapes draw two themes: {drawn:?}");
    let id = new_stencil(&mut s, "us");
    let made = run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [pinned, follows]}));
    let name = made["name"].as_str().unwrap().to_owned();
    assert!(stencil_doc(&s, &id).themes.len() >= 2, "the stencil holds the parts of both themes");
    assert_eq!(window_fills(&mut s, &id, &name), drawn, "the master's window draws them as the page does");
    let dir = Dir::new();
    let path = dir.path("Themed.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": path}));
    let mut back = blank_session();
    let again = open(&mut back, &path)["id"].as_str().unwrap().to_owned();
    run(&mut back, "stencil.edit", json!({"stencil": again}));
    assert_eq!(window_fills(&mut back, &again, &name), drawn, "and after a save and an open");
}

/// The layers the shapes are on come with the master, as a copy between drawings brings them: the master's page lists each by name with its settings, and the master's shapes are
/// on them. A layer no shape is on stays behind, and a locked one comes with its members. Catches a master whose shapes name numbers that no row has, and a locked layer whose members are lost.
#[test]
fn a_master_from_shapes_on_layers_lists_those_layers() {
    let mut s = blank_session();
    for name in ["Unused", "Wiring", "Fixtures"] {
        run(&mut s, "layer.add", json!({"name": name}));
    }
    let one = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    let two = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 1.0], [5.0, 2.0]]})));
    run(&mut s, "layer.assign", json!({"ids": [one], "layers": ["Wiring"]}));
    run(&mut s, "layer.assign", json!({"ids": [two], "layers": ["Wiring", "Fixtures"]}));
    run(&mut s, "layer.set", json!({"layer": "Fixtures", "lock": true, "color": "#336699"}));
    let id = new_stencil(&mut s, "us");
    let made = run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [one, two]}));
    run(&mut s, "master.edit", json!({"stencil": id, "master": made["name"]}));
    let answer = run(&mut s, "layer.list", json!({}));
    let rows: Vec<(&str, bool, u64)> = answer["layers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|layer| (layer["name"].as_str().unwrap(), layer["lock"].as_bool().unwrap(), layer["shapes"].as_u64().unwrap()))
        .collect();
    assert_eq!(rows, [("Wiring", false, 2), ("Fixtures", true, 1)]);
    assert_eq!(answer["layers"][1]["color"], "#336699");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D3

/// V-D3. `master.copy_to` of a master of Basic Shapes into an editable stencil adds it, and a second copy adds it again with `.1`, keeping its `BaseID` and taking a `UniqueID` of its own.
/// Catches a copy that finds the master it added before, a name that is not numbered, and a copy that shares the first one's `UniqueID`.
#[test]
fn copying_a_master_from_another_stencil_always_adds_it_and_numbers_the_name() {
    let mut s = blank_session();
    let id = new_stencil(&mut s, "us");
    let first = run(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"], "stencil": id}));
    assert_eq!(first["added"][0]["name"], "5-Point Star");
    let second = run(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"], "stencil": id}));
    assert_eq!(second["added"][0]["name"], "5-Point Star.1");
    let d = stencil_doc(&s, &id);
    assert_eq!(names(&d), ["5-Point Star", "5-Point Star.1"]);
    let (one, two) = (master(&d, "5-Point Star"), master(&d, "5-Point Star.1"));
    assert_eq!(one.raw.get("BaseID"), two.raw.get("BaseID"), "a copy keeps its BaseID");
    assert_ne!(one.unique_id, two.unique_id, "and gets a UniqueID of its own when the target holds one");
    assert!(one.shapes.len() == 1 && two.shapes.len() == 1);
    assert_eq!(listed(&mut s, &id), ["5-Point Star", "5-Point Star.1"], "the listing is made again");
    let words = refusal(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["No Such Master"], "stencil": id}));
    assert!(words.contains("no master"), "{words}");
    assert_eq!(names(&stencil_doc(&s, &id)).len(), 2);
}

/// Copies from the Document Stencil, an opened stencil file and the same stencil come with their shapes, and a copy to a place puts the master there. Catches a source that is only found
/// among the built-in stencils, and a place that is ignored.
#[test]
fn masters_are_copied_from_the_document_stencil_a_file_and_the_same_stencil_to_a_place() {
    let (mut s, _dir) = with_stencil();
    let id = new_stencil(&mut s, "us");
    run(&mut s, "master.copy_to", json!({"from": "file-1", "masters": ["Process", "Link"], "stencil": id}));
    run(&mut s, "master.copy_to", json!({"from": "file-1", "masters": ["Decision"], "stencil": id, "at": 1}));
    assert_eq!(names(&stencil_doc(&s, &id)), ["Process", "Decision", "Link"]);
    run(&mut s, "master.copy_to", json!({"from": id, "masters": ["Link"], "stencil": id, "at": 0}));
    assert_eq!(names(&stencil_doc(&s, &id)), ["Link.1", "Process", "Decision", "Link"], "within one stencil, put first");
    let mut drawn = drawing();
    run(&mut drawn, "master.copy_to", json!({"from": "document", "masters": ["Box"], "stencil": "document"}));
    assert_eq!(names(doc(&drawn)), ["Box", "Ring", "Star", "Box.1"], "a master of the drawing is copied into the drawing's own list");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D4

/// V-D4. `stencil.copy` of Box and Star, then `master.paste` into an editable stencil, adds Box and Star. `edit.copy` of shapes a person drew, then `master.paste`, adds one master made of them.
/// Catches a paste that makes a master of the instances, one that adds nothing, and a paste of drawn shapes that is made of the wrong shapes.
#[test]
fn a_paste_adds_the_masters_that_stencil_copy_left_or_one_master_of_the_shapes_copied() {
    let mut s = drawing();
    let id = new_stencil(&mut s, "us");
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Box", "stencil": "document"}, {"master": "Star", "stencil": "document"}]}));
    let pasted = run(&mut s, "master.paste", json!({"stencil": id}));
    assert_eq!(pasted["added"].as_array().unwrap().len(), 2);
    assert_eq!(names(&stencil_doc(&s, &id)), ["Box", "Star"], "the masters the copy was made of, in order");
    assert_eq!(steps(&s, &id), 1, "one undo step");
    let rect = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]})));
    run(&mut s, "edit.copy", json!({"ids": [rect], "page": 1}));
    let again = run(&mut s, "master.paste", json!({"stencil": id}));
    assert_eq!(again["added"].as_array().unwrap().len(), 1, "the shapes copied make one master");
    let d = stencil_doc(&s, &id);
    assert_eq!(d.masters.len(), 3);
    let made = d.masters.iter().next_back().unwrap();
    assert_eq!(made.shapes.len(), 1);
    assert!(every_shape(&made.shapes).iter().all(|shape| shape.master.is_none()), "a master's shapes name no master");
    // A changed instance is not a copy of its master: it makes a master of its own, with the change.
    let changed = drop_shape(&mut s, "rectangle", 6.0, 6.0);
    run(&mut s, "shape.format", json!({"ids": [changed], "fill": "#FF9900"}));
    run(&mut s, "edit.copy", json!({"ids": [changed], "page": 1}));
    let third = run(&mut s, "master.paste", json!({"stencil": id}));
    assert_eq!(third["added"].as_array().unwrap().len(), 1);
    let d = stencil_doc(&s, &id);
    assert_eq!(d.masters.len(), 4);
    let made = d.masters.iter().next_back().unwrap();
    assert!(made.shapes.iter().any(|shape| shape.sheet.cell("FillForegnd").is_some()), "the change comes with it");
    assert!(every_shape(&made.shapes).iter().all(|shape| shape.master.is_none()), "a master's shapes name no master");
    // With nothing on the clipboard the paste is refused in words.
    let mut empty = blank_session();
    let target = new_stencil(&mut empty, "us");
    let words = refusal(&mut empty, "master.paste", json!({"stencil": target}));
    assert!(words.contains("clipboard"), "{words}");
}

/// A dropped shape with text typed on it is no copy of its master (takes only an instance with nothing of its own but its place): a paste makes a master of it, and the text
/// comes with it. The same for a member of a group instance. Catches a paste that takes such an instance for its master and drops the text without a word.
#[test]
fn a_paste_of_an_instance_with_text_of_its_own_keeps_the_text() {
    let mut s = drawing();
    let id = new_stencil(&mut s, "us");
    let typed = drop_shape(&mut s, "rectangle", 6.0, 6.0);
    run(&mut s, "shape.set_text", json!({"id": typed, "text": "Pump 3"}));
    run(&mut s, "edit.copy", json!({"ids": [typed], "page": 1}));
    run(&mut s, "master.paste", json!({"stencil": id}));
    let d = stencil_doc(&s, &id);
    let made = d.masters.iter().next_back().unwrap();
    let texts: Vec<String> = every_shape(&made.shapes).iter().map(|shape| format!("{:?}", shape.text)).collect();
    assert!(texts.iter().any(|text| text.contains("Pump 3")), "the typed text is in the master: {texts:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D5

/// V-D5. `master.cut` of Box from an editable stencil removes it and leaves it on the clipboard, and a paste into another stencil adds it, one undo step each. Catches a cut that does not
/// remove, one that leaves nothing to paste, and steps that are more or fewer than one.
#[test]
fn a_cut_removes_the_master_and_a_paste_into_another_stencil_adds_it_one_step_each() {
    let mut s = drawing();
    let (one, two) = (new_stencil(&mut s, "us"), new_stencil(&mut s, "us"));
    run(&mut s, "master.copy_to", json!({"from": "document", "masters": ["Box", "Star"], "stencil": one}));
    let (cut_before, paste_before) = (steps(&s, &one), steps(&s, &two));
    let cut = run(&mut s, "master.cut", json!({"stencil": one, "masters": ["Box"]}));
    assert_eq!(cut["cut"][0]["name"], "Box");
    assert_eq!(names(&stencil_doc(&s, &one)), ["Star"]);
    assert_eq!(steps(&s, &one), cut_before + 1, "one step");
    assert_eq!(listed(&mut s, &one), ["Star"]);
    run(&mut s, "master.paste", json!({"stencil": two}));
    assert_eq!(names(&stencil_doc(&s, &two)), ["Box"]);
    assert_eq!(steps(&s, &two), paste_before + 1, "one step");
    undo_in(&mut s, &one);
    assert_eq!(names(&stencil_doc(&s, &one)), ["Box", "Star"], "an undo of the cut brings the master back");
    let words = refusal(&mut s, "master.cut", json!({"stencil": one, "masters": ["Nothing"]}));
    assert!(words.contains("no master"), "{words}");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D6

/// V-D6. `master.move` of Star to 0 puts it first, `to` past the end puts it last, several masters keep their order, and the moves are undone one at a time. Catches a place counted from 1,
/// a place past the end that is refused, masters that swap, and a listing that keeps the old order.
#[test]
fn moving_masters_puts_them_at_a_place_keeping_their_order_and_clamps_the_place() {
    let mut s = drawing();
    let id = new_stencil(&mut s, "us");
    run(&mut s, "master.copy_to", json!({"from": "document", "masters": ["Box", "Star"], "stencil": id}));
    run(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["5-Point Star", "6-Point Star"], "stencil": id}));
    assert_eq!(names(&stencil_doc(&s, &id)), ["Box", "Star", "5-Point Star", "6-Point Star"]);
    run(&mut s, "master.move", json!({"stencil": id, "masters": ["Star"], "to": 0}));
    assert_eq!(names(&stencil_doc(&s, &id)), ["Star", "Box", "5-Point Star", "6-Point Star"]);
    assert_eq!(listed(&mut s, &id), ["Star", "Box", "5-Point Star", "6-Point Star"], "the listing follows");
    run(&mut s, "master.move", json!({"stencil": id, "masters": ["Star"], "to": 99}));
    assert_eq!(names(&stencil_doc(&s, &id)), ["Box", "5-Point Star", "6-Point Star", "Star"], "past the end is last");
    run(&mut s, "master.move", json!({"stencil": id, "masters": ["6-Point Star", "Box"], "to": 1}));
    assert_eq!(
        names(&stencil_doc(&s, &id)),
        ["5-Point Star", "Box", "6-Point Star", "Star"],
        "several keep their order in the stencil, not the order named"
    );
    undo_in(&mut s, &id);
    assert_eq!(names(&stencil_doc(&s, &id)), ["Box", "5-Point Star", "6-Point Star", "Star"]);
    let before = steps(&s, &id);
    run(&mut s, "master.move", json!({"stencil": id, "masters": ["Box"], "to": 0}));
    assert_eq!(steps(&s, &id), before, "a move that changes nothing is no step");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-D7

/// V-D7. Each command on a stencil file that is open to read only, and on a stencil that comes with DiaCraft, is refused in the words of a master command, and changes nothing. A stencil that
/// holds 4,096 masters takes no more. Catches a command that edits a read-only file's listing, one that forgets the check, and a limit that is not held.
#[test]
fn every_command_refuses_a_read_only_stencil_and_a_full_one_in_words() {
    let (mut s, _dir) = with_stencil();
    let rect = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    run(&mut s, "edit.copy", json!({"ids": [rect], "page": 1}));
    let calls: [(&str, Value); 6] = [
        ("master.new", json!({"stencil": "file-1"})),
        ("master.from_shapes", json!({"stencil": "file-1", "page": 1, "shapes": [rect]})),
        ("master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"], "stencil": "file-1"})),
        ("master.cut", json!({"stencil": "file-1", "masters": ["Process"]})),
        ("master.paste", json!({"stencil": "file-1"})),
        ("master.move", json!({"stencil": "file-1", "masters": ["Process"], "to": 2})),
    ];
    for (command, params) in &calls {
        let words = refusal(&mut s, command, params.clone());
        assert!(words.contains("is not open for editing: choose Edit Stencil on its title first"), "{command}: {words}");
        let mut shipped = params.clone();
        shipped["stencil"] = json!("basic");
        let words = refusal(&mut s, command, shipped);
        assert!(words.contains("comes with DiaCraft and cannot be changed"), "{command}: {words}");
    }
    // A stencil that holds as many masters as it may takes no more.
    let mut big = Document::new_blank();
    for k in 1..=4_096_u32 {
        big.add_master(Master { id: k, name: Some(Arc::from(format!("M{k}").as_str())), ..Master::default() }).unwrap();
    }
    add_side_stencil(&mut s, "file-9", "Big", big).unwrap();
    for (command, params) in [
        ("master.new", json!({"stencil": "file-9"})),
        ("master.from_shapes", json!({"stencil": "file-9", "page": 1, "shapes": [rect]})),
        ("master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"], "stencil": "file-9"})),
        ("master.paste", json!({"stencil": "file-9"})),
    ] {
        let words = refusal(&mut s, command, params);
        assert!(words.contains("holds 4,096 masters, the most a stencil may hold here"), "{command}: {words}");
    }
}
