//! The residential electrical stencil through the public commands: the plan's red tests, and the places of an
//! enclosure's spaces, which are one contract with the panel rules.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, ShapeRef, ShapeType, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::Session;
use crate::draw::actions::{Dialog, drop_dialog};
use crate::draw::connection_points;
use crate::draw::worked::Worked;

const STENCIL: &str = "residential-equipment";
const ENCLOSURES: [u32; 3] = [8, 12, 24];

/// Every master of the stencil, in the order of the Shapes window: its id after the stencil's, its marker word and its default size in inches.
const MASTERS: [(&str, &str, f64, f64); 11] = [
    ("enclosure-8", "enclosure-8", 3.4, 3.28),
    ("enclosure-12", "enclosure-12", 3.4, 4.32),
    ("enclosure-24", "enclosure-24", 3.4, 7.44),
    ("breaker", "breaker-1", 1.08, 0.48),
    ("test-button-breaker", "breaker-1", 1.08, 0.48),
    ("double-pole-breaker", "breaker-2", 1.08, 1.00),
    ("filler-plate", "filler", 1.08, 0.48),
    ("single-pole-symbol", "symbol-1", 1.2, 0.6),
    ("double-pole-symbol", "symbol-2", 1.2, 1.0),
    ("load", "load", 1.4, 0.6),
    ("panel-directory", "directory", 3.0, 5.0),
];

const PARTS: [&str; 4] = ["breaker", "test-button-breaker", "double-pole-breaker", "filler-plate"];

/// A place in a shape's own inches, and a straight line between two.
type Place = (f64, f64);
type Line = (Place, Place);

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A new drawing with a page large enough for a 24-space enclosure.
fn blank() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "page.size", json!({"page": 1, "width": 20.0, "height": 20.0}));
    s
}

fn full(master: &str) -> String {
    format!("{STENCIL}.{master}")
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": full(master), "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn dropped(master: &str) -> (Session, u32) {
    let mut s = blank();
    let id = drop_at(&mut s, master, 10.0, 10.0);
    (s, id)
}

fn shape_ref(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()
}

/// The number of a cell as it is worked out for this shape, a saved value or none.
fn number(s: &Session, id: u32, address: &CellAddr) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_ref(s, id));
    Worked::new(doc).number_at(&Resolver::new(doc), &sheet, address).unwrap_or_else(|| panic!("shape {id}: {address:?} has no number"))
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    number(s, id, &CellAddr::direct(name))
}

fn optional_cell(s: &Session, id: u32, name: &str) -> Option<f64> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_ref(s, id));
    Worked::new(doc).number_at(&Resolver::new(doc), &sheet, &CellAddr::direct(name))
}

/// The text of a cell, as it is saved.
fn text_of(s: &Session, id: u32, address: &CellAddr) -> Option<String> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_ref(s, id));
    let found = Resolver::new(doc).resolve(&sheet, address)?;
    Some(found.value.cell?.value.as_ref()?.text().to_owned())
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The words the shape shows.
fn shown(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = shape_ref(s, id);
    crate::draw::shown_parts_with(&Resolver::new(doc), &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(text) => Some(text.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// The line segments of every `Geometry` section of the shape, as the pairs of its ends in the shape's own inches.
fn segments(s: &Session, id: u32) -> Vec<Line> {
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let sheet = SheetRef::Shape(shape_ref(s, id));
    let (w, h) = (cell(s, id, "Width"), cell(s, id, "Height"));
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let mut here = None;
        for row in res.effective_rows(&sheet, &key).unwrap() {
            let at = |name: &str| {
                worked
                    .number_at(&res, &sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name))
                    .unwrap_or_else(|| panic!("{key:?} has no {name}"))
            };
            let kind = row.row_type.as_deref().unwrap_or("");
            let point = if kind.starts_with("Rel") { (at("X") * w, at("Y") * h) } else { (at("X"), at("Y")) };
            match kind {
                "MoveTo" | "RelMoveTo" => here = Some(point),
                "LineTo" | "RelLineTo" => {
                    out.push((here.unwrap_or_else(|| panic!("a line with no start")), point));
                    here = Some(point);
                }
                other => panic!("an enclosure draws straight lines only, not {other}"),
            }
        }
    }
    out
}

// ---- the listing --------------------------------------------------------------------------------------------------------------------

#[test]
fn residential_equipment_is_offered_in_engineering_electrical_with_its_eleven_masters() {
    let mut s = blank();
    let list = run(&mut s, "stencil.list", json!({}));
    let offered = list["available"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).unwrap_or_else(|| panic!("{STENCIL} is offered"));
    assert_eq!(offered["name"], "Residential Equipment");
    assert_eq!(offered["masters_total"], MASTERS.len());
    let path: Vec<&str> = offered["category_path"].as_array().unwrap().iter().filter_map(|f| f["id"].as_str()).collect();
    assert_eq!(path, ["engineering", "electrical-engineering"]);
    run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    let list = run(&mut s, "stencil.list", json!({}));
    let open = list["stencils"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).unwrap();
    let ids: Vec<&str> = open["masters"].as_array().unwrap().iter().filter_map(|m| m["id"].as_str()).collect();
    assert_eq!(ids, MASTERS.map(|m| full(m.0)).each_ref().map(String::as_str));
    // A name of ours is a name a person drops by.
    let found = run(&mut s, "stencil.search", json!({"text": "double pole breaker"}));
    assert!(found["results"].to_string().contains(&full("double-pole-breaker")), "{found}");
}

#[test]
fn the_template_residential_electrical_panel_is_listed_and_opens_the_stencil() {
    let mut s = Session::new();
    let listed = run(&mut s, "template.list", json!({}));
    assert!(listed.to_string().contains("\"residential_electrical_panel\""), "{listed}");
    run(&mut s, "file.new", json!({"template": "residential_electrical_panel"}));
    let list = run(&mut s, "stencil.list", json!({}));
    assert!(list["stencils"].as_array().unwrap().iter().any(|e| e["id"] == STENCIL), "{list}");
}

// ---- the plan's tests --------------------------------------------------------------------------------------------------------------

#[test]
fn each_master_drops_at_its_default_size_with_the_marker_word_of_its_part() {
    for (master, word, width, height) in MASTERS {
        let (s, id) = dropped(master);
        assert!((cell(&s, id, "Width") - width).abs() < 1e-9, "{master}: width {}", cell(&s, id, "Width"));
        assert!((cell(&s, id, "Height") - height).abs() < 1e-9, "{master}: height {}", cell(&s, id, "Height"));
        assert_eq!(text_of(&s, id, &user("DiaCraftPart")).as_deref(), Some(word), "{master}");
    }
    for spaces in ENCLOSURES {
        let (s, id) = dropped(&format!("enclosure-{spaces}"));
        assert_eq!(number(&s, id, &user("Spaces")), f64::from(spaces));
    }
}

#[test]
fn parts_fit_the_pitch_at_their_default_sizes() {
    for spaces in ENCLOSURES {
        let (s, id) = dropped(&format!("enclosure-{spaces}"));
        let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        let (sx, sy) = (w / 3.4, h / (1.2 + 0.52 * f64::from(spaces) / 2.0));
        // Half a pitch is 0.26: a single part is no taller than a row, a tied one no taller than two, and a part is no wider than a column.
        for part in PARTS {
            let (p, pid) = dropped(part);
            let (pw, ph) = (cell(&p, pid, "Width"), cell(&p, pid, "Height"));
            let rows = if part == "double-pole-breaker" { 2.0 } else { 1.0 };
            assert!(pw <= 1.08 * sx + 1e-9, "{part}: {pw} wide in a column of {}", 1.08 * sx);
            assert!(ph < rows * 0.52 * sy + 1e-9, "{part}: {ph} high in {rows} rows");
            assert!(ph > (rows - 1.0) * 0.52 * sy + 0.26 * sy, "{part}: {ph} does not fill its rows");
        }
    }
}

/// Where the columns are, as shares of the contract: the left (odd) column's middle is 1.06 from the left edge, the right (even) one 2.34, a row's middle `0.8 + 0.26` below the top and
/// 0.52 more for each row.
fn space_middle(space: u32, width: f64, height: f64, spaces: u32) -> (f64, f64) {
    let (sx, sy) = (width / 3.4, height / (1.2 + 0.52 * f64::from(spaces) / 2.0));
    let x = if space % 2 == 1 { 1.06 } else { 2.34 } * sx;
    let row = f64::from((space - 1) / 2);
    (x, height - (1.06 + 0.52 * row) * sy)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

/// The middle of space `space` on the page, of an enclosure of `spaces` spaces at its default size, pinned at `at`.
fn space_on_page(at: Place, spaces: u32, space: u32) -> Place {
    let (width, height) = (3.4, 1.2 + 0.52 * f64::from(spaces) / 2.0);
    let (x, y) = space_middle(space, width, height, spaces);
    (at.0 - width / 2.0 + x, at.1 - height / 2.0 + y)
}

/// Moves the shape's pin from where it is to `to`.
fn move_to(s: &mut Session, id: u32, to: Place) {
    let (dx, dy) = (to.0 - cell(s, id, "PinX"), to.1 - cell(s, id, "PinY"));
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

#[test]
fn the_slot_rows_stand_where_the_spaces_are() {
    for spaces in ENCLOSURES {
        let (mut s, id) = dropped(&format!("enclosure-{spaces}"));
        for resized in [false, true] {
            if resized {
                run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "6.8 in"}));
                let tall = 2.0 * cell(&s, id, "Height");
                run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": format!("{tall} in")}));
            }
            let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let (sx, sy) = (w / 3.4, h / (1.2 + 0.52 * f64::from(spaces) / 2.0));
            let lines = segments(&s, id);
            for space in 1..=spaces {
                let (x, y) = space_middle(space, w, h, spaces);
                let (dx, dy) = (0.54 * sx, 0.24 * sy);
                let corners = [(x - dx, y - dy), (x + dx, y - dy), (x + dx, y + dy), (x - dx, y + dy)];
                for i in 0..4 {
                    let (a, b) = (corners[i], corners[(i + 1) % 4]);
                    assert!(
                        lines.iter().any(|&(p, q)| (near(p, a) && near(q, b)) || (near(p, b) && near(q, a))),
                        "{spaces} spaces, space {space}, resized {resized}: no edge {a:?} to {b:?}"
                    );
                }
            }
        }
    }
}

/// A digit's strokes, relative to the left end of its strokes and the middle of its row, in the contract's inches, in a form that does not depend on the order they are drawn in.
#[expect(clippy::cast_possible_truncation, reason = "a digit's strokes are within its cell, so their millionths fit i64")]
fn shape_of(cluster: &[Line], left: f64, middle: f64, (sx, sy): (f64, f64)) -> String {
    // Millionths of an inch, as whole numbers: no place of a digit's grid lies half way between two.
    let whole = |n: f64| (n * 1_000_000.0).round() as i64;
    let point = |p: Place| (whole((p.0 - left) / sx), whole((p.1 - middle) / sy));
    let mut lines: Vec<((i64, i64), (i64, i64))> = cluster
        .iter()
        .map(|&(a, b)| {
            let (a, b) = (point(a), point(b));
            if a <= b { (a, b) } else { (b, a) }
        })
        .collect();
    lines.sort_unstable();
    format!("{lines:?}")
}

/// The strokes of the number of a space, cut into digits where the strokes leave a gap along x.
fn digits_of(lines: &[Line], space: u32, width: f64, height: f64, spaces: u32) -> Vec<String> {
    let (sx, sy) = (width / 3.4, height / (1.2 + 0.52 * f64::from(spaces) / 2.0));
    let (_, y) = space_middle(space, width, height, spaces);
    // The number of an odd space is left of the left column, of an even one right of the right column.
    let (from, to) = if space % 2 == 1 { (0.14 * sx, 0.50 * sx) } else { (2.90 * sx, 3.26 * sx) };
    let inside = |p: Place| p.0 >= from && p.0 <= to && (p.1 - y).abs() <= 0.2 * sy;
    let mut held: Vec<_> = lines.iter().copied().filter(|&(a, b)| inside(a) && inside(b)).collect();
    held.sort_by(|a, b| a.0.0.min(a.1.0).total_cmp(&b.0.0.min(b.1.0)));
    let mut clusters: Vec<(f64, f64, Vec<Line>)> = Vec::new();
    for line in held {
        let (l, r) = (line.0.0.min(line.1.0), line.0.0.max(line.1.0));
        match clusters.last_mut() {
            Some((_, right, held)) if l <= *right + 0.005 * sx => {
                *right = right.max(r);
                held.push(line);
            }
            _ => clusters.push((l, r, vec![line])),
        }
    }
    clusters.iter().map(|(left, _, held)| shape_of(held, *left, y, (sx, sy))).collect()
}

#[test]
fn the_enclosures_are_numbered_1_to_n() {
    // What shape each digit is drawn as, the same in every number of every enclosure.
    let mut shapes: BTreeMap<char, String> = BTreeMap::new();
    for spaces in ENCLOSURES {
        let (s, id) = dropped(&format!("enclosure-{spaces}"));
        let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        let lines = segments(&s, id);
        for space in 1..=spaces {
            let wanted = space.to_string();
            let found = digits_of(&lines, space, w, h, spaces);
            assert_eq!(found.len(), wanted.len(), "{spaces} spaces: space {space} shows {} digits, not {wanted}", found.len());
            for (digit, shape) in wanted.chars().zip(found) {
                let held = shapes.entry(digit).or_insert_with(|| shape.clone());
                assert_eq!(held, &shape, "{spaces} spaces: space {space} draws {digit} as no other number does");
            }
        }
        // And no number past the last space stands on either side.
        for space in [spaces + 1, spaces + 2] {
            let (_, y) = space_middle(space, w, h, spaces);
            assert!(!lines.iter().any(|&(a, b)| (a.1 - y).abs() < 0.2 && (b.1 - y).abs() < 0.2 && a.0 < 0.5 && b.0 < 0.5), "past {spaces}");
        }
    }
    assert_eq!(shapes.len(), 10, "every digit appears");
    let mut distinct: Vec<&String> = shapes.values().collect();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 10, "the ten digits are ten figures: {shapes:?}");
}

#[test]
fn each_part_is_one_shape_or_a_locked_group() {
    for (master, ..) in MASTERS {
        let (s, id) = dropped(master);
        let kind = s.document().unwrap().shape(&shape_ref(&s, id)).unwrap().kind.clone();
        if kind == ShapeType::Group {
            assert_eq!(optional_cell(&s, id, "LockRotate"), Some(1.0), "{master}: a group is locked against a turn");
        } else {
            assert_eq!(kind, ShapeType::Shape, "{master}");
        }
        let angle = optional_cell(&s, id, "Angle").unwrap_or(0.0);
        assert_eq!(angle, 0.0, "{master}: a part has no turn");
    }
}

#[test]
fn every_part_has_a_point_on_each_side() {
    for (master, _, width, height) in MASTERS {
        let (s, id) = dropped(master);
        let points = connection_points(s.document().unwrap(), 1, id);
        let found: Vec<(f64, f64, f64, f64)> = points.iter().map(|p| (p.x - 10.0, p.y - 10.0, p.dir_x, p.dir_y)).collect();
        let (hw, hh) = (width / 2.0, height / 2.0);
        for want in [(0.0, hh, 0.0, 1.0), (-hw, 0.0, -1.0, 0.0), (0.0, -hh, 0.0, -1.0), (hw, 0.0, 1.0, 0.0)] {
            assert!(
                found.iter().any(|f| (f.0 - want.0).abs() < 1e-6 && (f.1 - want.1).abs() < 1e-6 && (f.2, f.3) == (want.2, want.3)),
                "{master}: no point {want:?} in {found:?}"
            );
        }
        assert_eq!(found.len(), 4, "{master}");
    }
}

/// The flag says what is true: the rules raise it on a part that has no free place, lower it when a move finds the part one, and lower a flag that nothing calls for.
/// The line is red with the flag and only with it.
#[test]
fn the_conflict_colour_shows_only_with_the_flag() {
    const AT: Place = (4.0, 10.0);
    for part in PARTS {
        let mut s = blank();
        drop_at(&mut s, "enclosure-8", AT.0, AT.1);
        let fillers: Vec<u32> = (1..=8)
            .map(|space| {
                let (x, y) = space_on_page(AT, 8, space);
                drop_at(&mut s, "filler-plate", x, y)
            })
            .collect();
        // The part comes clear of the enclosure: in no space, and with no conflict.
        let id = drop_at(&mut s, part, 10.0, 10.0);
        let line = |s: &Session| text_of(s, id, &CellAddr::direct("LineColor")).unwrap_or_default();
        let flag = |s: &Session| number(s, id, &user("Conflict"));
        assert_eq!(flag(&s), 0.0, "{part}: dropped with no conflict");
        let ordinary = line(&s);
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "User.Conflict", "formula": "1"}));
        assert_eq!((flag(&s), line(&s)), (0.0, ordinary.clone()), "{part}: a flag that nothing calls for is lowered");

        // Every space is held: moved onto the first (a double-pole breaker onto the first and third), the part stays there, marked.
        let held: &[usize] = if part == "double-pole-breaker" { &[0, 2] } else { &[0] };
        let (first, second) = (space_on_page(AT, 8, 1), space_on_page(AT, 8, 3));
        let onto = if held.len() == 2 { (first.0, (first.1 + second.1) / 2.0) } else { first };
        move_to(&mut s, id, onto);
        assert_eq!(flag(&s), 1.0, "{part}: no free place");
        let marked = line(&s);
        assert_ne!(marked, ordinary, "{part}: the flag changes the line");

        // The places become free, and a move onto them takes the part in: the line is ordinary again.
        let freed: Vec<u32> = held.iter().map(|&at| fillers[at]).collect();
        run(&mut s, "shape.delete", json!({ "ids": freed }));
        move_to(&mut s, id, (onto.0 + 0.1, onto.1 + 0.1));
        assert!(near((cell(&s, id, "PinX"), cell(&s, id, "PinY")), onto), "{part}: in its space");
        assert_eq!(flag(&s), 0.0, "{part}: the conflict is over");
        assert_eq!(line(&s), ordinary, "{part}: the line is ordinary again");
        // The colours: RGB(40,40,40) and RGB(200,30,30).
        assert_eq!((ordinary.to_ascii_lowercase().as_str(), marked.to_ascii_lowercase().as_str()), ("#282828", "#c81e1e"), "{part}");
    }
    // A part that is no breaker or filler has no flag and no red line.
    for other in ["enclosure-8", "single-pole-symbol", "load", "panel-directory"] {
        let (s, id) = dropped(other);
        assert!(text_of(&s, id, &user("Conflict")).is_none(), "{other}");
    }
}

#[test]
fn the_breaker_text_is_its_circuit() {
    for part in ["breaker", "test-button-breaker", "double-pole-breaker"] {
        let (mut s, id) = dropped(part);
        assert_eq!(shown(&s, id), "", "{part}: a breaker is dropped with no circuit");
        for row in ["Circuit", "Rating", "Load"] {
            assert!(text_of(&s, id, &CellAddr::in_row("Property", None, RowKey::name(row), "Label")).is_some(), "{part}: {row}");
        }
        run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Circuit", "value": "Studio equipment"}));
        assert_eq!(shown(&s, id), "Studio equipment", "{part}");
        run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Circuit", "value": "Kitchen"}));
        assert_eq!(shown(&s, id), "Kitchen", "{part}");
    }
    let (s, id) = dropped("filler-plate");
    assert_eq!(shown(&s, id), "", "a filler says nothing");
}

#[test]
fn a_drop_of_a_breaker_or_a_symbol_asks_for_its_circuit_and_no_other_part_asks() {
    for (master, ..) in MASTERS {
        let (s, id) = dropped(master);
        let asked = drop_dialog(s.document().unwrap(), 1, id);
        if master.ends_with("breaker") || master.ends_with("symbol") {
            assert_eq!(asked, Some(Dialog::ShapeData(&["Circuit"])), "{master}");
        } else {
            assert_eq!(asked, None, "{master}");
        }
    }
}

/// A symbol's label (written by the panel rules on the shape itself) is about 40 characters long and stands below the symbol's lines. The label is the rules' own:
/// a double-pole breaker of the circuit stands in spaces 5 and 7, and the symbol names the circuit.
#[test]
fn a_label_of_40_characters_stands_clear_below_a_symbols_lines() {
    const CIRCUIT: &str = "Studio equipment, 240 V";
    const LABEL: &str = "Spaces 5 and 7 \u{00b7} Studio equipment, 240 V";
    const AT: Place = (4.0, 10.0);
    assert_eq!(LABEL.chars().count(), 40);
    for symbol in ["single-pole-symbol", "double-pole-symbol"] {
        let (mut s, id) = dropped(symbol);
        drop_at(&mut s, "enclosure-8", AT.0, AT.1);
        let (upper, lower) = (space_on_page(AT, 8, 5), space_on_page(AT, 8, 7));
        let breaker = drop_at(&mut s, "double-pole-breaker", upper.0, (upper.1 + lower.1) / 2.0);
        for part in [breaker, id] {
            run(&mut s, "shapedata.set", json!({"id": part, "page": 1, "row": "Circuit", "value": CIRCUIT}));
        }
        assert_eq!(shown(&s, id), LABEL, "{symbol}");
        let top_of_block = cell(&s, id, "TxtPinY") - cell(&s, id, "TxtLocPinY") + cell(&s, id, "TxtHeight");
        assert!(top_of_block < 0.0, "{symbol}: the block's top, {top_of_block}, is below the symbol's box");
        assert!(cell(&s, id, "TxtWidth") >= cell(&s, id, "Width"), "{symbol}: the block is as wide as the symbol");
        // The label fits the block at its width: the height it takes, worked out by the program's own measure, is within the block's.
        let height = cell(&s, id, "TxtHeight");
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LineWeight", "formula": "TEXTHEIGHT(TheText,TxtWidth)"}));
        let needed = cell(&s, id, "LineWeight");
        assert!(needed > 0.0 && needed <= height + 1e-9, "{symbol}: the label needs {needed} of {height}");
    }
}

#[test]
fn the_symbols_name_their_circuit_and_the_directory_is_locked_text() {
    for symbol in ["single-pole-symbol", "double-pole-symbol"] {
        let (s, id) = dropped(symbol);
        assert!(text_of(&s, id, &CellAddr::in_row("Property", None, RowKey::name("Circuit"), "Label")).is_some(), "{symbol}");
        assert_eq!(text_of(&s, id, &user("Spaces")).unwrap_or_default(), "", "{symbol}: the rule writes the spaces");
        assert_eq!(shown(&s, id), "", "{symbol}: the rule writes the label");
    }
    let (s, id) = dropped("panel-directory");
    assert_eq!(cell(&s, id, "LockTextEdit"), 1.0);
    // The master says its name, and the drop is an edit after which the directory is written: this drawing has no enclosure.
    assert_eq!(master_words(&s, id), "Panel Directory");
    assert_eq!(shown(&s, id), "No enclosure in the drawing");
    let doc = s.document().unwrap();
    let stop = Resolver::new(doc).effective_rows(&SheetRef::Shape(shape_ref(&s, id)), &SectionKey::new("Tabs", None));
    assert!(stop.is_some_and(|rows| !rows.is_empty()), "the lines have a tab stop");
    let (s, id) = dropped("load");
    assert_eq!(shown(&s, id), "Load");
}

/// The characters of the text that the shape's master holds.
fn master_words(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let step = Resolver::new(doc).master_step(&shape_ref(s, id)).unwrap().unwrap_or_else(|| panic!("shape {id} has no master"));
    let text = doc.shape(&step.shape).and_then(|master| master.text.clone());
    text.iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|part| match part {
            TextPart::Chars(words) => Some(words.to_string()),
            _ => None,
        })
        .collect()
}

/// A tile draws the first eight sections a shape shows (`edit/scene.rs`) and reads at most 400 rows of each.
#[test]
fn a_sheet_draws_no_more_than_a_tile_reads() {
    for (master, ..) in MASTERS {
        let (s, id) = dropped(master);
        let doc = s.document().unwrap();
        let res = Resolver::new(doc);
        let sheet = SheetRef::Shape(shape_ref(&s, id));
        let keys: Vec<SectionKey> = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
        assert!(!keys.is_empty() && keys.len() <= 8, "{master}: {} sections", keys.len());
        for key in &keys {
            let rows = res.effective_rows(&sheet, key).unwrap().len();
            assert!(rows <= 400, "{master}: section {:?} has {rows} rows", key.ix);
        }
    }
}
