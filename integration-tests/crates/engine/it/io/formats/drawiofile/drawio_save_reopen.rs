//! What a drawing keeps when it is saved as a draw.io file and opened again (and M-UNIT, S-R21 and S-R22):
//! a lock the file has a key for, a text block that is not in its default place, and the units the opened drawing shows its measurements in.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{DrawioSave, text_block_place};
use diacraft_engine::template::system_units;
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
