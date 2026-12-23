//! `document.sketch`, the hand-drawn switch on the drawing's styles,
//! and how the shapes of a page design follow it. Everything goes through `Session::execute` as the control channel calls it, and "drawn
//! sketched" is read from the drawing as it is exported to SVG: a sketched outline is not the path the plain one is.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Owner, Shape, ShapeList, ShapeType, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_render::Renderer;
use diacraft_svg::SvgOptions;
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The four values the switch writes on the root beside `SketchEnabled`, DiaCraft's defaults.
const DEFAULTS: [(&str, f64); 4] = [("SketchAmount", 5.0), ("SketchLineChange", 0.2), ("SketchFillChange", 0.2), ("SketchLineWeight", 0.0)];

/// The values every reference file's root holds: amount 5, line 0.14, fill 0.1, weight 3 pt.
const FILE_ROOT: [(&str, &str); 4] =
    [("SketchAmount", "5"), ("SketchLineChange", "0.14"), ("SketchFillChange", "0.1"), ("SketchLineWeight", "0.041666666666666664")];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn sketch(s: &mut Session, params: Value) -> Value {
    run(s, "document.sketch", params)
}

fn on(s: &mut Session) -> Value {
    sketch(s, json!({"on": true}))
}

fn off(s: &mut Session) -> Value {
    sketch(s, json!({"on": false}))
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// The number a style holds itself in `cell`, if it holds the cell.
fn style_num(s: &Session, style: u32, cell: &str) -> Option<f64> {
    doc(s).style(style)?.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.text().parse().ok())
}

fn style_cell(s: &Session, style: u32, cell: &str) -> Option<Cell> {
    doc(s).style(style).and_then(|st| st.sheet.cells.get(cell).cloned())
}

/// What every top-level shape and member of every page holds in its own sheet, by page and shape.
fn shape_sheets(d: &Document) -> BTreeMap<(u32, u32), diacraft_doc::Sheet> {
    fn walk(page: u32, list: &ShapeList, out: &mut BTreeMap<(u32, u32), diacraft_doc::Sheet>) {
        for shape in list.iter() {
            out.insert((page, shape.id), (*shape.sheet).clone());
            walk(page, &shape.children, out);
        }
    }
    let mut out = BTreeMap::new();
    for page in d.pages.iter() {
        walk(page.id, &page.shapes, &mut out);
    }
    out
}

/// The `d` of every path of the page as SVG, in the order drawn.
fn paths(d: &Document, page: u32) -> Vec<String> {
    let made = diacraft_svg::export_page(&mut Renderer::new(), d, page, &SvgOptions::default()).expect("the SVG is written");
    let text = String::from_utf8(made.bytes).expect("an SVG is text");
    text.match_indices(" d=\"").filter_map(|(at, key)| text.get(at + key.len()..)?.split('"').next().map(str::to_owned)).collect()
}

/// The paths `now` has that `before` had not.
fn new_paths(before: &[String], now: &[String]) -> Vec<String> {
    now.iter().filter(|p| !before.contains(p)).cloned().collect()
}

/// Whether every path of `plain` is still drawn: the shape it belongs to is drawn plain.
fn drawn_plain(plain: &[String], d: &Document, page: u32) -> bool {
    let now = paths(d, page);
    !plain.is_empty() && plain.iter().all(|p| now.contains(p))
}

/// Whether none of `plain` is drawn any more: the shape it belongs to is drawn sketched.
fn drawn_sketched(plain: &[String], d: &Document, page: u32) -> bool {
    let now = paths(d, page);
    !plain.is_empty() && plain.iter().all(|p| !now.contains(p))
}

/// Runs `command` and returns its answer with the paths it added to `page`.
fn adding(s: &mut Session, page: u32, command: &str, params: Value) -> (Value, Vec<String>) {
    let before = paths(doc(s), page);
    let answer = run(s, command, params);
    let added = new_paths(&before, &paths(doc(s), page));
    assert!(!added.is_empty(), "{command} draws something");
    (answer, added)
}

fn dropped(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> (u32, Vec<String>) {
    let (answer, added) = adding(s, page, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    (id_of(&answer), added)
}

fn second_page(s: &mut Session) -> u32 {
    u32::try_from(run(s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap()
}

fn edit_doc(s: &mut Session, f: impl FnOnce(&mut Document) -> Result<(), diacraft_doc::DocError>) {
    s.edit("test: a cell", |d: &mut Document| f(d).map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })).unwrap();
}

fn put(s: &mut Session, page: u32, id: u32, cell: &str, text: &str) {
    edit_doc(s, |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(CellValue::from_text(text)), WriteOrigin::Drawing).map(|_| ())
    });
}

fn put_style(s: &mut Session, style: u32, cell: &str, value: Cell) {
    edit_doc(s, |d| d.write_cell(&SheetRef::Style(style), &CellAddr::direct(cell), CellEdit::Cell(value), WriteOrigin::Drawing).map(|_| ()));
}

fn constant(text: &str) -> Cell {
    Cell::constant(CellValue::from_text(text))
}

/// A style of the drawing's own with the `ID` `id`, based on the root, holding `cells`.
fn add_style(s: &mut Session, id: u32, name: &str, cells: &[(&str, Cell)]) {
    let mut style = diacraft_doc::Style { id, name_u: Some(name.into()), name: Some(name.into()), ..diacraft_doc::Style::default() };
    let mut sheet =
        diacraft_doc::Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..diacraft_doc::Sheet::default() };
    for (name, cell) in cells {
        sheet.set_cell(&CellAddr::direct(name), cell.clone()).unwrap();
    }
    style.sheet = std::sync::Arc::new(sheet);
    edit_doc(s, |d| d.add_style(style).map(|_| ()));
}

// ----: the switch writes the styles ------------------------------------------------------------------------------------------

/// Two pages with three rectangles, one on a locked layer, one that holds `LockFormat`; the drawing's own style that holds `SketchEnabled` 0 and one that holds none.
fn three_rectangles() -> (Session, u32, [(u32, Vec<String>); 3]) {
    let mut s = blank_session();
    let two = second_page(&mut s);
    let a = dropped(&mut s, 1, "rectangle", 2.0, 2.0);
    let b = dropped(&mut s, 1, "rectangle", 5.0, 5.0);
    let c = dropped(&mut s, two, "rectangle", 3.0, 3.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b.0], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    put(&mut s, 1, a.0, "LockFormat", "1");
    add_style(&mut s, 40, "Mine", &[("SketchEnabled", constant("0")), ("SketchAmount", constant("17"))]);
    add_style(&mut s, 41, "Plain", &[]);
    (s, two, [a, b, c])
}

#[test]
fn the_switch_writes_the_root_and_every_style_that_holds_the_cell_in_one_step_and_every_shape_follows() {
    let (mut s, two, [a, b, c]) = three_rectangles();
    let steps = undo_steps(&s);
    let shapes = shape_sheets(doc(&s));
    assert_eq!(style_cell(&s, 0, "SketchEnabled"), None, "a new drawing's root holds no sketch cell");

    let answer = on(&mut s);

    assert_eq!(answer, json!({"on": true, "styles_changed": 2, "kept_own": 0}), "the root and the style that holds the cell");
    assert_eq!(undo_steps(&s), steps + 1);
    assert!(near(style_num(&s, 0, "SketchEnabled").unwrap(), 1.0));
    for (cell, value) in DEFAULTS {
        assert!(near(style_num(&s, 0, cell).unwrap(), value), "root {cell}");
    }
    assert_eq!(style_cell(&s, 0, "SketchSeed"), None, "the root's seed stays as it is");
    assert!(near(style_num(&s, 40, "SketchEnabled").unwrap(), 1.0));
    assert!(near(style_num(&s, 40, "SketchAmount").unwrap(), 17.0), "a style's own value of the other cells stays");
    assert_eq!(style_cell(&s, 41, "SketchEnabled"), None, "a style that holds none reads the root's");
    assert_eq!(shape_sheets(doc(&s)), shapes, "no cell is written on a shape");
    assert!(drawn_sketched(&a.1, doc(&s), 1), "a LockFormat shape follows");
    assert!(drawn_sketched(&b.1, doc(&s), 1), "a shape on a locked layer follows");
    assert!(drawn_sketched(&c.1, doc(&s), two), "a shape of the other page follows");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_switch_off_writes_zero_on_the_same_styles_and_leaves_the_other_cells() {
    let (mut s, two, [a, b, c]) = three_rectangles();
    on(&mut s);
    let steps = undo_steps(&s);

    let answer = off(&mut s);

    assert_eq!(answer, json!({"on": false, "styles_changed": 2, "kept_own": 0}));
    assert_eq!(undo_steps(&s), steps + 1);
    assert!(near(style_num(&s, 0, "SketchEnabled").unwrap(), 0.0));
    assert!(near(style_num(&s, 40, "SketchEnabled").unwrap(), 0.0));
    for (cell, value) in DEFAULTS {
        assert!(near(style_num(&s, 0, cell).unwrap(), value), "root {cell} stays");
    }
    for (plain, page) in [(&a.1, 1), (&b.1, 1), (&c.1, two)] {
        assert!(drawn_plain(plain, doc(&s), page));
    }
}

#[test]
fn one_undo_takes_the_whole_switch_back() {
    let (mut s, _, [a, ..]) = three_rectangles();
    let before = doc(&s).clone();
    on(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert!(drawn_plain(&a.1, doc(&s), 1));
}

#[test]
fn a_call_that_changes_nothing_is_no_step() {
    let mut s = blank_session();
    on(&mut s);
    let before = snapshot(&s);

    let answer = on(&mut s);

    assert_eq!(answer, json!({"on": true, "styles_changed": 0, "kept_own": 0}));
    let now = snapshot(&s);
    assert_eq!((now.document, now.undo_steps, now.revision), (before.document, before.undo_steps, before.revision));
}

/// A root as every reference file's holds it takes DiaCraft's four values; one a person set stays; a value the call gives wins over both.
#[test]
fn the_root_takes_the_defaults_where_it_holds_a_file_value_and_keeps_what_was_set() {
    for (amount, given, expected) in [("5", json!({"on": true}), 5.0), ("9", json!({"on": true}), 9.0), ("9", json!({"on": true, "amount": 3}), 3.0)]
    {
        let mut s = blank_session();
        for (cell, value) in FILE_ROOT {
            put_style(&mut s, 0, cell, constant(value));
        }
        put_style(&mut s, 0, "SketchAmount", constant(amount));
        sketch(&mut s, given);
        assert!(near(style_num(&s, 0, "SketchAmount").unwrap(), expected), "amount {amount}");
        assert!(near(style_num(&s, 0, "SketchLineChange").unwrap(), 0.2));
        assert!(near(style_num(&s, 0, "SketchFillChange").unwrap(), 0.2));
        assert!(near(style_num(&s, 0, "SketchLineWeight").unwrap(), 0.0));
    }
}

#[test]
fn the_values_a_call_gives_are_written_in_the_cells_units_and_held_to_their_ranges() {
    let mut s = blank_session();
    sketch(&mut s, json!({"on": true, "amount": 7, "line": 40, "fill": 55, "weight": 1.5}));
    assert!(near(style_num(&s, 0, "SketchAmount").unwrap(), 7.0));
    assert!(near(style_num(&s, 0, "SketchLineChange").unwrap(), 0.4));
    assert!(near(style_num(&s, 0, "SketchFillChange").unwrap(), 0.55));
    assert!(near(style_num(&s, 0, "SketchLineWeight").unwrap(), 1.5 / 72.0));

    sketch(&mut s, json!({"on": true, "amount": 900, "line": -5, "fill": 250, "weight": 80}));
    assert!(near(style_num(&s, 0, "SketchAmount").unwrap(), 25.0));
    assert!(near(style_num(&s, 0, "SketchLineChange").unwrap(), 0.0));
    assert!(near(style_num(&s, 0, "SketchFillChange").unwrap(), 1.0));
    assert!(near(style_num(&s, 0, "SketchLineWeight").unwrap(), 50.0 / 72.0));

    sketch(&mut s, json!({"on": true, "amount": -4}));
    assert!(near(style_num(&s, 0, "SketchAmount").unwrap(), 0.0));
    assert!(near(style_num(&s, 0, "SketchFillChange").unwrap(), 1.0), "what the call does not give and the root set stays");
}

#[test]
fn the_switch_off_reads_the_values_and_writes_none_of_them() {
    let mut s = blank_session();
    on(&mut s);
    sketch(&mut s, json!({"on": false, "amount": 12, "line": 90, "fill": 90, "weight": 9}));
    for (cell, value) in DEFAULTS {
        assert!(near(style_num(&s, 0, cell).unwrap(), value), "{cell}");
    }
}

#[test]
fn bad_params_are_refused_and_change_nothing() {
    let mut s = blank_session();
    for params in [
        json!({}),
        json!({"on": "yes"}),
        json!({"on": true, "amount": 2.5}),
        json!({"on": true, "amount": "5"}),
        json!({"on": true, "line": "a"}),
        json!({"on": false, "weight": true}),
        json!({"on": true, "page": 1}),
        json!({"on": true, "scope": "page"}),
    ] {
        let before = snapshot(&s);
        let error = s.execute("document.sketch", &params).expect_err(&params.to_string());
        assert!(!bad_params_msg(&error).is_empty(), "{params}: {error}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
}

#[test]
fn a_drawing_with_no_document_is_not_offered_the_switch() {
    let s = Session::isolated();
    let info = s.commands().into_iter().find(|c| c.id == "document.sketch").expect("the command is registered");
    assert!(!info.enabled);
}

/// The `Theme` style of a reference file holds the theme's marker in `SketchEnabled`: the switch writes over it.
#[test]
fn a_style_that_holds_the_theme_marker_or_only_a_cache_takes_the_switchs_value() {
    let mut s = blank_session();
    add_style(&mut s, 40, "Theme", &[("SketchEnabled", Cell::with_formula("THEMEVAL()", Some(CellValue::from_text("Themed"))))]);
    add_style(&mut s, 41, "Cached", &[("SketchEnabled", Cell::inherited(Some(CellValue::from_text("0"))))]);

    let answer = on(&mut s);

    assert_eq!(answer["styles_changed"], 3, "{answer}");
    let theme = style_cell(&s, 40, "SketchEnabled").unwrap();
    assert_eq!(theme.formula, FormulaSlot::Absent, "the marker's formula goes");
    assert_eq!(theme.value.unwrap().text(), "1");
    let cached = style_cell(&s, 41, "SketchEnabled").unwrap();
    assert_eq!(cached.formula, FormulaSlot::Inherit, "a cache keeps its formula");
    assert_eq!(cached.value.unwrap().text(), "1");
}

/// A shape may hold a cache of the style's value (`F="Inh"`), which the drawing reads before the style: it follows the switch too, and is no setting of its own.
#[test]
fn a_cache_of_the_styles_value_on_a_shape_follows_the_switch() {
    let mut s = blank_session();
    let (id, plain) = dropped(&mut s, 1, "rectangle", 2.0, 2.0);
    on(&mut s);
    off(&mut s);
    edit_doc(&mut s, |d| {
        let shape = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let cache = Cell::inherited(Some(CellValue::from_text("0")));
        d.write_cell(&shape, &CellAddr::direct("SketchEnabled"), CellEdit::Cell(cache), WriteOrigin::Drawing).map(|_| ())
    });

    let answer = on(&mut s);

    assert_eq!(answer["kept_own"], 0, "{answer}");
    assert!(drawn_sketched(&plain, doc(&s), 1));
}

// ----: new shapes follow ----------------------------------------------------------------------------------------

/// A connector between two rectangles on page 1, then a rectangle on a page inserted after: the second page's ID, and what the connector and that rectangle are drawn as when
/// they are added.
fn added_later(s: &mut Session) -> (u32, Vec<String>, Vec<String>) {
    let (a, _) = dropped(s, 1, "rectangle", 2.0, 2.0);
    let (b, _) = dropped(s, 1, "rectangle", 6.0, 2.0);
    let (_, connector) = adding(s, 1, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    let two = second_page(s);
    let (_, later) = dropped(s, two, "rectangle", 3.0, 3.0);
    (two, connector, later)
}

#[test]
fn shapes_added_later_hold_no_sketch_cell_and_follow_the_styles_on_a_new_page_too() {
    // The same steps in a drawing never switched say what plain looks like.
    let (_, plain_connector, plain_later) = added_later(&mut blank_session());
    let mut s = blank_session();
    on(&mut s);

    let (two, connector, later) = added_later(&mut s);

    for (at, sheet) in &shape_sheets(doc(&s)) {
        assert!(sheet.cells.keys().all(|k| !k.as_str().starts_with("Sketch")), "{at:?} holds a sketch cell");
    }
    assert_ne!(connector, plain_connector, "the connector is drawn sketched");
    assert_ne!(later, plain_later, "so is the rectangle of the new page");
    off(&mut s);
    assert!(drawn_plain(&plain_connector, doc(&s), 1));
    assert!(drawn_plain(&plain_later, doc(&s), two));
}

#[test]
fn an_empty_drawing_gets_the_styles_and_one_step_and_shapes_added_later_follow() {
    let mut s = blank_session();
    let steps = undo_steps(&s);

    let answer = on(&mut s);

    assert_eq!(answer, json!({"on": true, "styles_changed": 1, "kept_own": 0}));
    assert_eq!(undo_steps(&s), steps + 1);
    let (_, sketched) = dropped(&mut s, 1, "rectangle", 2.0, 2.0);
    off(&mut s);
    assert!(drawn_sketched(&sketched, doc(&s), 1), "after No Sketch it is drawn as another path than the sketched one");
}

#[test]
fn the_shapes_of_a_background_page_follow_the_styles() {
    let mut s = blank_session();
    let back = u32::try_from(run(&mut s, "page.add", json!({"name": "Back", "background": true}))["id"].as_u64().unwrap()).unwrap();
    let (_, plain) = dropped(&mut s, back, "rectangle", 2.0, 2.0);
    on(&mut s);
    assert!(drawn_sketched(&plain, doc(&s), back));
}

// ----: shapes with their own setting ----------------------------------------------------------------------------------------

/// A `.vsdx` with A holding `SketchEnabled` 0 of its own, C an instance of a master whose shape holds 0, B holding none and, with `locked`, D on a locked layer
/// holding 0 of its own. Returns the session and what each looks like plain.
fn with_own_settings(dir: &Dir, locked: bool) -> (Session, [(u32, Vec<String>); 4]) {
    let mut s = blank_session();
    // C's master comes first and holds the cell, so that only its own instances read it.
    let c = dropped(&mut s, 1, "rectangle", 6.0, 2.0);
    let master = doc(&s).find_shape(Owner::Page(1), c.0).and_then(|at| doc(&s).page(1)?.shapes.get(at.path[0] as usize)?.master).unwrap();
    edit_doc(&mut s, |d| {
        let top = d.master(master).unwrap().shapes.get(0).map(|s| s.id).unwrap();
        let at = d.find_shape(Owner::Master(master), top).unwrap();
        d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("SketchEnabled"), CellEdit::Value(CellValue::from_text("0")), WriteOrigin::Drawing)
            .map(|_| ())
    });
    let a = dropped(&mut s, 1, "ellipse", 2.0, 2.0);
    put(&mut s, 1, a.0, "SketchEnabled", "0");
    let b = dropped(&mut s, 1, "ellipse", 4.0, 5.0);
    let d = dropped(&mut s, 1, "ellipse", 8.0, 5.0);
    if locked {
        put(&mut s, 1, d.0, "SketchEnabled", "0");
        run(&mut s, "layer.add", json!({"name": "Frozen"}));
        run(&mut s, "layer.assign", json!({"ids": [d.0], "layers": ["Frozen"]}));
        run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    } else {
        run(&mut s, "shape.delete", json!({"ids": [d.0]}));
    }
    let path = dir.path("own.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut open = Session::isolated();
    run(&mut open, "file.open", json!({"path": path}));
    (open, [a, b, c, d])
}

#[test]
fn a_shape_with_a_setting_of_its_own_is_left_and_counted() {
    let dir = Dir::new();
    let (mut s, [a, b, c, _]) = with_own_settings(&dir, false);
    let plain_of = |s: &Session, shape: &(u32, Vec<String>)| drawn_plain(&shape.1, doc(s), 1);
    assert!(plain_of(&s, &a) && plain_of(&s, &b) && plain_of(&s, &c), "the file opens as it was saved");
    let sheets = shape_sheets(doc(&s));

    let answer = on(&mut s);

    assert_eq!(answer["kept_own"], 2, "{answer}");
    assert_eq!(answer["says"], "2 shapes keep their own sketch setting", "{answer}");
    assert_eq!(shape_sheets(doc(&s)), sheets, "no shape's own cell is written, deleted or overridden");
    assert!(plain_of(&s, &a) && plain_of(&s, &c));
    assert!(drawn_sketched(&b.1, doc(&s), 1));

    let answer = off(&mut s);

    assert_eq!(answer, json!({"on": false, "styles_changed": 1, "kept_own": 0}), "no words where nothing is kept");
    assert!(plain_of(&s, &a) && plain_of(&s, &b) && plain_of(&s, &c));
    assert_eq!(shape_sheets(doc(&s)), sheets);
}

#[test]
fn a_shape_on_a_locked_layer_that_keeps_its_own_setting_is_counted_too() {
    let dir = Dir::new();
    let (mut s, [.., d]) = with_own_settings(&dir, true);
    let answer = on(&mut s);
    assert_eq!(answer["kept_own"], 3, "{answer}");
    assert!(drawn_plain(&d.1, doc(&s), 1));
}

/// A sketched shape of its own keeps it when the switch goes off, and is counted then. One shape says so in the singular.
#[test]
fn a_shape_sketched_by_itself_stays_and_is_counted_when_the_switch_goes_off() {
    let mut s = blank_session();
    let (id, plain) = dropped(&mut s, 1, "rectangle", 2.0, 2.0);
    put(&mut s, 1, id, "SketchEnabled", "1");
    assert_eq!(on(&mut s)["kept_own"], 0, "it has what the switch sets");

    let answer = off(&mut s);

    assert_eq!(answer["kept_own"], 1, "{answer}");
    assert_eq!(answer["says"], "1 shape keeps its own sketch setting", "{answer}");
    assert!(drawn_sketched(&plain, doc(&s), 1));
}

#[test]
fn group_members_with_their_own_setting_are_counted_and_the_group_is_not_counted_for_them() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    put(&mut s, 1, a, "SketchEnabled", "0");
    run(&mut s, "shape.group", json!({"ids": [a, b]}));
    assert_eq!(doc(&s).page(1).unwrap().shapes.get(0).unwrap().kind, ShapeType::Group);
    assert_eq!(on(&mut s)["kept_own"], 1);
}

#[test]
fn a_shape_pasted_into_another_drawing_keeps_its_own_setting_and_takes_the_drawings_otherwise() {
    let mut source = blank_session();
    on(&mut source);
    let follows = drop_shape(&mut source, "rectangle", 2.0, 2.0);
    let own = drop_shape(&mut source, "rectangle", 6.0, 2.0);
    put(&mut source, 1, own, "SketchEnabled", "1");
    run(&mut source, "edit.copy", json!({"ids": [follows, own]}));
    let bytes = fragment_of(&source);

    let mut dest = blank_session();
    off(&mut dest);
    let answer = paste_from(&mut dest, &bytes);

    let ids: Vec<u32> = answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    let sheets = shape_sheets(doc(&dest));
    let enabled = |id: u32| sheets[&(1, id)].cells.get("SketchEnabled").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(enabled(ids[0]), None, "the one that followed holds none: it takes this drawing's");
    assert_eq!(enabled(ids[1]).as_deref(), Some("1"), "the one that held its own keeps it");
    let kept = on(&mut dest);
    assert_eq!(kept["kept_own"], 0, "{kept}");
    assert_eq!(off(&mut dest)["kept_own"], 1);
}

// ----: design shapes follow the switch ----------------------------------------------------------------------------------------

/// What `User.DiaCraftDecor` of a shape says.
fn mark_of(shape: &Shape) -> Option<String> {
    shape
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "User")
        .and_then(|s| s.rows.iter().find(|r| r.name.as_deref() == Some("DiaCraftDecor")))
        .and_then(|r| r.cells.get("Value"))
        .and_then(|c| c.value.as_ref())
        .map(|v| v.text().to_owned())
}

/// The shapes of the page that a design made, members of its group too, each with its `ID`, the words of its mark and its sheet.
fn design_shapes(d: &Document, page: u32) -> Vec<(u32, String, diacraft_doc::Sheet)> {
    fn walk(list: &ShapeList, out: &mut Vec<(u32, String, diacraft_doc::Sheet)>) {
        for shape in list.iter() {
            if let Some(mark) = mark_of(shape) {
                out.push((shape.id, mark, (*shape.sheet).clone()));
            }
            walk(&shape.children, out);
        }
    }
    let mut out = Vec::new();
    if let Some(found) = d.page(page) {
        walk(&found.shapes, &mut out);
    }
    out
}

/// The grounds of a design among `list`, and the groups that hold one.
fn grounds_of(list: &ShapeList) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    for shape in list.iter() {
        if mark_of(shape).is_some_and(|mark| mark.starts_with("ground:")) {
            out.push(Arc::clone(shape));
            continue;
        }
        let children = grounds_of(&shape.children);
        if !children.is_empty() {
            let mut group = (**shape).clone();
            group.children = ShapeList::from_vec(children);
            out.push(Arc::new(group));
        }
    }
    out
}

/// The paths of the page as SVG with every shape but the grounds of a design taken out.
fn ground_paths(d: &Document, page: u32) -> Vec<String> {
    let mut only = d.clone();
    let at = only.pages.iter().position(|p| p.id == page).unwrap();
    Arc::make_mut(only.pages.get_mut(at).unwrap()).edit_shapes(|list| *list = ShapeList::from_vec(grounds_of(list)));
    let found = paths(&only, page);
    assert!(!found.is_empty(), "the design has a ground that draws");
    found
}

/// The first of the page backgrounds `page.designs` lists.
fn first_background(s: &mut Session) -> String {
    run(s, "page.designs", json!({}))["backgrounds"][0]["id"].as_str().unwrap().to_owned()
}

fn enabled_of(sheet: &diacraft_doc::Sheet) -> Option<String> {
    sheet.cells.get("SketchEnabled").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// A new drawing with a background design on its first page; the design page it made.
fn with_design(s: &mut Session, command: &str, design: &str) -> u32 {
    let answer = run(s, command, json!({"design": design, "page": 1}));
    u32::try_from(answer["background_page"].as_u64().unwrap()).unwrap()
}

/// Takes the `SketchEnabled` of every shape of a design on `page` away, or writes it `text`, a constant of the shape's own.
fn design_cells(s: &mut Session, page: u32, text: Option<&str>) {
    fn walk(list: &mut ShapeList, cell: Option<&Cell>) {
        for i in 0..list.iter().count() {
            let shape = Arc::make_mut(list.get_mut(i).unwrap());
            if mark_of(shape).is_some() {
                let enabled = CellAddr::direct("SketchEnabled");
                let sheet = Arc::make_mut(&mut shape.sheet);
                match cell {
                    Some(cell) => drop(sheet.set_cell(&enabled, cell.clone()).unwrap()),
                    None => drop(sheet.remove_cell(&enabled)),
                }
            }
            walk(&mut shape.children, cell);
        }
    }
    let cell = text.map(|text| constant(text).with_unit("BOOL"));
    edit_doc(s, |d| {
        let at = d.pages.iter().position(|p| p.id == page).unwrap();
        Arc::make_mut(d.pages.get_mut(at).unwrap()).edit_shapes(|list| walk(list, cell.as_ref()));
        Ok(())
    });
}

/// The paths of `before` that `now` still draws.
fn still_drawn(before: &[String], now: &[String]) -> Vec<String> {
    before.iter().filter(|path| now.contains(path)).cloned().collect()
}

#[test]
fn a_design_applied_holds_no_sketch_cell_and_is_drawn_by_hand_in_a_hand_drawn_drawing() {
    let mut plain = blank_session();
    let design = first_background(&mut plain);
    let back = with_design(&mut plain, "page.design_background", &design);
    let flat = paths(doc(&plain), back);
    let ground = ground_paths(doc(&plain), back);

    let mut s = blank_session();
    on(&mut s);
    let back = with_design(&mut s, "page.design_background", &design);

    let made = design_shapes(doc(&s), back);
    assert!(made.iter().any(|(_, m, _)| m.starts_with("background:")) && made.iter().any(|(_, m, _)| m.starts_with("ground:")), "{made:?}");
    for (_, mark, sheet) in &made {
        assert_eq!(enabled_of(sheet), None, "{mark}: a design applied writes no sketch cell");
    }
    assert_eq!(still_drawn(&flat, &paths(doc(&s), back)), ground, "only the ground is drawn as in a plain drawing");
}

#[test]
fn the_switch_draws_the_shapes_of_a_design_by_hand_and_writes_none_of_their_cells() {
    let mut s = blank_session();
    let design = first_background(&mut s);
    let back = with_design(&mut s, "page.design_background", &design);
    let flat = paths(doc(&s), back);
    let ground = ground_paths(doc(&s), back);
    let made = design_shapes(doc(&s), back);

    let answer = on(&mut s);

    assert_eq!(answer["kept_own"], 0, "{answer}");
    assert_eq!(design_shapes(doc(&s), back), made, "no cell is written on a design shape");
    assert_eq!(still_drawn(&flat, &paths(doc(&s), back)), ground, "every shape but the ground is drawn by hand");
    off(&mut s);
    assert_eq!(paths(doc(&s), back), flat, "and plain again");
}

/// The `ID` of the first shape of `page` that the background design draws over its ground.
fn background_shape(d: &Document, page: u32) -> u32 {
    // The first marked shape is the group of the design, which holds its ground and its shapes.
    design_shapes(d, page).iter().skip(1).find(|(_, mark, _)| mark.starts_with("background:")).map(|(id, ..)| *id).unwrap()
}

#[test]
fn a_design_shape_turned_off_by_itself_stays_plain_among_the_others_and_comes_back() {
    let mut s = blank_session();
    let design = first_background(&mut s);
    let back = with_design(&mut s, "page.design_background", &design);
    let flat = paths(doc(&s), back);
    let ground = ground_paths(doc(&s), back);
    on(&mut s);
    let member = background_shape(doc(&s), back);

    run(&mut s, "shape.sketch", json!({"ids": [member], "on": false, "page": back}));

    let kept = still_drawn(&flat, &paths(doc(&s), back));
    assert!(kept.len() > ground.len(), "the shape is drawn plain: {kept:?}");
    assert!(kept.len() < flat.len(), "the others are drawn by hand: {kept:?}");

    run(&mut s, "shape.sketch", json!({"ids": [member], "on": true, "page": back}));

    assert_eq!(still_drawn(&flat, &paths(doc(&s), back)), ground, "and by hand again, with the seed the command gave it");
}

/// A design shape's 0 is its own setting, as on any shape. Applying the design again makes shapes that hold none.
#[test]
fn a_design_shape_that_holds_a_zero_stays_plain_until_the_design_is_applied_again() {
    let mut s = blank_session();
    let design = first_background(&mut s);
    let back = with_design(&mut s, "page.design_background", &design);
    design_cells(&mut s, back, Some("0"));
    let flat = paths(doc(&s), back);

    on(&mut s);

    assert_eq!(paths(doc(&s), back), flat, "each shape keeps its own 0");
    let member = background_shape(doc(&s), back);
    let seen = run(&mut s, "shape.formatting", json!({"ids": [member], "page": back}))["shapes"][0].clone();
    assert!(seen["sketch"].is_null(), "no sketch is reported: {seen}");

    assert_eq!(with_design(&mut s, "page.design_background", &design), back, "the same design page");

    let ground = ground_paths(doc(&s), back);
    let drawn = paths(doc(&s), back);
    off(&mut s);
    assert_eq!(still_drawn(&paths(doc(&s), back), &drawn), ground, "every shape but the ground was drawn by hand");
}

/// A design that holds no sketch cell at all, in a hand-drawn drawing: the ground, and the paper under a border, are not wobbled.
#[test]
fn the_ground_of_a_design_fills_the_page_to_its_edges_in_a_hand_drawn_drawing() {
    for (command, design) in [("page.design_background", None), ("page.design_border", Some("harbor-docket"))] {
        let mut s = blank_session();
        let design = design.map_or_else(|| first_background(&mut s), str::to_owned);
        on(&mut s);
        let back = with_design(&mut s, command, &design);
        design_cells(&mut s, back, None);
        let ground = ground_paths(doc(&s), back);
        let drawn = paths(doc(&s), back);
        off(&mut s);
        assert_eq!(still_drawn(&ground, &drawn), ground, "{command}: the ground is drawn whole");
        assert_eq!(still_drawn(&ground, &paths(doc(&s), back)), ground, "{command}: as it is in a plain drawing");
    }
}
