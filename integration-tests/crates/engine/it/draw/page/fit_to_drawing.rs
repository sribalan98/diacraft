//! Fit to Drawing: `page.fit_to_drawing` gives the page the size of the box round its shapes plus the
//! page's print margins on each side, carries the shapes so that the box sits inside those margins, and turns Auto Size off.
//!
//! The vectors are ours, composed from those rows: a new drawing's page is Letter landscape with Auto Size off and print margins of 0.25 inch,
//! the stock rectangle is 1.5 by 1 inch, given a line 0.01 inch wide (`drop_on`).

use diacraft_doc::{Cell, CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::{connection_points, shape_frame};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::{blank_session, check_session, run, snapshot};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn close(value: &Json, expected: f64) {
    let got = value.as_f64().unwrap_or(f64::NAN);
    assert!(near(got, expected), "{value} is not {expected}");
}

/// The text a cell directly under the page's sheet holds.
fn cell(s: &Session, page: u32, name: &str) -> Option<String> {
    s.document()?.page(page)?.sheet.cell(name)?.value.as_ref().map(|v| v.text().to_owned())
}

/// Sets cells of a sheet the way a file would hold them (one undo step of the session, which the tests then count from).
fn set_cells(s: &mut Session, sheet: &SheetRef, cells: &[(&str, &str)]) {
    s.edit("test: set cells", |doc| {
        for (name, value) in cells {
            doc.write_cell(sheet, &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Automation)
                .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })?;
        }
        Ok(())
    })
    .unwrap();
}

fn margins(s: &mut Session, page: u32, inches: &str) {
    set_cells(
        s,
        &SheetRef::Page(page),
        &[("PageLeftMargin", inches), ("PageRightMargin", inches), ("PageTopMargin", inches), ("PageBottomMargin", inches)],
    );
}

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// A shape's pin on the page, in the page's drawing units.
fn pin(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let f = shape_frame(s.document().unwrap(), page, id).unwrap();
    (f.pin_x, f.pin_y)
}

fn near_pin(got: (f64, f64), want: (f64, f64)) -> bool {
    near(got.0, want.0) && near(got.1, want.1)
}

/// A stock rectangle dropped at (`x`, `y`) with the line of 0.01 inch (0.72 pt) the vectors were composed with: the master's own
/// line is 0.24 pt, so the drop is followed by a format of its weight (an undo step before the fit, which the tests count from).
fn drop_on(s: &mut Session, page: u32, x: f64, y: f64) -> u32 {
    let r = run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": y}));
    let id = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    run(s, "shape.format", json!({"ids": [id], "page": page, "weight": 0.72}));
    id
}

fn fit(s: &mut Session, params: Json) -> Json {
    run(s, "page.fit_to_drawing", params)
}

#[test]
fn fit_v1_the_page_is_the_box_of_its_shapes_and_the_margins_the_shapes_are_carried_and_auto_size_goes_off() {
    // ("given Fit to Drawing, expect Auto Size off"), ("the margin set here is the white space kept around the shapes").
    let mut s = blank_session();
    let a = drop_on(&mut s, 1, 3.0, 4.0);
    let b = drop_on(&mut s, 1, 7.0, 5.0);
    margins(&mut s, 1, "0.25");
    run(&mut s, "page.auto_size", json!({"on": true}));
    let steps = undo_steps(&s);
    let r = fit(&mut s, json!({}));
    // The box: x from 3 - 0.75 - 0.005 to 7 + 0.75 + 0.005, y from 4 - 0.5 - 0.005 to 5 + 0.5 + 0.005 (half of each 0.01 inch line), plus 0.25 on each side.
    close(&r["width"], 5.51 + 0.5);
    close(&r["height"], 2.01 + 0.5);
    assert_eq!(r["fitted"], json!(true));
    assert_eq!(r["auto_size"], json!(false), "Fit to Drawing turns Auto Size off");
    assert_eq!(cell(&s, 1, "DrawingResizeType").as_deref(), Some("2"));
    assert_eq!(cell(&s, 1, "DrawingSizeType").as_deref(), Some("1"), "1, the page hugs its contents");
    // The shapes are carried so that the box's lower left corner is the margins' corner.
    let carried = (0.25 - 2.245, 0.25 - 3.495);
    close(&r["moved"]["x"], carried.0);
    close(&r["moved"]["y"], carried.1);
    assert!(near_pin(pin(&s, 1, a), (3.0 + carried.0, 4.0 + carried.1)), "{:?}", pin(&s, 1, a));
    assert!(near_pin(pin(&s, 1, b), (7.0 + carried.0, 5.0 + carried.1)), "{:?}", pin(&s, 1, b));
    // One undo step, Fit to Drawing, and undo puts the page and the shapes back.
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Fit to Drawing"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((cell(&s, 1, "PageWidth").as_deref(), cell(&s, 1, "PageHeight").as_deref()), (Some("11"), Some("8.5")));
    assert!(near_pin(pin(&s, 1, a), (3.0, 4.0)));
    assert_eq!(run(&mut s, "page.setup", json!({}))["auto_size"], json!(true));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn fit_v2_a_page_with_no_shapes_is_left_as_it_is_and_the_answer_says_so() {
    let mut s = blank_session();
    run(&mut s, "page.auto_size", json!({"on": true}));
    let before = snapshot(&s);
    let r = fit(&mut s, json!({}));
    assert_eq!(r["fitted"], json!(false));
    let says = r["says"].as_str().unwrap_or_default();
    assert!(says.contains("no shapes"), "{says}");
    assert_eq!(r["auto_size"], json!(true), "nothing changed, Auto Size included");
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps, "no undo step");
    assert_eq!(snapshot(&s).revision, before.revision);
}

#[test]
fn fit_v3_guides_and_shapes_on_hidden_layers_are_not_fitted_to() {
    let mut s = blank_session();
    let a = drop_on(&mut s, 1, 3.0, 4.0);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 9.5}));
    let hidden = drop_on(&mut s, 1, 8.0, 1.0);
    run(&mut s, "layer.add", json!({"name": "Notes", "page": 1, "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [hidden], "layers": ["Notes"], "page": 1}));
    let r = fit(&mut s, json!({"page": 1}));
    close(&r["width"], 1.51 + 0.5);
    close(&r["height"], 1.01 + 0.5);
    assert!(near_pin(pin(&s, 1, a), (1.005, 0.755)), "{:?}", pin(&s, 1, a));
    // The hidden shape and the guide are carried with the rest: the drawing does not change in itself.
    assert!(near_pin(pin(&s, 1, hidden), (8.0 - 1.995, 1.0 - 3.245)), "{:?}", pin(&s, 1, hidden));
    let guides = run(&mut s, "guide.list", json!({"page": 1}));
    let at = guides["guides"].as_array().and_then(|g| g.first()).and_then(|g| g["at"].as_f64()).unwrap_or(f64::NAN);
    assert!(near(at, 9.5 - 1.995), "the guide went with the shapes: {guides}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn fit_v4_a_glued_connector_is_carried_with_its_shapes_and_its_route_is_kept() {
    let mut s = blank_session();
    let a = drop_on(&mut s, 1, 2.0, 2.0);
    let b = drop_on(&mut s, 1, 6.0, 5.0);
    let joiner = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap()).unwrap();
    let rows_before = {
        let d = s.document().unwrap();
        d.shape(&d.find_shape(Owner::Page(1), joiner).unwrap()).unwrap().sheet.sections.clone()
    };
    let connects = s.document().unwrap().page(1).unwrap().connects.len();
    fit(&mut s, json!({}));
    let d = s.document().unwrap();
    assert_eq!(d.page(1).unwrap().connects.len(), connects, "the glue is as it was");
    let sheet = d.shape(&d.find_shape(Owner::Page(1), joiner).unwrap()).unwrap().sheet.clone();
    assert_eq!(sheet.sections, rows_before, "the route is the rows it had: nothing is routed again");
    let n = |name: &str| sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
    let at_a = connection_points(d, 1, a);
    assert!(at_a.iter().any(|p| near(p.x, n("BeginX")) && near(p.y, n("BeginY"))), "the begin is at a connection point of a, {at_a:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn fit_v5_the_width_of_a_shapes_line_is_in_the_box() {
    let mut s = blank_session();
    let a = drop_on(&mut s, 1, 3.0, 4.0);
    // 36 points is half an inch: the line reaches a quarter of an inch past the shape's frame on each side.
    run(&mut s, "shape.format", json!({"ids": [a], "weight": 36}));
    let r = fit(&mut s, json!({}));
    close(&r["width"], 2.0 + 0.5);
    close(&r["height"], 1.5 + 0.5);
    assert!(near_pin(pin(&s, 1, a), (1.25, 1.0)), "{:?}", pin(&s, 1, a));
}

#[test]
fn fit_v6_a_page_of_a_drawing_scale_is_fitted_on_paper() {
    let mut s = blank_session();
    // 1 inch on paper stands for 10 inches in the drawing.
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 10}));
    let a = drop_on(&mut s, 1, 3.0, 4.0);
    let f = shape_frame(s.document().unwrap(), 1, a).unwrap();
    margins(&mut s, 1, "0.5");
    let r = fit(&mut s, json!({}));
    // The frame is in drawing units; the line and the margins are on paper.
    close(&r["width"], f.width / 10.0 + 0.01 + 1.0);
    close(&r["height"], f.height / 10.0 + 0.01 + 1.0);
    close(&r["drawing"]["width"], f.width + 0.1 + 10.0);
    assert!(near_pin(pin(&s, 1, a), (f.width / 2.0 + 0.05 + 5.0, f.height / 2.0 + 0.05 + 5.0)), "{:?}", pin(&s, 1, a));
}

#[test]
fn fit_v7_a_page_that_fits_its_drawing_already_is_no_undo_step() {
    let mut s = blank_session();
    drop_on(&mut s, 1, 3.0, 4.0);
    fit(&mut s, json!({}));
    let before = snapshot(&s);
    let r = fit(&mut s, json!({}));
    assert_eq!(r["fitted"], json!(true), "the page fits its drawing");
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
}

#[test]
fn fit_v8_a_page_is_fitted_to_its_own_shapes_and_not_to_its_background_page() {
    let mut s = blank_session();
    let back = u32::try_from(run(&mut s, "page.add", json!({"name": "Back", "background": true}))["id"].as_u64().unwrap()).unwrap();
    let mark = drop_on(&mut s, back, 10.0, 8.0);
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    drop_on(&mut s, 1, 3.0, 4.0);
    let r = fit(&mut s, json!({"page": 1}));
    close(&r["width"], 1.51 + 0.5);
    assert_eq!(pin(&s, back, mark), (10.0, 8.0), "The background page is not touched");
    assert_eq!(cell(&s, back, "PageWidth").as_deref(), Some("11"));
    // A background page is fitted when it is named.
    let r = fit(&mut s, json!({"page": back}));
    close(&r["width"], 1.51 + 0.5);
    assert!(near_pin(pin(&s, back, mark), (1.005, 0.755)));
}

#[test]
fn fit_v9_a_drawing_too_big_for_a_page_is_refused_in_words_and_changes_nothing() {
    let mut s = blank_session();
    drop_on(&mut s, 1, 1.0, 1.0);
    let far = drop_on(&mut s, 1, 3.0, 3.0);
    let at = s.document().unwrap().find_shape(Owner::Page(1), far).unwrap();
    set_cells(&mut s, &SheetRef::Shape(at), &[("PinX", "20000")]);
    let before = snapshot(&s);
    let e = s.execute("page.fit_to_drawing", &json!({})).unwrap_err();
    assert!(e.to_string().contains("10000"), "{e}");
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
}

#[test]
fn fit_v10_a_page_that_is_not_there_is_a_bad_call() {
    let mut s = blank_session();
    let e = s.execute("page.fit_to_drawing", &json!({"page": 99})).unwrap_err();
    assert!(matches!(e, EngineError::BadParams { .. }), "{e:?}");
}

#[test]
fn fit_v11_a_page_whose_size_is_protected_is_refused_in_words() {
    let mut s = blank_session();
    drop_on(&mut s, 1, 3.0, 4.0);
    s.edit("test: guard", |doc| {
        doc.write_cell(
            &SheetRef::Page(1),
            &CellAddr::direct("PageWidth"),
            CellEdit::Cell(Cell::with_formula("GUARD(11)", Some(Value::from_text("11"))).with_unit("IN")),
            WriteOrigin::Automation,
        )
        .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })?;
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let e = s.execute("page.fit_to_drawing", &json!({})).unwrap_err();
    assert!(e.to_string().contains("protected"), "{e}");
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn fit_v12_a_data_graphic_keeps_its_formulas_and_still_follows_its_shape() {
    let mut s = blank_session();
    let host = drop_on(&mut s, 1, 3.0, 5.0);
    let applied = run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [host]}));
    let graphic = u32::try_from(applied["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
    let formula = |s: &Session, graphic: u32, name: &str| -> Option<String> {
        let d = s.document()?;
        let at = d.find_shape(Owner::Page(1), graphic)?;
        d.shape(&at)?.sheet.cell(name)?.formula.text().map(str::to_owned)
    };
    let before_x = formula(&s, graphic, "PinX");
    let before_y = formula(&s, graphic, "PinY");
    for (name, text) in [("PinX", &before_x), ("PinY", &before_y)] {
        let text = text.as_deref().unwrap_or_else(|| panic!("the graphic's {name} has no formula"));
        assert!(text.contains(&format!("Sheet.{host}!")), "the graphic's {name} reads its shape: {text}");
    }
    let gap = |s: &Session, graphic: u32| -> f64 {
        let d = s.document().unwrap();
        let host_frame = shape_frame(d, 1, host).unwrap();
        let graphic_frame = shape_frame(d, 1, graphic).unwrap();
        host_frame.pin_y - host_frame.height * 0.5 - (graphic_frame.pin_y + graphic_frame.height * 0.5)
    };
    let before_gap = gap(&s, graphic);
    let host_before = pin(&s, 1, host);
    let r = fit(&mut s, json!({}));
    assert_eq!(r["fitted"], json!(true));
    assert!(!near_pin(pin(&s, 1, host), host_before), "the fit shifted the contents");
    assert_eq!(formula(&s, graphic, "PinX"), before_x, "the graphic's PinX keeps its formula");
    assert_eq!(formula(&s, graphic, "PinY"), before_y, "the graphic's PinY keeps its formula");
    let d = s.document().unwrap();
    let host_after = shape_frame(d, 1, host).unwrap();
    let graphic_after = shape_frame(d, 1, graphic).unwrap();
    assert!(near(graphic_after.pin_x, host_after.pin_x), "the graphic stands under its shape: {graphic_after:?} {host_after:?}");
    assert!(gap(&s, graphic) > 0.0 && near(gap(&s, graphic), before_gap), "the graphic stands below its shape at its new place");
    let moved_from = pin(&s, 1, host);
    run(&mut s, "shape.move", json!({"ids": [host], "dx": 1.0, "dy": -0.5}));
    assert!(near_pin(pin(&s, 1, host), (moved_from.0 + 1.0, moved_from.1 - 0.5)), "the shape moved by hand");
    let d = s.document().unwrap();
    let host_moved = shape_frame(d, 1, host).unwrap();
    let graphic_moved = shape_frame(d, 1, graphic).unwrap();
    assert!(near(graphic_moved.pin_x, host_moved.pin_x), "the graphic follows its shape: {graphic_moved:?} {host_moved:?}");
    assert!(near(graphic_moved.pin_y - host_moved.pin_y, graphic_after.pin_y - host_after.pin_y), "the graphic keeps its place below the shape");
    assert_eq!(check_session(&s), Ok(()));
}
