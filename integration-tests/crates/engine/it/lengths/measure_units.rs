//! The page's measurement units: the twenty of Page Properties' list. `page.units` gives the page's
//! `DrawingScale` the unit's `U` and keeps its number, so the scale, the page and the shapes are as they were; `page.presets` lists the twenty in order and `page.setup` says which
//! the page has. The units are kept by `.diacraft`, VSDX and `.odg` files, new and saved in place, and the text a field prints of a page length follows them.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use serde_json::{Value as Json, json};

use crate::draw::alt_text::alt_text_files::reopened;
use crate::draw::shapes::edit::drop_shape;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The twenty, as R17 lists them, with the `U` each gives the page.
const LIST: [(&str, &str); 20] = [
    ("Inches", "IN_F"),
    ("Feet and Inches", "F_I"),
    ("Yards", "YD"),
    ("Miles", "MI_F"),
    ("Inches (decimal)", "IN"),
    ("Feet (decimal)", "FT"),
    ("Miles (decimal)", "MI"),
    ("Millimeters", "MM"),
    ("Centimeters", "CM"),
    ("Meters", "M"),
    ("Kilometers", "KM"),
    ("Picas", "P"),
    ("Points", "PT"),
    ("Ciceros", "C"),
    ("Didots", "D"),
    ("Weeks", "EW"),
    ("Days", "ED"),
    ("Hours", "EH"),
    ("Minutes", "EM"),
    ("Seconds", "ES"),
];

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// The `V` text and the `U` of the cell `name` the first page's sheet holds.
fn page_cell(s: &Session, name: &str) -> (Option<String>, Option<String>) {
    let cell = s.document().unwrap().page(1).unwrap().sheet.cell(name).cloned();
    (cell.as_ref().and_then(|c| c.value.as_ref().map(|v| v.text().to_owned())), cell.and_then(|c| c.unit.map(|u| u.to_string())))
}

fn units_of(s: &mut Session) -> (String, Json) {
    let setup = run(s, "page.setup", json!({}));
    (setup["units"]["code"].as_str().unwrap_or_default().to_owned(), setup["units"]["name"].clone())
}

/// `page.presets` lists the twenty, in the order, each with its words and its code.
#[test]
fn the_presets_list_the_twenty_units_in_order() {
    let mut s = blank_session();
    let presets = run(&mut s, "page.presets", json!({}));
    let listed: Vec<(String, String)> = presets["units"]
        .as_array()
        .expect("page.presets lists `units`")
        .iter()
        .map(|u| (u["name"].as_str().unwrap().to_owned(), u["code"].as_str().unwrap().to_owned()))
        .collect();
    let expected: Vec<(String, String)> = LIST.iter().map(|(n, c)| ((*n).to_owned(), (*c).to_owned())).collect();
    assert_eq!(listed, expected);
}

/// A new US drawing measures in fractional inches, Inches (`IN_F`), on the drawing side and the
/// paper side of its scale, as the reference's does: the blank page, `file.new` in US units with no template and with a template, and a page `page.add` makes with no page to
/// copy. A metric drawing is unchanged.
#[test]
fn a_new_us_drawing_and_a_page_added_from_nothing_are_in_fractional_inches() {
    let mut s = blank_session();
    assert_eq!(units_of(&mut s), ("IN_F".to_owned(), json!("Inches")));
    assert_eq!(page_cell(&s, "PageScale").1.as_deref(), Some("IN_F"), "the paper side too");
    // Two templates the catalogue offers in US units on this build (a template whose stencil family has not landed is not offered), and none.
    let mut s0 = Session::isolated();
    let list = run(&mut s0, "template.list", json!({}));
    let offered: Vec<String> = list["templates"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["variants"].as_array().is_some_and(|v| v.iter().any(|u| u == "us")))
        .filter_map(|t| t["id"].as_str().map(str::to_owned))
        .take(2)
        .collect();
    assert_eq!(offered.len(), 2, "{list}");
    for template in [None, offered.first().map(String::as_str), offered.get(1).map(String::as_str)] {
        let mut us = Session::isolated();
        let mut params = json!({"units": "us"});
        if let Some(id) = template {
            params["template"] = json!(id);
        }
        run(&mut us, "file.new", params);
        assert_eq!(units_of(&mut us), ("IN_F".to_owned(), json!("Inches")), "{template:?}");
        assert_eq!(page_cell(&us, "PageScale").1.as_deref(), Some("IN_F"), "{template:?}");
        let mut metric = Session::isolated();
        let mut params = json!({"units": "metric"});
        if let Some(id) = template {
            params["template"] = json!(id);
        }
        run(&mut metric, "file.new", params);
        assert_eq!(units_of(&mut metric).0, "MM", "{template:?}: a metric drawing is unchanged");
    }
    let added = run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap();
    let setup = run(&mut s, "page.setup", json!({ "page": added }));
    assert_eq!(setup["units"]["code"], "IN_F", "a page made from nothing");
}

/// A drawing scale chosen in inches keeps a page in fractional inches fractional, and the paper side of the scale follows the inch form the
/// person chooses: the paper side of 1/4" = 1' 0" stays `IN_F` and its drawing side is feet; No scale and a custom scale in inches give `IN_F` on both sides; Inches
/// (decimal) turns both sides decimal, and a scale in inches then stays decimal.
#[test]
fn a_scale_in_inches_keeps_a_fractional_page_fractional() {
    let mut s = blank_session();
    let units = |s: &Session| (page_cell(s, "PageScale").1.unwrap_or_default(), page_cell(s, "DrawingScale").1.unwrap_or_default());
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    run(&mut s, "page.scale", json!({"preset": "arch_1_4"}));
    assert_eq!(units(&s), pair("IN_F", "FT"));
    run(&mut s, "page.scale", json!({"preset": "none"}));
    assert_eq!(units(&s), pair("IN_F", "IN_F"), "No scale on a page whose paper side is fractional");
    assert_eq!(units_of(&mut s), ("IN_F".to_owned(), json!("Inches")));
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 10.0, "drawing_unit": "in"}));
    assert_eq!(units(&s), pair("IN_F", "IN_F"));
    let k = run(&mut s, "page.setup", json!({}))["drawing"]["units_per_inch"].as_f64().unwrap();
    run(&mut s, "page.units", json!({"units": "IN"}));
    assert_eq!(units(&s), pair("IN", "IN"), "the paper side follows the inch form chosen");
    assert!((run(&mut s, "page.setup", json!({}))["drawing"]["units_per_inch"].as_f64().unwrap() - k).abs() < 1e-9, "the scale is unchanged");
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 2.0, "drawing_unit": "in"}));
    assert_eq!(units(&s), pair("IN", "IN"), "a page in decimal inches stays decimal");
    run(&mut s, "page.units", json!({"units": "MM"}));
    assert_eq!(units(&s), pair("IN", "MM"), "a unit that is no inch leaves the paper side as it is");
    run(&mut s, "page.units", json!({"units": "IN_F"}));
    assert_eq!(units(&s), pair("IN_F", "IN_F"));
}

/// A new US drawing's grid takes the fractional ladder (halves: 1/8 in at 100% zoom) and its rulers count in
/// eighths of an inch; a page in decimal inches takes the decimal ladder (0.2 in at 100%) and its rulers count in tenths. Snapping follows the grid.
#[test]
fn a_fractional_page_steps_in_halves_and_a_decimal_page_in_tenths() {
    use diacraft_engine::snap::{Axis, Ladder, SnapPage};
    let mut s = blank_session();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let grid = SnapPage::read(s.document().unwrap(), 1).unwrap().grid;
    let look = grid.look(Axis::X, 1.0, 96.0, 1.0).unwrap();
    assert_eq!(look.ladder, Ladder::Halves, "a new drawing's grid is the fractional ladder");
    assert!(near(look.lines.pitch, 0.125), "{}", look.lines.pitch);
    let ruler = grid.ruler(Axis::X, 1.0, 96.0).unwrap();
    assert!(near(ruler.pitch, 0.125), "the ruler in eighths: {}", ruler.pitch);
    run(&mut s, "page.units", json!({"units": "IN"}));
    let grid = SnapPage::read(s.document().unwrap(), 1).unwrap().grid;
    let look = grid.look(Axis::X, 1.0, 96.0, 1.0).unwrap();
    assert_eq!(look.ladder, Ladder::Decimal);
    assert!(near(look.lines.pitch, 0.2), "{}", look.lines.pitch);
    let ruler = grid.ruler(Axis::X, 1.0, 96.0).unwrap();
    assert!(near(ruler.pitch, 0.1), "the ruler in tenths: {}", ruler.pitch);
    // Miles in their two forms count the same way.
    for (code, halves) in [("MI_F", true), ("MI", false)] {
        run(&mut s, "page.units", json!({ "units": code }));
        let grid = SnapPage::read(s.document().unwrap(), 1).unwrap().grid;
        assert_eq!(grid.look(Axis::X, 1.0e-5, 96.0, 1.0).map(|l| l.ladder), Some(if halves { Ladder::Halves } else { Ladder::Decimal }), "{code}");
    }
}

/// Each of the twenty: `page.units` writes `DrawingScale`'s `U` and keeps its `V`, so the scale, the page's size and a shape's place are unchanged; it is one undo step, a call
/// for the units the page has is none, and undo puts the units back.
#[test]
fn each_unit_is_set_with_the_scale_and_the_shapes_unchanged_in_one_undo_step() {
    let mut s = blank_session();
    // 1 inch on paper to 10 feet: a drawing scale whose cells are not 1.
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 10.0, "drawing_unit": "ft"}));
    let id = drop_shape(&mut s, "rectangle", 4.0, 3.0);
    let before = run(&mut s, "page.setup", json!({}));
    let frame = shape_frame(s.document().unwrap(), 1, id).unwrap();
    let (scale_v, _) = page_cell(&s, "DrawingScale");
    let (paper_cell, mut paper_unit) = page_cell(&s, "PageScale");
    for (name, code) in LIST {
        let steps = undo_steps(&s);
        let answer = run(&mut s, "page.units", json!({ "units": code }));
        assert_eq!(answer["units"]["code"], code, "{name}: the answer is the page's setup");
        assert_eq!(answer["units"]["name"], name);
        assert_eq!(page_cell(&s, "DrawingScale"), (scale_v.clone(), Some(code.to_owned())), "{name}: the number is kept, the unit is the code");
        // The paper side keeps its number, and its unit unless the units chosen are a form of the inch, which it follows.
        if matches!(code, "IN" | "IN_F") && matches!(paper_unit.as_deref(), Some("IN" | "IN_F")) {
            paper_unit = Some(code.to_owned());
        }
        assert_eq!(page_cell(&s, "PageScale"), (paper_cell.clone(), paper_unit.clone()), "{name}: the paper side");
        assert_eq!(answer["drawing"], before["drawing"], "{name}: the drawing scale and the page's drawing size are unchanged");
        assert_eq!(
            (answer["width"].clone(), answer["height"].clone()),
            (before["width"].clone(), before["height"].clone()),
            "{name}: the page on paper"
        );
        assert_eq!(shape_frame(s.document().unwrap(), 1, id).unwrap(), frame, "{name}: no shape moves");
        assert_eq!(undo_steps(&s), steps + 1, "{name}: one undo step");
        run(&mut s, "page.units", json!({ "units": code }));
        assert_eq!(undo_steps(&s), steps + 1, "{name}: the units the page has already are no undo step");
    }
    // Undo puts the units back, one choice at a time.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(units_of(&mut s).0, "EM");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(units_of(&mut s).0, "EH");
}

/// The list's words name a unit as its code does, in any case; anything else is refused in words and changes nothing.
#[test]
fn the_units_are_named_by_code_or_words_and_anything_else_is_refused() {
    let mut s = blank_session();
    run(&mut s, "page.units", json!({"units": "feet and inches"}));
    assert_eq!(units_of(&mut s), ("F_I".to_owned(), json!("Feet and Inches")));
    run(&mut s, "page.units", json!({"units": "mm", "page": 1}));
    assert_eq!(units_of(&mut s).0, "MM");
    let steps = undo_steps(&s);
    for bad in [json!({"units": "furlongs"}), json!({"units": "DEG"}), json!({}), json!({"units": 3}), json!({"units": "mm", "page": 99})] {
        let refused = s.execute("page.units", &bad).unwrap_err().to_string();
        assert!(!refused.is_empty(), "{bad}");
    }
    let words = s.execute("page.units", &json!({"units": "furlongs"})).unwrap_err().to_string();
    assert!(words.contains("page.presets"), "the refusal says where the list is: {words}");
    assert_eq!(undo_steps(&s), steps);
    assert_eq!(units_of(&mut s).0, "MM");
}

/// A page whose `DrawingScale` holds a formula keeps its number: the formula is replaced by the value it gives, in the new unit, so the cell's unit is not worked back out of the
/// formula's.
#[test]
fn a_drawing_scale_formula_gives_way_to_its_value_in_the_new_unit() {
    let mut s = blank_session();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "DrawingScale", "formula": "1 ft*2"}));
    assert!(s.document().unwrap().page(1).unwrap().sheet.cell("DrawingScale").unwrap().formula.text().is_some(), "a formula, not a value");
    let k = run(&mut s, "page.setup", json!({}))["drawing"]["units_per_inch"].as_f64().unwrap();
    assert!((k - 24.0).abs() < 1e-9, "{k}");
    run(&mut s, "page.units", json!({"units": "MM"}));
    let setup = run(&mut s, "page.setup", json!({}));
    assert!((setup["drawing"]["units_per_inch"].as_f64().unwrap() - 24.0).abs() < 1e-9, "the scale is kept");
    assert_eq!(setup["units"]["code"], "MM");
    assert_eq!(setup["scale"]["drawing_unit"], "MM");
    let cell = s.document().unwrap().page(1).unwrap().sheet.cell("DrawingScale").cloned().unwrap();
    assert_eq!(cell.unit.as_deref(), Some("MM"));
    let worked = diacraft_engine::draw::units_per_inch(s.document().unwrap(), 1);
    assert!((worked - 24.0).abs() < 1e-9, "{worked}");
}

/// The text a field prints of the page's `DrawingScale` (a dimension's way of naming the page's unit) follows the units: `0.## u` prints the number in the unit and its short label.
#[test]
fn a_field_that_prints_a_page_length_follows_the_units() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 4.0, 3.0);
    run(&mut s, "text.insert_field", json!({"id": id, "category": "custom", "formula": "ThePage!DrawingScale", "format": "0.## u"}));
    let shown = |s: &Session| {
        diacraft_engine::draw::text_view(s.document().unwrap(), 1, id).unwrap().fields.first().map(|f| f.text.clone()).unwrap_or_default()
    };
    assert_eq!(shown(&s), "1 in.");
    run(&mut s, "page.units", json!({"units": "MM"}));
    assert_eq!(shown(&s), "25.4 mm.", "the field was worked out again");
    run(&mut s, "page.units", json!({"units": "ED"}));
    assert_eq!(shown(&s), "1 ed.", "The inch is an elapsed day");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s), "25.4 mm.");
}

/// Each of the twenty comes back from a new drawing saved as `.diacraft`, VSDX and `.odg`, with the scale it had.
#[test]
fn each_unit_comes_back_from_a_new_drawing_saved_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        for (name, code) in LIST {
            let mut s = blank_session();
            run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 4.0, "drawing_unit": "in"}));
            run(&mut s, "page.units", json!({ "units": code }));
            let dir = Dir::new();
            let path = dir.path(&format!("units.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = reopened(&path);
            let setup = run(&mut back, "page.setup", json!({}));
            assert_eq!(setup["units"]["code"], code, "{ext}: {name}");
            assert_eq!(setup["units"]["name"], name, "{ext}");
            assert!((setup["drawing"]["units_per_inch"].as_f64().unwrap() - 4.0).abs() < 1e-9, "{ext}: {name}: the scale");
        }
    }
}

/// A drawing read from a file, given other units and saved in its own format (the splice), opens in them; and a save with no edit keeps the units it had.
#[test]
fn units_changed_in_a_file_are_saved_in_place_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        for (first, then) in [("IN_F", "F_I"), ("MM", "EW"), ("PT", "C")] {
            let mut s = blank_session();
            run(&mut s, "page.units", json!({ "units": first }));
            let dir = Dir::new();
            let path = dir.path(&format!("units.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut open = reopened(&path);
            assert_eq!(units_of(&mut open).0, first, "{ext}");
            run(&mut open, "page.units", json!({ "units": then }));
            run(&mut open, "file.save", json!({}));
            let mut back = reopened(&path);
            assert_eq!(units_of(&mut back).0, then, "{ext}: {first} to {then}");
            // A save with no edit keeps them.
            run(&mut back, "file.save", json!({}));
            assert_eq!(units_of(&mut reopened(&path)).0, then, "{ext}: saved again with no edit");
        }
    }
}

/// The snap's grid and ruler read the page's units: a page in millimetres counts the ruler in millimetres, one in weeks in weeks of seven drawing inches.
#[test]
fn the_rulers_and_the_grid_count_in_the_pages_units() {
    let mut s = blank_session();
    for (code, inches_per_unit) in [("MM", 1.0 / 25.4), ("EW", 7.0), ("F_I", 12.0), ("IN_F", 1.0)] {
        run(&mut s, "page.units", json!({ "units": code }));
        let unit = diacraft_engine::snap::SnapPage::read(s.document().unwrap(), 1).unwrap().grid.ruler_unit;
        assert_eq!(unit.code(), code);
        assert!((diacraft_engine::lengths::inches_per_unit(unit) - inches_per_unit).abs() < 1e-12, "{code}");
        // A shape's width in the page's units, as Size & Position shows it.
        let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
        let width = shape_frame(s.document().unwrap(), 1, id).unwrap().width;
        let shown = diacraft_engine::lengths::length_text(width, unit);
        let back = diacraft_engine::lengths::parse_length(&shown, unit).unwrap();
        assert!((back - width).abs() < 1e-3 * inches_per_unit.max(1.0), "{code}: {shown}");
    }
}
