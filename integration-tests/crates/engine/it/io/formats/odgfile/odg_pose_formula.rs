//! Through `shape.pin`, which puts a shape's pin at another place of its box and gives the pin cells
//! formulas, with the shape drawing where it did: the `.odg` save carries the formulas, so that the file reads back as the session holds it.
//! And the arcs of `draw:ellipse` and `draw:circle`, whose ratio of axes is a formula of the frame, through a resize out of proportion.

use diacraft_doc::{Document, RowKey, SectionKey, Value};
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{four, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_drawing, read_back};

fn formula(doc: &diacraft_doc::Document, name: &str, cell: &str) -> Option<String> {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap();
    shape.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned))
}

fn value(doc: &diacraft_doc::Document, name: &str, cell: &str) -> Option<f64> {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap();
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number())
}

#[test]
fn a_pin_put_at_another_place_is_saved_with_its_formulas_and_the_file_reads_back_as_the_session_holds_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let id = id_of(s.document().unwrap(), 0, "A");
    let before_x = formula(s.document().unwrap(), "A", "LocPinX");
    let content_before = content_of(&dir.read("a.odg"));
    run(&mut s, "shape.pin", json!({ "ids": [id], "at": { "x": 0.0, "y": 0.0 } }));
    let (held_x, held_y) = (formula(s.document().unwrap(), "A", "LocPinX"), formula(s.document().unwrap(), "A", "LocPinY"));
    assert_ne!(held_x, before_x, "the command gives the pin a formula of its own");
    save(&mut s);
    let bytes = dir.read("a.odg");
    let (doc, _) = read_back(&bytes);
    assert_eq!(formula(&doc, "A", "LocPinX"), held_x, "the pin's formulas are in the file");
    assert_eq!(formula(&doc, "A", "LocPinY"), held_y);
    // The pin's position reads back as the session holds it too, and not as the frame's centre (the pin is the markup's edge plus the place that is carried).
    for cell in ["PinX", "PinY"] {
        let (held, back) = (value(s.document().unwrap(), "A", cell).unwrap(), value(&doc, "A", cell).unwrap());
        assert!((held - back).abs() < 1e-9, "{cell}: the session holds {held}, the file reads {back}");
    }
    // The shape is where it was: the frame in the file is as it was, and the formulas are the extension's.
    let content = content_of(&bytes);
    let frame = |c: &str| -> Vec<String> {
        ["svg:x", "svg:y", "svg:width", "svg:height"]
            .iter()
            .flat_map(|attr| c.split(&format!("{attr}=\"")).skip(1).map(|r| r.split('"').next().unwrap_or_default().to_owned()).collect::<Vec<_>>())
            .collect()
    };
    assert_eq!(frame(&content_before), frame(&content), "the shapes draw where they did");
    assert!(content.contains("diacraft:cells="), "the formulas are carried by the extension: {content}");
}

/// The formula and the value of `cell` in row `ix` of the outline of the shape called `name`.
fn outline_cell(doc: &Document, name: &str, ix: u32, cell: &str) -> (Option<String>, f64) {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap();
    let row = shape.sheet.section(&SectionKey::new("Geometry", Some(0))).and_then(|s| s.row(&RowKey::Ix(ix))).unwrap();
    let found = row.cells.get(cell).unwrap();
    (found.formula.text().map(str::to_owned), found.value.as_ref().and_then(Value::number).unwrap())
}

#[test]
fn an_arc_resized_out_of_proportion_has_the_ratio_of_its_new_frame_and_reads_back_so() {
    // Two quarter arcs on frames of 4 cm by 2 cm, the circle's on the centred square of its frame.
    let arc = |name: &str, tag: &str, x: u32| {
        format!(
            r#"<draw:{tag} draw:name="{name}" svg:x="{x}cm" svg:y="3cm" svg:width="4cm" svg:height="2cm" draw:kind="arc" draw:start-angle="0" draw:end-angle="90"/>"#
        )
    };
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{}{}", arc("E", "ellipse", 2), arc("C", "circle", 8))));
    // Row 2 is the arc: its `D` is its x axis over its y axis.
    let ratio = |doc: &Document, name: &str| outline_cell(doc, name, 2, "D");
    let ends = |doc: &Document, name: &str| {
        [(1, "X"), (1, "Y"), (2, "X"), (2, "Y"), (2, "A"), (2, "B")].map(|(ix, cell)| outline_cell(doc, name, ix, cell).1)
    };
    let is = |found: (Option<String>, f64), formula: &str, value: f64| {
        assert_eq!(found.0.as_deref(), Some(formula));
        assert!((found.1 - value).abs() < 1e-9, "{formula} gives {}, not {value}", found.1);
    };
    let read = s.document().unwrap();
    is(ratio(read, "E"), "1*Width/Height", 2.0);
    is(ratio(read, "C"), "0.5*Width/Height", 1.0);
    let shares = ["E", "C"].map(|name| ends(read, name));
    for name in ["E", "C"] {
        let doc = s.document().unwrap();
        let [x, y, width] = ["PinX", "PinY", "Width"].map(|cell| value(doc, name, cell).unwrap());
        let id = id_of(doc, 0, name);
        run(&mut s, "shape.resize", json!({ "id": id, "x": x - width / 2.0, "y": y - width / 2.0, "width": width, "height": width }));
    }
    let resized = s.document().unwrap();
    is(ratio(resized, "E"), "1*Width/Height", 1.0);
    is(ratio(resized, "C"), "0.5*Width/Height", 0.5);
    assert_eq!(["E", "C"].map(|name| ends(resized, name)), shares, "the ends stay at the same shares of the frame");
    let on_screen = ratio(resized, "E");
    // The file says it again. The ellipse is alone here: an arc on a part of a circle's frame is no `draw:circle`, and a save refuses it.
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&arc("E", "ellipse", 2)));
    let doc = s.document().unwrap();
    let [x, y, width] = ["PinX", "PinY", "Width"].map(|cell| value(doc, "E", cell).unwrap());
    let id = id_of(doc, 0, "E");
    run(&mut s, "shape.resize", json!({ "id": id, "x": x - width / 2.0, "y": y - width / 2.0, "width": width, "height": width }));
    save(&mut s);
    let (again, _) = read_back(&dir.read("a.odg"));
    is(ratio(&again, "E"), "1*Width/Height", on_screen.1);
}
