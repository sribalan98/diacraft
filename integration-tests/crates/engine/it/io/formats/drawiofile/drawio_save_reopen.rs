//! What a drawing keeps when it is saved as a draw.io file and opened again (M-KEEP and M-UNIT, S-R21 and
//! S-R22): a lock the file has a key for, a text block that is not in its default place, a label beside its shape, the title of a lane, the point of a flipped group, what a file says that is not
//! drawn, and the units the opened drawing shows its measurements in.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::{DrawioSave, text_block_place};
use diacraft_engine::template::system_units;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit_foreign::Dir;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reader_classes, reopen, save, style_of};
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ helpers

fn drop_on(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    u32::try_from(run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].as_u64().expect("an id")).unwrap()
}

fn formula(s: &mut Session, id: u32, name: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": name, "formula": formula}));
}

fn number(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let addr = CellAddr::direct(name);
    let found = res.resolve(&sheet, &addr);
    let found = found.and_then(|f| if f.value.cell.is_none() { res.root_standin(&sheet, &addr, &f) } else { Some(f) });
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or_else(|| panic!("no number in {name}"))
}

fn count(saved: &DrawioSave, class: &str) -> u64 {
    saved.written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

fn style(xml: &str, id: u32) -> String {
    style_of(xml, &format!("s{id}"))
}

/// The first shape of the reopened drawing's first page.
fn first_shape(doc: &Document) -> (u32, u32) {
    let page = doc.first_foreground_page().expect("a page");
    (page.id, page.shapes.iter().next().expect("a shape").id)
}

/// The four corners of the room the text is set in, on the page: the text block less its margins, sorted so that two blocks of one place compare whatever corner each starts at.
fn text_room(doc: &Document, page: u32, id: u32) -> Vec<(f64, f64)> {
    let place = text_block_place(doc, page, id).expect("the text block");
    let [c0, c1, _, c3] = place.corners;
    let unit = |a: (f64, f64), b: (f64, f64)| {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let length = x.hypot(y);
        (x / length, y / length)
    };
    let (across, up) = (unit(c0, c1), unit(c0, c3));
    let [left, right, top, bottom] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|name| number(doc, page, id, name));
    let at = |ax: f64, ay: f64| (c0.0 + across.0 * ax + up.0 * ay, c0.1 + across.1 * ax + up.1 * ay);
    let mut out = vec![at(left, bottom), at(place.width - right, bottom), at(place.width - right, place.height - top), at(left, place.height - top)];
    out.sort_by(|a, b| (a.0 * 1000.0).round().total_cmp(&(b.0 * 1000.0).round()).then((a.1 * 1000.0).round().total_cmp(&(b.1 * 1000.0).round())));
    out
}

fn same_room(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 0.005 && (p.1 - q.1).abs() < 0.005)
}

/// A master dropped on page 1 with the text "Label" and margins of 0.02 in.
fn labelled(master: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_on(&mut s, master, 3.0, 5.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Label"}));
    run(&mut s, "text.format", json!({"ids": [id], "margin_left": 1.44, "margin_right": 1.44, "margin_top": 1.44, "margin_bottom": 1.44}));
    (s, id)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ locks

#[test]
fn lock_aspect_is_written_as_aspect_fixed_and_comes_back() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "square", 3.0, 5.0);
    let doc = s.document().expect("a drawing");
    assert_eq!(number(doc, 1, id, "LockAspect"), 1.0, "the fixture holds the lock");
    let (xml, saved) = save(doc);
    assert!(style(&xml, id).contains("aspect=fixed;"), "{}", style(&xml, id));
    assert_eq!(count(&saved, "drawio_write_lock_dropped"), 0, "{:?}", saved.written.notes);
    assert!(!reader_classes(&xml).iter().any(|c| c == "drawio_style_keys_ignored"), "{:?}", reader_classes(&xml));
    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    assert_eq!(number(&back, page, made, "LockAspect"), 1.0);
}

#[test]
fn a_shape_with_every_lock_and_lock_aspect_says_both_keys() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "square", 3.0, 5.0);
    for name in ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"] {
        formula(&mut s, id, name, "1");
    }
    let (xml, saved) = save(s.document().expect("a drawing"));
    let style = style(&xml, id);
    assert!(style.contains("locked=1;") && style.contains("aspect=fixed;"), "{style}");
    assert_eq!(count(&saved, "drawio_write_lock_dropped"), 0, "{:?}", saved.written.notes);
}

#[test]
fn a_connectors_locks_are_written_on_its_edge_and_come_back() {
    let mut s = blank_session();
    let from = drop_on(&mut s, "rectangle", 2.0, 5.0);
    let to = drop_on(&mut s, "rectangle", 6.0, 5.0);
    let made = run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}));
    let id = u32::try_from(made["id"].as_u64().expect("a connector")).unwrap();
    for name in ["LockMoveX", "LockMoveY", "LockRotate", "LockDelete", "LockTextEdit", "LockAspect"] {
        formula(&mut s, id, name, "1");
    }
    let (xml, saved) = save(s.document().expect("a drawing"));
    let style = style(&xml, id);
    for key in ["movable=0;", "rotatable=0;", "deletable=0;", "editable=0;", "aspect=fixed;"] {
        assert!(style.contains(key), "{key}: {style}");
    }
    assert_eq!(count(&saved, "drawio_write_lock_dropped"), 0, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    let page = back.first_foreground_page().expect("a page");
    let edge = page.shapes.iter().next_back().expect("the connector").id;
    for name in ["LockMoveX", "LockMoveY", "LockRotate", "LockDelete", "LockTextEdit", "LockAspect"] {
        assert_eq!(number(&back, page.id, edge, name), 1.0, "{name}");
    }
}

#[test]
fn a_lock_with_no_key_is_still_counted() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "square", 3.0, 5.0);
    formula(&mut s, id, "LockCalcWH", "1");
    let (_, saved) = save(s.document().expect("a drawing"));
    assert_eq!(count(&saved, "drawio_write_lock_dropped"), 1, "{:?}", saved.written.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ text blocks

/// A Basic Ellipse holds its text in a block smaller than its box: the block is written as the label's margins in the box, so the text keeps its place.
#[test]
fn an_ellipses_smaller_text_block_keeps_its_place() {
    let (s, id) = labelled("ellipse");
    let doc = s.document().expect("a drawing");
    let (width, block) = (number(doc, 1, id, "Width"), number(doc, 1, id, "TxtWidth"));
    assert!(block < width - 0.01, "the fixture's block is smaller than its box: {block} of {width}");
    let before = text_room(doc, 1, id);
    let (xml, saved) = save(doc);
    assert_eq!(count(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
    let left: f64 = key_of(&xml, &format!("s{id}"), "spacingLeft").expect("a margin").parse().unwrap();
    let want = (0.02 + (width - block) / 2.0) * 100.0;
    assert!((left - want).abs() < 0.02, "{left} and not {want}: {}", style(&xml, id));
    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    let after = text_room(&back, page, made);
    assert!(same_room(&before, &after), "{before:?} {after:?}");
}

/// A block that was moved, resized, flipped with its shape or turned with it keeps its text where it was.
#[test]
fn a_block_that_was_moved_or_resized_keeps_its_place_whatever_the_shape_is_turned_or_flipped() {
    let writes: [&[(&str, &str)]; 5] = [
        &[("TxtPinX", "Width*0.5+0.3 in")],
        &[("TxtPinY", "Height*0.5-0.2 in"), ("TxtWidth", "Width*0.5"), ("TxtHeight", "Height*0.6")],
        &[("FlipX", "1"), ("TxtPinX", "Width*0.75"), ("TxtPinY", "Height*0.75"), ("TxtWidth", "Width*0.4")],
        &[("FlipY", "1"), ("TxtPinY", "Height*0.25"), ("TxtWidth", "Width*0.6"), ("TxtLocPinX", "TxtWidth*0.25")],
        &[("Angle", "30 deg"), ("TxtPinX", "Width*0.25"), ("TxtWidth", "Width*0.5")],
    ];
    for cells in writes {
        let (mut s, id) = labelled("rectangle");
        for (name, value) in cells {
            formula(&mut s, id, name, value);
        }
        let doc = s.document().expect("a drawing");
        let before = text_room(doc, 1, id);
        let (xml, saved) = save(doc);
        assert_eq!(count(&saved, "drawio_write_text_moved"), 0, "{cells:?}: {:?}", saved.written.notes);
        let back = reopen(&xml);
        let (page, made) = first_shape(&back);
        let after = text_room(&back, page, made);
        assert!(same_room(&before, &after), "{cells:?}: {before:?} {after:?} {}", style(&xml, id));
    }
}

/// A block turned against its shape has no form in the file, and neither has a quarter turn of another size: said as before.
#[test]
fn a_block_turned_against_its_shape_is_still_counted() {
    for cells in [&[("TxtAngle", "30 deg")][..], &[("TxtAngle", "90 deg"), ("TxtWidth", "Height*0.5"), ("TxtHeight", "Width*1")]] {
        let (mut s, id) = labelled("rectangle");
        for (name, value) in cells {
            formula(&mut s, id, name, value);
        }
        let (_, saved) = save(s.document().expect("a drawing"));
        assert_eq!(count(&saved, "drawio_write_text_moved"), 1, "{cells:?}: {:?}", saved.written.notes);
    }
}

/// A shape with no text has nothing to place: its margins alone are written.
#[test]
fn a_shape_with_no_text_writes_its_margins_alone() {
    let mut s = blank_session();
    let id = drop_on(&mut s, "ellipse", 3.0, 5.0);
    run(&mut s, "text.format", json!({"ids": [id], "margin_left": 1.44, "margin_right": 1.44, "margin_top": 1.44, "margin_bottom": 1.44}));
    let (xml, _) = save(s.document().expect("a drawing"));
    assert_eq!(key_of(&xml, &format!("s{id}"), "spacingLeft").as_deref(), Some("2"), "{}", style(&xml, id));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ units

/// The unit a page-sheet cell is shown in.
fn unit_of(s: &Session, page: u32, name: &str) -> String {
    let doc = s.document().expect("a drawing");
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Page(page), &CellAddr::direct(name)).and_then(|f| f.value.cell.map(|c| c.unit.clone()));
    found.flatten().map(|u| u.to_string()).unwrap_or_default()
}

/// A saved .drawio file says its pages' units, so the drawing it opens measures in them whatever the system's region is.
#[test]
fn a_saved_drawio_file_opens_in_the_units_it_was_saved_in() {
    let dir = Dir::new();
    for (units, shown) in [("F_I", "IN"), ("CM", "MM")] {
        let path = dir.path(&format!("{units}.drawio"));
        let mut s = blank_session();
        drop_on(&mut s, "rectangle", 3.0, 5.0);
        run(&mut s, "page.units", json!({ "page": 1, "units": units }));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        let opened: Json = run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(opened["file"]["variant"], "drawio", "{opened}");
        let page = again.document().expect("a drawing").first_foreground_page().expect("a page").id;
        assert_eq!(unit_of(&again, page, "DrawingScale"), units);
        assert_eq!((unit_of(&again, page, "PageWidth"), unit_of(&again, page, "PageHeight")), (shown.to_owned(), shown.to_owned()), "{units}");
        // The rulers and the Ruler & Grid dialog show the page's unit.
        let rulers = run(&mut again, "page.ruler_grid_settings", json!({ "page": page }));
        assert_eq!(rulers["unit"], units, "{rulers}");
    }
}

/// A file of another program says nothing of its units: its paper does, and a size of no family follows the region.
#[test]
fn an_opened_drawio_file_with_no_units_measures_by_its_paper() {
    let dir = Dir::new();
    let metric = system_units() == diacraft_engine::stencil::Units::Metric;
    let region = if metric { "MM" } else { "IN_F" };
    for (width, height, want) in [("850", "1100", "IN_F"), ("1169", "827", "MM"), ("1000", "1000", region)] {
        let path = dir.path(&format!("{width}x{height}.drawio"));
        let model = format!(
            r#"<mxGraphModel page="1" pageWidth="{width}" pageHeight="{height}"><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel>"#
        );
        std::fs::write(&path, format!(r#"<mxfile><diagram id="a" name="A">{model}</diagram></mxfile>"#)).expect("written");
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let page = s.document().expect("a drawing").first_foreground_page().expect("a page").id;
        assert_eq!(unit_of(&s, page, "DrawingScale"), want, "{width} by {height}");
        let rulers = run(&mut s, "page.ruler_grid_settings", json!({ "page": page }));
        assert_eq!(rulers["unit"], want, "{rulers}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what a file says of a label, kept

/// The drawing an opened file of one page gives, its cells `cells` on a page of US Letter.
fn opened(cells: &str) -> Document {
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    reopen(&mxfile(&[page]))
}

/// A vertex `id` of the first layer with `style`, the label `value` and the box (`x`, `y`, `w`, `h`).
fn vertex(id: &str, parent: &str, value: &str, style: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector `id` with `style` and the label `value`, its ends free.
fn connector(id: &str, value: &str, style: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// The shapes of the first page of `doc`, depth first, in drawing order.
fn every_shape(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

/// Saves and opens `doc` three times over, handing each saved file, the drawing it was saved from and the drawing it opens as to `check`.
fn saved_three_times(mut doc: Document, mut check: impl FnMut(u32, &str, &DrawioSave, &Document, &Document)) {
    for round in 1..=3 {
        let (xml, saved) = save(&doc);
        let next = reopen(&xml);
        check(round, &xml, &saved, &doc, &next);
        doc = next;
    }
}

/// The value of the key `key` in the style of the cell of the first shape of `doc`.
fn key_of_first(xml: &str, doc: &Document, key: &str) -> Option<String> {
    key_of(xml, &format!("s{}", first_shape(doc).1), key)
}

#[test]
fn a_label_that_does_not_wrap_beside_its_shape_comes_back_with_its_keys_and_in_its_place() {
    const LABEL: &str = "A label that is far wider than its icon";
    let rows = [
        ("labelPosition=right;align=left;", (40.0, 40.0)),
        ("labelPosition=left;align=right;", (40.0, 40.0)),
        ("labelPosition=right;align=center;", (40.0, 40.0)),
        ("verticalLabelPosition=bottom;verticalAlign=top;align=left;", (40.0, 40.0)),
        ("verticalLabelPosition=bottom;verticalAlign=top;align=right;", (40.0, 40.0)),
        ("labelPosition=right;align=left;flipH=1;", (40.0, 40.0)),
        ("horizontal=0;labelPosition=right;align=left;", (40.0, 20.0)),
    ];
    let mut wrong = Vec::new();
    for (keys, (w, h)) in rows {
        let doc = opened(&vertex("s", "1", LABEL, &format!("shape=ellipse;html=1;verticalAlign=middle;{keys}"), (100.0, 100.0, w, h)));
        let (page, id) = first_shape(&doc);
        let before = text_room(&doc, page, id);
        saved_three_times(doc, |round, xml, saved, from, back| {
            if count(saved, "drawio_write_text_moved") != 0 {
                wrong.push(format!("{keys} round {round}: counted {:?}", saved.written.notes));
            }
            for (key, value) in keys.split_terminator(';').filter_map(|piece| piece.split_once('=')).chain([("whiteSpace", "nowrap")]) {
                let got = key_of_first(xml, from, key);
                if got.as_deref() != Some(value) {
                    wrong.push(format!("{keys} round {round}: {key} is {got:?}, not {value}"));
                }
            }
            let (page, id) = first_shape(back);
            let after = text_room(back, page, id);
            if !same_room(&before, &after) {
                wrong.push(format!("{keys} round {round}: the text is at {after:?}, not {before:?}"));
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_title_of_a_turned_swimlane_comes_back_in_its_header() {
    let mut wrong = Vec::new();
    for direction in ["east", "south", "west", "north"] {
        let style = format!("swimlane;startSize=30;html=1;whiteSpace=wrap;direction={direction};");
        let doc = opened(&vertex("s", "1", "Sales", &style, (100.0, 100.0, 200.0, 120.0)));
        let (page, id) = first_shape(&doc);
        let before = text_room(&doc, page, id);
        saved_three_times(doc, |round, xml, saved, _, back| {
            if count(saved, "drawio_write_text_moved") != 0 {
                wrong.push(format!("{direction} round {round}: counted {:?}", saved.written.notes));
            }
            let (page, id) = first_shape(back);
            let after = text_room(back, page, id);
            if !same_room(&before, &after) {
                wrong.push(format!("{direction} round {round}: the text is at {after:?}, not {before:?}: {xml}"));
            }
        });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_table_keeps_its_title_in_place_and_its_rows_are_written_with_their_name_and_sides() {
    let cells = [
        vertex("t", "1", "Orders", "shape=table;startSize=30;container=1;html=1;whiteSpace=wrap;", (100.0, 100.0, 180.0, 120.0)),
        vertex("r", "t", "", "shape=tableRow;horizontal=0;top=0;left=0;right=0;bottom=1;fillColor=none;html=1;", (0.0, 30.0, 180.0, 30.0)),
        vertex("q", "t", "", "shape=tableRow;horizontal=0;top=0;left=0;right=0;bottom=0;fillColor=none;html=1;", (0.0, 60.0, 180.0, 30.0)),
        vertex("p", "t", "", "shape=tableRow;horizontal=0;top=0;left=0;right=0;bottom=1;strokeColor=none;html=1;", (0.0, 90.0, 180.0, 30.0)),
    ]
    .concat();
    let doc = opened(&cells);
    let (page, table) = first_shape(&doc);
    let before = text_room(&doc, page, table);
    saved_three_times(doc, |round, xml, saved, from, back| {
        let rows: Vec<(String, String)> = every_shape(from)
            .iter()
            .filter_map(|s| {
                let id = format!("s{}", s.id);
                style_of(xml, &id).contains("shape=tableRow").then(|| {
                    let side = |key: &str| key_of(xml, &id, key).unwrap_or_default();
                    (["top", "left", "right"].map(side).concat(), side("bottom"))
                })
            })
            .collect();
        let want = ["1", "0", "1"].map(|bottom| ("000".to_owned(), bottom.to_owned()));
        assert_eq!(rows, want, "round {round}: {xml}");
        assert_eq!(count(saved, "drawio_write_text_moved"), 0, "round {round}");
        let (page, table) = first_shape(back);
        let after = text_room(back, page, table);
        assert!(same_room(&before, &after), "round {round}: the title is at {after:?}, not {before:?}");
    });
}

#[test]
fn the_border_round_a_label_that_is_not_drawn_is_written_again() {
    let cells = [
        vertex("s", "1", "Boxed", "labelBorderColor=#ff0000;", (100.0, 200.0, 100.0, 60.0)),
        connector("e", "Boxed", "labelBorderColor=#ff0000;"),
        vertex("n", "1", "Plain", "labelBorderColor=none;", (100.0, 400.0, 100.0, 60.0)),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, _, from, _| {
        for shape in every_shape(from) {
            let want = (!shape_text(&shape).starts_with("Plain")).then(|| "#ff0000".to_owned());
            assert_eq!(key_of(xml, &format!("s{}", shape.id), "labelBorderColor"), want, "round {round}: shape {}", shape.id);
        }
    });
}

#[test]
fn the_line_feeds_of_an_html_label_are_lines_at_the_open_and_after_each_save() {
    let cells = vertex("s", "1", "&lt;b&gt;one&lt;/b&gt;&#xa;two&#xa;three", "html=1;", (100.0, 100.0, 140.0, 80.0));
    saved_three_times(opened(&cells), |round, xml, _, from, back| {
        for doc in [from, back] {
            assert_eq!(shape_text(&every_shape(doc)[0]), "one\u{2028}two\u{2028}three", "round {round}: {xml}");
        }
    });
}

/// The text of `shape`.
fn shape_text(shape: &Shape) -> String {
    shape.text.as_deref().map_or_else(String::new, |t| {
        t.parts.iter().filter_map(|p| if let TextPart::Chars(chars) = p { Some(chars.to_string()) } else { None }).collect()
    })
}

#[test]
fn a_connector_of_a_shape_that_is_not_drawn_is_written_with_its_name_again() {
    let cells = [
        connector("e", "", "shape=flexArrow;endArrow=classic;fillColor=#ff0000;width=40;endWidth=30;"),
        connector("l", "", "shape=link;").replace("y=\"100\"", "y=\"300\""),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, _, from, _| {
        let shapes = every_shape(from);
        let [flex, link] = [shapes[0].id, shapes[1].id].map(|id| format!("s{id}"));
        for (key, value) in [("shape", "flexArrow"), ("endArrow", "classic"), ("fillColor", "#FF0000"), ("width", "40"), ("endWidth", "30")] {
            assert_eq!(key_of(xml, &flex, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, &flex));
        }
        assert_eq!(key_of(xml, &link, "shape").as_deref(), Some("link"), "round {round}: {}", style_of(xml, &link));
    });
}

#[test]
fn the_opacity_of_a_picture_that_is_not_drawn_is_written_again() {
    const PICTURE: &str =
        "shape=image;html=1;image=data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%2210%22 height=%2210%22%3E%3C/svg%3E;";
    saved_three_times(opened(&vertex("p", "1", "", &format!("{PICTURE}opacity=40;"), (100.0, 100.0, 100.0, 100.0))), |round, xml, _, from, _| {
        assert_eq!(key_of_first(xml, from, "opacity").as_deref(), Some("40"), "round {round}: {xml}");
    });
}

#[test]
fn a_flipped_group_keeps_its_connector_at_the_same_point_through_saves() {
    let cells = [
        vertex("g", "1", "", "ellipse;flipH=1;", (100.0, 100.0, 200.0, 100.0)),
        vertex("c", "g", "", "rounded=0;", (70.0, 35.0, 60.0, 30.0)),
        "<mxCell id=\"e\" style=\"exitX=0;exitY=0.5;exitPerimeter=0;\" edge=\"1\" parent=\"1\" source=\"g\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"600\" y=\"600\" as=\"targetPoint\"/></mxGeometry></mxCell>".to_owned(),
    ]
    .concat();
    let begins = |doc: &Document| {
        let at = every_shape(doc).iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("the connector").id;
        (number(doc, 1, at, "BeginX"), number(doc, 1, at, "BeginY"))
    };
    let doc = opened(&cells);
    let mut places = vec![begins(&doc)];
    saved_three_times(doc, |_, _, _, _, back| places.push(begins(back)));
    let wrong: Vec<&(f64, f64)> = places.iter().filter(|p| (p.0 - 3.0).abs() > 0.005 || (p.1 - 9.5).abs() > 0.005).collect();
    assert!(wrong.is_empty(), "the connector begins at {places:?}, not at the right side of the flipped group");
}

#[test]
fn a_flipped_lane_with_a_child_is_written_as_a_lane_three_times_over() {
    let style = "swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;flipH=1;points=[[1,0.25]];";
    let cells = [
        vertex("s", "1", "Group lane", style, (100.0, 100.0, 300.0, 100.0)),
        vertex("c", "s", "", "rounded=0;", (120.0, 40.0, 60.0, 30.0)),
        "<mxCell id=\"e\" style=\"exitX=1;exitY=0.5;exitPerimeter=0;\" edge=\"1\" parent=\"1\" source=\"s\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"600\" y=\"600\" as=\"targetPoint\"/></mxGeometry></mxCell>".to_owned(),
    ]
    .concat();
    let doc = opened(&cells);
    saved_three_times(doc, |round, xml, saved, from, _| {
        assert_eq!(count(saved, "drawio_write_text_moved"), 0, "round {round}");
        let shapes = every_shape(from);
        let lane = format!("s{}", shapes[0].id);
        for (key, value) in [("horizontal", "0"), ("startSize", "30"), ("flipH", "1")] {
            assert_eq!(key_of(xml, &lane, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, &lane));
        }
        assert!(style_of(xml, &lane).starts_with("swimlane;"), "round {round}: {}", style_of(xml, &lane));
        assert_eq!(key_of(xml, &lane, "points").as_deref(), Some("[[1,0.25],[1,0.5]]"), "round {round}");
        let edge = format!("s{}", shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("the connector").id);
        assert_eq!((key_of(xml, &edge, "exitX"), key_of(xml, &edge, "exitY")), (Some("1".to_owned()), Some("0.5".to_owned())), "round {round}");
    });
}
