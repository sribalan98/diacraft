//! A page written as an Excalidraw scene (its vectors): what each shape becomes. The drawings are built in code, or opened from
//! a scene built in code; each scene is read back with DiaCraft's own reader. The vectors of what is one element's own (its numbers, its order key, a picture's carrier) are with the writer, in
//! `crates/scenejson`; the commands are in `excalidraw_save.rs`.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Connect, Connects, Document, ForeignData, Media, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::draw::{SceneRequest, make_scene};
use diacraft_engine::drawiofile::Written;
use diacraft_scenejson::{Limits, Read};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::io::formats::drawiofile::drawio_save_shapes::{box_geometry, boxed, ellipse, flag, geometry_at, letter, lines, one_page, rect, sized};
use crate::support::native_common::PINNED;

// ------------------------------------------------------------------------------------------------------------------------------------------------ the scene and the readers

pub(crate) struct Saved {
    pub bytes: Vec<u8>,
    pub scene: Value,
    pub written: Written,
    pub back: Read,
}

impl Saved {
    pub fn elements(&self) -> &[Value] {
        self.scene["elements"].as_array().unwrap()
    }
    /// The element at `n`, which is of the kind `kind`.
    pub fn at(&self, n: usize, kind: &str) -> &Value {
        let element = self.elements().get(n).unwrap_or_else(|| panic!("no element {n} in {}", self.scene));
        assert_eq!(element["type"], kind, "{element}");
        element
    }
    pub fn count(&self, class: &str) -> u64 {
        self.written.notes.iter().find(|note| note.class == class).map_or(0, |note| note.count)
    }
    pub fn classes(&self) -> Vec<(&str, u64)> {
        self.written.notes.iter().map(|note| (note.class.as_str(), note.count)).collect()
    }
    /// The classes of what the reader says of the file.
    pub fn read_classes(&self) -> Vec<&str> {
        self.back.report.notes.keys().map(String::as_str).collect()
    }
}

/// Page `page` of `doc` as a scene, and the scene read back.
pub(crate) fn saved_page(doc: &Document, page: u32) -> Saved {
    diacraft_engine::measure::use_bundled_fonts();
    let mut renderer = diacraft_render::Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    let limits = Limits::default();
    let request = SceneRequest { page, only: None, limits: &limits, now: PINNED * 1000 };
    let made = make_scene(doc, &mut renderer, &request).unwrap_or_else(|e| panic!("{}", e.message));
    let bytes = made.scene.file(made.paper).expect("the scene is written");
    let back = diacraft_scenejson::read(&bytes, &limits).unwrap_or_else(|e| panic!("{e}"));
    Saved { scene: serde_json::from_slice(&bytes).unwrap(), bytes, written: made.written, back }
}

pub(crate) fn saved(doc: &Document) -> Saved {
    saved_page(doc, 1)
}

/// The number a cell of shape `id` of `doc`'s first page holds.
fn number(doc: &Document, id: u32, name: &str) -> f64 {
    addr_number(doc, id, &CellAddr::direct(name))
}

fn addr_number(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), addr).expect("the cell");
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

fn near(a: &Value, b: f64) -> bool {
    a.as_f64().is_some_and(|a| (a - b).abs() < 1e-6)
}

/// Asserts that the numbers of `element` named are those given.
#[track_caller]
fn assert_place(element: &Value, want: [f64; 4]) {
    for (name, want) in ["x", "y", "width", "height"].iter().zip(want) {
        assert!(near(&element[*name], want), "{name} is {} and not {want}: {element}", element[*name]);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// A point of a page 11 in high given in scene pixels.
fn inch(x: f64, y: f64) -> (f64, f64) {
    (x / 96.0, 11.0 - y / 96.0)
}

/// A rectangle whose box is (`x`, `y`, `w`, `h`) px on a letter page, with a line 1.5 pt wide.
fn rect_px(id: u32, x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    let (cx, cy) = inch(x + w / 2.0, y + h / 2.0);
    rect(id, cx, cy, w / 96.0, h / 96.0).cell("LineWeight", &(1.5 / 72.0).to_string())
}

/// A line from `from` to `to`, px on a letter page.
fn line_px(id: u32, from: (f64, f64), to: (f64, f64)) -> ShapeBuilder {
    let ((bx, by), (ex, ey)) = (inch(from.0, from.1), inch(to.0, to.1));
    let length = (ex - bx).hypot(ey - by);
    let shape = ShapeBuilder::new(id);
    let cells = [
        ("BeginX", bx),
        ("BeginY", by),
        ("EndX", ex),
        ("EndY", ey),
        ("PinX", bx),
        ("PinY", by),
        ("Width", length),
        ("Height", 0.0),
        ("LocPinX", 0.0),
        ("LocPinY", 0.0),
        ("Angle", (ey - by).atan2(ex - bx)),
        ("LinePattern", 1.0),
        ("LineWeight", 1.5 / 72.0),
    ];
    let shape = cells.iter().fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string())).cell("LineColor", "#000000");
    flag(lines(shape, 0, &[(0.0, 0.0), (length, 0.0)]), 0, "NoFill")
}

/// The glue of an end of `from` to the shape `to`: to its connection point `point`, or to the whole of it.
fn glue(from: u32, begin: bool, to: u32, point: Option<u32>) -> Connect {
    Connect {
        from_sheet: from,
        from_cell: Some(if begin { "BeginX" } else { "EndX" }.into()),
        from_part: Some(if begin { 9 } else { 12 }),
        to_sheet: to,
        to_cell: Some(point.map_or_else(|| "PinX".to_owned(), |n| format!("Connections.X{}", n + 1)).into()),
        to_part: Some(point.map_or(3, |n| 100 + n)),
        ..Connect::default()
    }
}

fn glued(mut doc: Document, connects: Vec<Connect>) -> Document {
    let last = doc.pages.len() - 1;
    Arc::make_mut(doc.pages.get_mut(last).unwrap()).connects = Connects::from_vec(connects);
    doc
}

fn font(shape: ShapeBuilder, face: &str, points: f64) -> ShapeBuilder {
    shape.row_cell("Character", None, RowKey::Ix(0), "Font", face).row_cell("Character", None, RowKey::Ix(0), "Size", &(points / 72.0).to_string())
}

fn user(shape: ShapeBuilder, name: &str, value: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name(name), "Value", value)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the vectors

#[test]
fn an_empty_page_is_an_empty_scene() {
    let saved = saved(&one_page(letter()));
    let want = "{\n  \"type\": \"excalidraw\",\n  \"version\": 2,\n  \"source\": \"https://diacraft.dev\",\n  \"elements\": [],\n  \"appState\": {\n    \"viewBackgroundColor\": \"#ffffff\"\n  },\n  \"files\": {}\n}";
    assert_eq!(std::str::from_utf8(&saved.bytes).unwrap().trim_end(), want);
    assert!(saved.read_classes().is_empty() && saved.classes().is_empty());
}

fn wv2_rect() -> ShapeBuilder {
    rect(1, 2.0, 3.0, 2.0, 1.0).cell("FillForegnd", "#A5D8FF").cell("LineWeight", &(1.5 / 72.0).to_string())
}

#[test]
fn a_rectangle_is_one_element_at_its_place_and_turn() {
    let page = |shape: ShapeBuilder| one_page(sized(PageBuilder::new(), 4.0, 4.0).shape(shape));
    let level = saved(&page(wv2_rect()));
    assert_eq!(level.elements().len(), 1);
    let element = level.at(0, "rectangle");
    assert_place(element, [96.0, 48.0, 192.0, 96.0]);
    for (name, want) in [
        ("angle", json!(0)),
        ("strokeColor", json!("#000000")),
        ("backgroundColor", json!("#a5d8ff")),
        ("strokeWidth", json!(2)),
        ("strokeStyle", json!("solid")),
        ("fillStyle", json!("solid")),
        ("roughness", json!(0)),
        ("opacity", json!(100)),
        ("roundness", Value::Null),
        ("boundElements", json!([])),
        ("frameId", Value::Null),
        ("link", Value::Null),
        ("locked", json!(false)),
        ("isDeleted", json!(false)),
        ("created", Value::Null),
        ("updated", json!(PINNED * 1000)),
    ] {
        let same = element[name] == want || want.as_f64().is_some_and(|n| near(&element[name], n));
        assert!(same, "{name} is {} and not {want}", element[name]);
    }
    assert!(level.classes().is_empty(), "{:?}", level.classes());
    assert!(level.read_classes().is_empty(), "{:?}", level.read_classes());
    let back = &level.back.doc;
    let id = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    for (name, want) in [("Width", 2.0), ("Height", 1.0), ("LineWeight", 1.5 / 72.0)] {
        assert!((number(back, id, name) - want).abs() < 1e-9, "{name}");
    }

    let turned = saved(&page(wv2_rect().cell("Angle", &std::f64::consts::FRAC_PI_6.to_string())));
    let element = turned.at(0, "rectangle");
    assert_place(element, [96.0, 48.0, 192.0, 96.0]);
    assert!((element["angle"].as_f64().unwrap() - 11.0 * std::f64::consts::FRAC_PI_6).abs() < 1e-9, "{element}");
    let back = &turned.back.doc;
    let id = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    let turn = number(back, id, "Angle").rem_euclid(std::f64::consts::TAU);
    assert!((turn - std::f64::consts::FRAC_PI_6).abs() < 1e-9, "{turn}");
}

/// One inch of paper is 96 px whatever the page's scale, and a flip of a box is not written.
#[test]
fn a_scaled_page_is_written_at_its_paper_size() {
    let shape = wv2_rect().cell("PinX", "20").cell("PinY", "30").cell("Width", "20").cell("Height", "10").cell("LocPinX", "10").cell("LocPinY", "5");
    let shape = lines(shape.cell("FlipX", "1"), 0, &[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0), (0.0, 0.0)]);
    let page = sized(PageBuilder::new(), 40.0, 40.0).cell("DrawingScale", "10").shape(shape);
    let saved = saved(&one_page(page));
    let element = saved.at(0, "rectangle");
    assert_place(element, [96.0, 48.0, 192.0, 96.0]);
    assert!(near(&element["strokeWidth"], 2.0) && near(&element["angle"], 0.0), "{element}");
}

#[test]
fn rounded_corners_are_kept_where_they_are_drawn_so() {
    let page = |radius: f64| one_page(letter().shape(rect_px(1, 0.0, 0.0, 400.0, 300.0).cell("Rounding", &(radius / 96.0).to_string())));
    let small = saved(&page(10.0));
    assert_eq!(small.at(0, "rectangle")["roundness"], json!({"type": 3, "value": 10}));
    assert!(small.classes().is_empty());
    let large = saved(&page(100.0));
    assert_eq!(large.at(0, "rectangle")["roundness"], json!({"type": 3, "value": 100}));
    assert_eq!(large.classes(), [("excalidraw_write_corner_approximated", 1)]);
    let back = &large.back.doc;
    let id = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    assert!((number(back, id, "Rounding") - 75.0 / 96.0).abs() < 1e-9);
}

/// From the cells of a shape: the line, the fill and their transparencies.
#[test]
fn one_transparency_is_the_elements_opacity_and_two_are_the_colours_own() {
    let of = |line: &str, fill: &str, pattern: &str| {
        let shape = rect_px(1, 0.0, 0.0, 100.0, 50.0).cell("LineColor", "#FF0000").cell("FillForegnd", "#00FF00");
        let shape = shape.cell("LineColorTrans", line).cell("FillForegndTrans", fill).cell("LinePattern", pattern);
        let element = saved(&one_page(letter().shape(shape))).at(0, "rectangle").clone();
        (element["strokeColor"].clone(), element["backgroundColor"].clone(), element["opacity"].as_f64().unwrap())
    };
    assert_eq!(of("0.4", "0.4", "1"), (json!("#ff0000"), json!("#00ff00"), 60.0));
    assert_eq!(of("0.4", "0", "1"), (json!("#ff000099"), json!("#00ff00"), 100.0));
    assert_eq!(of("0", "0.4", "0"), (json!("transparent"), json!("#00ff00"), 60.0));
}

#[test]
fn line_patterns_are_dashed_or_dotted() {
    let of = |pattern: u32, px: f64| {
        let shape = rect_px(1, 0.0, 0.0, 100.0, 50.0).cell("LinePattern", &pattern.to_string()).cell("LineWeight", &(px / 96.0).to_string());
        let saved = saved(&one_page(letter().shape(shape)));
        let element = saved.at(0, "rectangle");
        (
            element["strokeStyle"].as_str().unwrap().to_owned(),
            element["strokeWidth"].as_f64().unwrap(),
            saved.count("excalidraw_write_line_pattern_approximated"),
        )
    };
    assert_eq!(of(2, 2.0), ("dashed".to_owned(), 1.5, 0));
    assert_eq!(of(4, 2.0), ("dashed".to_owned(), 1.5, 1));
    assert_eq!(of(3, 1.0), ("dotted".to_owned(), 0.5, 0));
    assert_eq!(of(1, 0.0), ("solid".to_owned(), 1.0, 0));
}

#[test]
fn a_connector_is_an_arrow_for_its_ends_and_a_line_without_any() {
    let shape = line_px(1, (0.0, 0.0), (200.0, 100.0)).cell("BeginArrow", "27").cell("EndArrow", "13");
    let arrow = saved(&one_page(letter().shape(shape)));
    let element = arrow.at(0, "arrow");
    assert_eq!((&element["startArrowhead"], &element["endArrowhead"]), (&json!("cardinality_many"), &json!("triangle")));
    assert_eq!(arrow.classes(), [("excalidraw_write_line_end_approximated", 1)]);
    assert_place(element, [0.0, 0.0, 200.0, 100.0]);
    assert_eq!((&element["elbowed"], &element["roundness"], &element["angle"].as_f64()), (&json!(false), &Value::Null, &Some(0.0)));
    let points = element["points"].as_array().unwrap();
    assert_eq!(points.len(), 2);
    assert!(near(&points[0][0], 0.0) && near(&points[1][0], 200.0) && near(&points[1][1], 100.0), "{element}");
    let back = &arrow.back.doc;
    let id = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    assert_eq!((number(back, id, "BeginArrow"), number(back, id, "EndArrow")), (27.0, 4.0));

    let plain = saved(&one_page(letter().shape(line_px(1, (0.0, 0.0), (200.0, 0.0)))));
    let element = plain.at(0, "line").as_object().unwrap();
    assert!(element["startArrowhead"].is_null() && element["endArrowhead"].is_null());
    assert!(plain.classes().is_empty());
}

#[test]
fn a_glued_end_is_bound_at_its_share_of_the_box_before_its_turn() {
    let r = rect_px(1, 0.0, 0.0, 192.0, 96.0);
    let doc = one_page(letter().shape(r).shape(line_px(2, (300.0, 48.0), (192.0, 48.0))));
    let whole = saved(&glued(doc, vec![glue(2, false, 1, None)]));
    let (r, arrow) = (whole.at(0, "rectangle"), whole.at(1, "arrow"));
    assert!(arrow["startBinding"].is_null());
    let want = json!({"elementId": r["id"], "mode": "orbit", "fixedPoint": [1.0, 0.5001], "focus": 0.0, "gap": 6.0});
    assert_eq!(floats(&arrow["endBinding"]), floats(&want));
    assert_eq!(r["boundElements"], json!([{"id": arrow["id"], "type": "arrow"}]));
    let back = whole.back.doc.first_foreground_page().unwrap();
    assert_eq!(back.connects.iter().map(|c| c.from_cell.as_deref()).collect::<Vec<_>>(), [Some("EndX")], "one end is glued, the end");

    // Turned a quarter clockwise, its right middle is under its own middle.
    let turned = rect_px(1, 0.0, 0.0, 192.0, 96.0).cell("Angle", &(-std::f64::consts::FRAC_PI_2).to_string());
    let turned = turned.row_cell("Connection", None, RowKey::Ix(0), "X", "2").row_cell("Connection", None, RowKey::Ix(0), "Y", "0.5");
    let doc = one_page(letter().shape(turned).shape(line_px(2, (96.0, 400.0), (96.0, 144.0))));
    let point = saved(&glued(doc, vec![glue(2, false, 1, Some(0))]));
    assert!((point.at(0, "rectangle")["angle"].as_f64().unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    let binding = &point.at(1, "arrow")["endBinding"];
    assert_eq!((&binding["mode"], floats(&binding["fixedPoint"])), (&json!("inside"), floats(&json!([1, 0.5001]))));
}

/// `value` with every number as one with a fraction, so that 1 and 1.0 are the same.
fn floats(value: &Value) -> Value {
    match value {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(items) => Value::Array(items.iter().map(floats).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(k, v)| (k.clone(), floats(v))).collect()),
        other => other.clone(),
    }
}

#[test]
fn the_text_of_a_box_is_bound_to_it() {
    let shape = font(rect_px(1, 0.0, 0.0, 200.0, 100.0), "Excalifont", 15.0).text("Hi");
    let saved = saved(&one_page(letter().shape(shape)));
    assert_eq!(saved.elements().len(), 2);
    let (r, text) = (saved.at(0, "rectangle"), saved.at(1, "text"));
    assert_eq!(r["boundElements"], json!([{"id": text["id"], "type": "text"}]));
    for (name, want) in [
        ("containerId", r["id"].clone()),
        ("textAlign", json!("center")),
        ("verticalAlign", json!("middle")),
        ("autoResize", json!(false)),
        ("text", json!("Hi")),
        ("originalText", json!("Hi")),
        ("strokeColor", json!("#000000")),
        ("backgroundColor", json!("transparent")),
    ] {
        assert_eq!(text[name], want, "{name}");
    }
    let width = text["width"].as_f64().unwrap();
    assert!((10.0..40.0).contains(&width), "{width}");
    for (name, want) in [("fontSize", 20.0), ("fontFamily", 5.0), ("lineHeight", 1.25), ("height", 25.0), ("y", 37.5), ("angle", 0.0)] {
        assert!(near(&text[name], want), "{name} is {} and not {want}", text[name]);
    }
    assert!((text["x"].as_f64().unwrap() - (100.0 - width / 2.0)).abs() < 1e-5, "{text}");
    assert!(saved.classes().is_empty(), "{:?}", saved.classes());
    // The label follows its rectangle by formula.
    let back = saved.back.doc.first_foreground_page().unwrap();
    let (owner, label) = (back.shapes.iter().next().unwrap(), back.shapes.iter().nth(1).unwrap());
    let formula = label.sheet.cell("PinX").and_then(|cell| cell.formula.text()).unwrap();
    assert!(formula.contains(&format!("Sheet.{}!", owner.id)), "{formula}");
}

/// A text block that is in the middle of its shape, level with it and smaller, is the shape's own (DiaCraft's circle and its decision have such a block); one that stands elsewhere is not.
#[test]
fn a_text_block_in_the_middle_of_a_box_is_bound_and_another_is_free_in_a_group() {
    let page = |shape: ShapeBuilder| saved(&one_page(letter().shape(shape)));
    let block = |shape: ShapeBuilder, x: f64, y: f64, w: f64, h: f64| {
        let cells = [("TxtPinX", x), ("TxtPinY", y), ("TxtWidth", w), ("TxtHeight", h), ("TxtLocPinX", w / 2.0), ("TxtLocPinY", h / 2.0)];
        cells.iter().fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string()))
    };
    let (cx, cy) = inch(96.0, 48.0);
    let round = || font(ellipse(1, cx, cy, 2.0, 1.0), "Excalifont", 12.0).text("Round");
    let inner = page(block(round(), 1.0, 0.5, 1.75, 0.875));
    assert_eq!(inner.at(1, "text")["containerId"], inner.at(0, "ellipse")["id"]);
    assert_eq!(inner.at(0, "ellipse")["groupIds"], json!([]));

    let below = page(block(round(), 1.0, -0.2, 2.0, 0.3));
    let (round_element, text) = (below.at(0, "ellipse"), below.at(1, "text"));
    assert!(text["containerId"].is_null() && round_element["boundElements"] == json!([]));
    assert_eq!(text["autoResize"], json!(true));
    assert_eq!(text["groupIds"].as_array().unwrap().len(), 1);
    assert_eq!(text["groupIds"], round_element["groupIds"], "the two stay together");
    let middle = text["y"].as_f64().unwrap() + text["height"].as_f64().unwrap() / 2.0;
    assert!((middle - (96.0 + 0.2 * 96.0)).abs() < 1.0, "{text}");

    let turned = page(block(round(), 1.0, 0.5, 1.0, 0.5).cell("TxtAngle", "1.5707963267948966"));
    let text = turned.at(1, "text");
    assert!(text["containerId"].is_null());
    assert!((text["angle"].as_f64().unwrap() - 1.5 * std::f64::consts::PI).abs() < 1e-6, "a quarter turn the other way: {text}");
}

#[test]
fn faces_the_editor_has_not_are_counted_by_name() {
    let of = |id: u32, face: &str, y: f64| font(rect_px(id, 0.0, y, 200.0, 40.0), face, 12.0).text("words");
    let bold = of(3, "Calibri", 200.0).row_cell("Character", None, RowKey::Ix(0), "Style", "1");
    let saved = saved(&one_page(letter().shape(of(1, "Comic Shanns", 0.0)).shape(of(2, "Calibri", 100.0)).shape(bold)));
    let families: Vec<f64> = saved.elements().iter().filter(|e| e["type"] == "text").map(|e| e["fontFamily"].as_f64().unwrap()).collect();
    assert_eq!(families, [8.0, 9.0, 9.0]);
    assert_eq!(saved.classes(), [("excalidraw_write_font_substituted", 2), ("excalidraw_write_text_format_dropped", 1)]);
    let cases = &saved.written.notes.iter().find(|n| n.class == "excalidraw_write_font_substituted").unwrap().cases;
    assert_eq!(cases, &["Calibri"]);
}

/// The lines as they are laid out, the text with its own breaks, capitals as they are drawn and a fixed spacing.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's text lines are a small count, exact in f64")]
fn a_text_is_written_as_it_is_laid_out() {
    let shape = font(rect_px(1, 0.0, 0.0, 120.0, 200.0), "Liberation Sans", 12.0).text("one two three four five\nsix");
    let shape = shape.row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", "-1.5").row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", "0");
    let shape = shape.row_cell("Character", None, RowKey::Ix(0), "Case", "1");
    let saved = saved(&one_page(letter().shape(shape)));
    let text = saved.at(1, "text");
    assert_eq!(text["originalText"], json!("ONE TWO THREE FOUR FIVE\nSIX"));
    let lines: Vec<&str> = text["text"].as_str().unwrap().split('\n').collect();
    assert!(lines.len() > 2 && lines.iter().all(|line| line.trim() == *line), "{lines:?}");
    assert_eq!(lines.join(" "), "ONE TWO THREE FOUR FIVE SIX");
    assert!(near(&text["lineHeight"], 1.5) && near(&text["height"], lines.len() as f64 * 16.0 * 1.5), "{text}");
    assert_eq!(text["textAlign"], json!("left"));
    assert!(saved.classes().is_empty(), "{:?}", saved.classes());
}

/// A text in a face the file names Liberation Sans in its place is as wide as it is in that face, so that the drawing it opens as breaks its lines where DiaCraft broke them.
#[test]
fn a_text_in_a_face_put_in_the_place_of_its_own_keeps_its_lines() {
    for face in ["Calibri", "Carlito", "Georgia"] {
        let shape = font(rect_px(1, 0.0, 0.0, 300.0, 100.0), face, 12.0).text("Plan the trip");
        let first = saved(&one_page(letter().shape(shape)));
        let written = first.at(1, "text");
        assert_eq!((&written["text"], &written["fontFamily"]), (&json!("Plan the trip"), &json!(9)), "{face}");
        let opened = again(&first.back.doc);
        assert_eq!(
            opened.at(1, "text")["text"],
            written["text"],
            "{face}: the drawing it opens as breaks no line:\n{written}\n{}",
            opened.at(1, "text")
        );
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's 64 elements are exact in f64")]
fn elements_rise_in_the_order_of_the_page_and_a_page_is_written_the_same_twice() {
    let page = (0..64).fold(letter(), |page, n| page.shape(rect_px(n + 1, f64::from(n) * 10.0, 0.0, 8.0, 8.0)));
    let doc = one_page(page);
    let first = saved(&doc);
    let index: Vec<&str> = first.elements().iter().map(|e| e["index"].as_str().unwrap()).collect();
    assert_eq!((index[0], index[9], index[10], index[36], index[61], index[62], index[63]), ("a0", "a9", "aA", "aa", "az", "b00", "b01"));
    assert!(index.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(first.elements().iter().enumerate().all(|(n, e)| near(&e["x"], n as f64 * 10.0)));
    let mut ids: Vec<&str> = first.elements().iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert!(ids.iter().all(|id| id.len() == 21 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')), "{ids:?}");
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 64);
    for element in first.elements() {
        assert!((1..=2_147_483_647).contains(&element["seed"].as_u64().unwrap()));
        assert!(element["versionNonce"].as_u64().unwrap() <= 2_147_483_647);
        assert_eq!((&element["version"], &element["created"]), (&json!(1), &Value::Null));
    }
    assert_eq!(saved(&doc).bytes, first.bytes);
}

fn opened(elements: &Value) -> Document {
    let file = serde_json::to_vec(&json!({"type": "excalidraw", "version": 2, "elements": elements})).unwrap();
    diacraft_scenejson::read(&file, &Limits::default()).unwrap().doc
}

/// Page `id` of an opened scene written again.
fn again(doc: &Document) -> Saved {
    saved_page(doc, doc.first_foreground_page().unwrap().id)
}

#[test]
fn an_opened_element_keeps_its_id_and_its_seed_alone() {
    let mut doc = opened(&json!([{"id": "A", "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 50, "seed": 7, "version": 4,
        "created": 1_700_000_000_000_i64, "roughness": 2, "fillStyle": "hachure", "backgroundColor": "#ffc9c9"}]));
    let first = again(&doc);
    assert_eq!(first.elements().len(), 1);
    let element = first.at(0, "rectangle");
    assert_eq!((&element["id"], &element["seed"], &element["version"], &element["created"]), (&json!("A"), &json!(7), &json!(1), &Value::Null));
    assert_eq!((&element["roughness"], &element["fillStyle"]), (&json!(0), &json!("solid")));
    assert_eq!(element["backgroundColor"], json!("#ffc9c9"));
    assert!(first.read_classes().is_empty(), "no sketch: {:?}", first.read_classes());
    assert_eq!(again(&first.back.doc).at(0, "rectangle")["id"], json!("A"));

    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shape = diacraft_doc::Shape::clone(page.shapes.iter().next().unwrap());
    let none = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0"));
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("FillPattern"), none).unwrap();
    page.shapes = std::iter::once(Arc::new(shape)).collect();
    let element = again(&doc).at(0, "rectangle").clone();
    assert_eq!((&element["id"], &element["seed"], &element["backgroundColor"]), (&json!("A"), &json!(7), &json!("transparent")));
}

#[test]
fn kept_values_no_editor_wrote_are_passed_over() {
    let shape = |id: u32| rect_px(id, f64::from(id) * 50.0, 0.0, 40.0, 40.0);
    let page = letter()
        .shape(user(shape(1), "excalidraw_id", &"x".repeat(300)))
        .shape(user(user(shape(2), "excalidraw_id", "dup"), "excalidraw_seed", "0"))
        .shape(user(user(shape(3), "excalidraw_id", "dup"), "excalidraw_seed", "2147483648"))
        .shape(user(user(shape(4), "excalidraw_seed", "x"), "excalidraw_version", "9"))
        .shape(user(user(shape(5), "excalidraw_seed", "1"), "excalidraw_values", "{\"roughness\":2}"))
        .shape(user(shape(6), "excalidraw_seed", "2147483647"));
    let saved = saved(&one_page(page));
    let id = |n: usize| saved.at(n, "rectangle")["id"].as_str().unwrap().to_owned();
    assert_eq!((id(0).len(), id(1).as_str(), id(2).len()), (21, "dup", 21));
    let seeds: Vec<u64> = saved.elements().iter().map(|e| e["seed"].as_u64().unwrap()).collect();
    assert!(seeds.iter().all(|seed| (1..=2_147_483_647).contains(seed)), "{seeds:?}");
    assert_eq!((seeds[4], seeds[5]), (1, 2_147_483_647));
    assert!(saved.elements().iter().all(|e| e["version"] == json!(1) && e["roughness"] == json!(0)));
    assert!(saved.classes().is_empty() && saved.read_classes().is_empty(), "{:?} {:?}", saved.classes(), saved.read_classes());

    // A shape drawn behind one that holds the very id its own series starts with.
    let first = id_of_new(1);
    let held = saved_pair(&first);
    assert_eq!(held.1, first, "the holder keeps it");
    assert!(held.0 != first && held.0.len() == 21, "{}", held.0);
}

fn id_of_new(id: u32) -> String {
    saved(&one_page(letter().shape(rect_px(id, 0.0, 0.0, 40.0, 40.0)))).at(0, "rectangle")["id"].as_str().unwrap().to_owned()
}

/// The ids of a new shape 1 and of the shape in front of it that keeps `kept`.
fn saved_pair(kept: &str) -> (String, String) {
    let page = letter().shape(rect_px(1, 0.0, 0.0, 40.0, 40.0)).shape(user(rect_px(2, 50.0, 0.0, 40.0, 40.0), "excalidraw_id", kept));
    let saved = saved(&one_page(page));
    let id = |n: usize| saved.at(n, "rectangle")["id"].as_str().unwrap().to_owned();
    (id(0), id(1))
}

/// And the words of for what is always said.
#[test]
fn the_pages_left_out_are_named() {
    let doc = DocBuilder::new().page(1, letter().name("One")).page(2, letter().name("Two")).page(3, letter().name("Three")).build();
    let mut saved = saved_page(&doc, 2);
    saved.written.name = "plan.excalidraw".to_owned();
    assert_eq!(
        diacraft_engine::drawiofile::written::words(&saved.written),
        [
            "\u{201c}plan.excalidraw\u{201d} keeps how its page looks. Formulas, master shapes, shape data and layers are not in it.",
            "2 other pages were not saved: One, Three."
        ]
    );
}

#[test]
fn a_line_the_editor_would_take_out_is_counted_and_not_written() {
    let long = line_px(1, (0.0, 0.0), (76_800.0, 0.0)).cell("EndArrow", "4");
    let saved = saved(&one_page(letter().shape(long)));
    assert!(saved.elements().is_empty());
    assert_eq!(saved.classes(), [("excalidraw_write_shape_dropped", 1)]);
}

#[test]
fn a_shape_of_no_size_writes_only_its_text() {
    let shape = font(box_geometry(boxed(1, 2.0, 2.0, 0.0, 0.0), 0.0, 0.0), "Nunito", 12.0).text("x");
    let saved = saved(&one_page(letter().shape(shape)));
    assert_eq!(saved.elements().len(), 1);
    let text = saved.at(0, "text");
    assert_eq!((&text["text"], &text["containerId"], &text["groupIds"]), (&json!("x"), &Value::Null, &json!([])));
}

/// A PNG of `w` by `h` px.
pub(crate) fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![120; (w * h * 4) as usize]).unwrap();
    out
}

/// A picture shape with its box at (`x`, `y`, `w`, `h`) px.
fn picture_px(id: u32, (x, y, w, h): (f64, f64, f64, f64), content_type: &str, bytes: &[u8]) -> ShapeBuilder {
    let (cx, cy) = inch(x + w / 2.0, y + h / 2.0);
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) };
    boxed(id, cx, cy, w / 96.0, h / 96.0)
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .cell("ImgOffsetX", "0")
        .cell("ImgOffsetY", "0")
        .cell("ImgWidth", &(w / 96.0).to_string())
        .cell("ImgHeight", &(h / 96.0).to_string())
        .kind(diacraft_doc::ShapeType::Foreign)
        .foreign(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() })
}

#[test]
fn a_picture_is_an_image_with_its_file_its_flip_and_its_crop() {
    let picture = || picture_px(1, (0.0, 0.0, 192.0, 96.0), "image/png", &png(100, 100));
    let flipped = saved(&one_page(letter().shape(picture().cell("FlipX", "1"))));
    let image = flipped.at(0, "image");
    assert_place(image, [0.0, 0.0, 192.0, 96.0]);
    assert_eq!((floats(&image["scale"]), &image["status"], &image["crop"]), (json!([-1.0, 1.0]), &json!("saved"), &Value::Null));
    let file = image["fileId"].as_str().unwrap();
    assert!(file.len() == 40 && file.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{file}");
    let entry = &flipped.scene["files"][file];
    assert_eq!((&entry["id"], &entry["mimeType"]), (&json!(file), &json!("image/png")));
    assert!(entry["dataURL"].as_str().unwrap().starts_with("data:image/png;base64,"));
    let back = &flipped.back.doc;
    let id = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    assert_eq!(number(back, id, "FlipX"), 1.0);

    let cropped = picture_px(1, (0.0, 0.0, 50.0, 100.0), "image/png", &png(100, 100));
    let cropped = cropped.cell("ImgWidth", &(100.0 / 96.0).to_string()).cell("ImgOffsetX", &(-25.0 / 96.0).to_string());
    let cropped = saved(&one_page(letter().shape(cropped)));
    let want = json!({"x": 25, "y": 0, "width": 50, "height": 100, "naturalWidth": 100, "naturalHeight": 100});
    let crop = floats(&cropped.at(0, "image")["crop"]);
    for (name, want) in want.as_object().unwrap() {
        assert!(near(&crop[name], want.as_f64().unwrap()), "{name}: {crop}");
    }
    assert!(cropped.classes().is_empty());

    // A drawing's own size is the one its root says, in pixels.
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100" fill="#123456"/></svg>"##;
    let drawing = picture_px(1, (0.0, 0.0, 50.0, 100.0), "image/svg+xml", svg);
    let drawing = drawing.cell("ImgWidth", &(100.0 / 96.0).to_string()).cell("ImgOffsetX", &(-25.0 / 96.0).to_string());
    let drawing = saved(&one_page(letter().shape(drawing)));
    let crop = floats(&drawing.at(0, "image")["crop"]);
    for (name, want) in want.as_object().unwrap() {
        assert!(near(&crop[name], want.as_f64().unwrap()), "{name}: {crop}");
    }

    let outside = picture().cell("ImgOffsetX", "0.5");
    let outside = saved(&one_page(letter().shape(outside)));
    assert!(outside.at(0, "image")["crop"].is_null());
    assert_eq!(outside.classes(), [("excalidraw_write_picture_crop_dropped", 1)]);

    // The bytes say what a picture is, whatever the drawing calls it.
    let called = saved(&one_page(letter().shape(picture_px(1, (0.0, 0.0, 192.0, 96.0), "image/webp", &png(4, 4)))));
    assert_eq!(called.scene["files"][called.at(0, "image")["fileId"].as_str().unwrap()]["mimeType"], json!("image/png"));

    let metafile = saved(&one_page(letter().shape(picture_px(1, (0.0, 0.0, 192.0, 96.0), "image/x-emf", b"\x01\0\0\0"))));
    let stood = metafile.at(0, "rectangle");
    assert_eq!((&stood["strokeColor"], &stood["backgroundColor"]), (&json!("#bbbbbb"), &json!("transparent")));
    assert_eq!(metafile.classes(), [("excalidraw_write_picture_dropped", 1)]);
}

fn group(id: u32, (x, y, w, h): (f64, f64, f64, f64)) -> ShapeBuilder {
    let (cx, cy) = inch(x + w / 2.0, y + h / 2.0);
    let cells = [("PinX", cx), ("PinY", cy), ("Width", w / 96.0), ("Height", h / 96.0), ("LocPinX", w / 192.0), ("LocPinY", h / 192.0)];
    cells.iter().fold(ShapeBuilder::new(id).group(), |shape, (name, value)| shape.cell(name, &value.to_string()))
}

#[test]
fn groups_are_named_from_the_inside_out() {
    let member = |id: u32, x: f64| rect(id, x, 0.5, 0.5, 0.5);
    let inner = group(2, (0.0, 0.0, 192.0, 96.0)).cell("PinX", "1").cell("PinY", "0.5").child(member(3, 0.5)).child(member(4, 1.5));
    let saved = saved(&one_page(letter().shape(group(1, (0.0, 0.0, 192.0, 96.0)).child(inner))));
    assert_eq!(saved.elements().len(), 2, "{}", saved.scene);
    let groups = saved.at(0, "rectangle")["groupIds"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_ne!(groups[0], groups[1]);
    assert_eq!(&saved.at(1, "rectangle")["groupIds"], &Value::Array(groups.clone()));
    let outer = saved.back.doc.first_foreground_page().unwrap().shapes.iter().next().unwrap();
    assert_eq!(outer.children.len(), 1, "the outer group holds the inner one");
    assert_eq!(outer.children.iter().next().unwrap().children.len(), 2);
}

/// A group's own drawing stands behind its members or before them as its `DisplayMode` says, and is not written at 0.
#[test]
fn a_groups_own_drawing_is_stacked_as_it_is_drawn() {
    let kinds = |mode: &str| {
        let own = box_geometry(group(1, (0.0, 0.0, 192.0, 96.0)).cell("FillPattern", "1").cell("FillForegnd", "#FFEC99"), 2.0, 1.0);
        let page = letter().shape(own.cell("DisplayMode", mode).child(ellipse(2, 1.0, 0.5, 0.5, 0.5)));
        saved(&one_page(page)).elements().iter().map(|e| e["type"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(kinds("1"), ["rectangle", "ellipse"]);
    assert_eq!(kinds("2"), ["ellipse", "rectangle"]);
    assert_eq!(kinds("0"), ["ellipse"]);
}

#[test]
fn links_and_locks_are_kept_where_the_file_has_a_place_for_them() {
    let link =
        |shape: ShapeBuilder, row: u32, address: &str| shape.row_cell("Hyperlink", None, RowKey::name(&format!("Row_{row}")), "Address", address);
    let selected = saved(&one_page(letter().shape(rect_px(1, 0.0, 0.0, 50.0, 50.0).cell("LockSelect", "1").cell("LockMoveX", "1"))));
    assert_eq!(selected.at(0, "rectangle")["locked"], json!(true));
    assert!(selected.classes().is_empty());
    let moved = saved(&one_page(letter().shape(rect_px(1, 0.0, 0.0, 50.0, 50.0).cell("LockMoveX", "1"))));
    assert_eq!(moved.at(0, "rectangle")["locked"], json!(false));
    assert_eq!(moved.classes(), [("excalidraw_write_lock_dropped", 1)]);
    let linked = link(link(rect_px(1, 0.0, 0.0, 50.0, 50.0), 1, "https://example.org"), 2, "file:///x");
    let linked = saved(&one_page(letter().shape(linked)));
    assert_eq!(linked.at(0, "rectangle")["link"], json!("https://example.org"));
    assert_eq!(linked.classes(), [("excalidraw_write_link_dropped", 1)]);
}

#[test]
fn a_background_that_is_one_colour_is_the_scenes_and_any_other_is_written_behind() {
    let back = |shape: ShapeBuilder| {
        let page = sized(PageBuilder::new(), 4.0, 3.0).name("Scene background").background().shape(shape);
        let front = sized(PageBuilder::new(), 4.0, 3.0).back_page(2).shape(rect(1, 1.0, 1.0, 1.0, 1.0));
        saved(&DocBuilder::new().page(1, front).page(2, page).build())
    };
    let colour = box_geometry(boxed(1, 2.0, 1.5, 4.0, 3.0), 4.0, 3.0).cell("FillForegnd", "#FFC9C9").cell("LinePattern", "0").cell("LockSelect", "1");
    let coloured = back(colour);
    assert_eq!(coloured.scene["appState"]["viewBackgroundColor"], json!("#ffc9c9"));
    assert_eq!(coloured.elements().len(), 1);
    assert!(coloured.classes().is_empty(), "the background page is not left out: {:?}", coloured.classes());
    assert!(coloured.back.doc.pages.iter().any(|page| page.background));

    let circle = back(ellipse(1, 2.0, 1.5, 1.0, 1.0));
    assert_eq!(circle.scene["appState"]["viewBackgroundColor"], json!("#ffffff"));
    assert_eq!(circle.at(0, "ellipse")["locked"], json!(true));
    assert_eq!(circle.at(1, "rectangle")["locked"], json!(false));
}

/// And a shape of several pieces.
#[test]
fn another_outline_is_a_line_for_each_of_its_figures() {
    let triangle = lines(boxed(1, 2.0, 2.0, 1.0, 1.0).cell("FillForegnd", "#A5D8FF"), 0, &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)]);
    let one = saved(&one_page(letter().shape(triangle)));
    let element = one.at(0, "line");
    let points = element["points"].as_array().unwrap();
    assert_eq!((points.len(), points.first()), (4, points.last()));
    assert_eq!((&element["backgroundColor"], &element["polygon"], &element["groupIds"]), (&json!("#a5d8ff"), &json!(true), &json!([])));
    assert_eq!(one.classes(), [("excalidraw_write_shape_as_outline", 1)]);

    let ring = box_geometry(boxed(1, 2.0, 2.0, 2.0, 2.0), 2.0, 2.0);
    let ring = lines(ring, 1, &[(0.5, 0.5), (1.5, 0.5), (1.5, 1.5), (0.5, 1.5), (0.5, 0.5)]);
    let two = saved(&one_page(letter().shape(font(ring, "Nunito", 12.0).text("hole"))));
    let kinds: Vec<&str> = two.elements().iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["line", "line", "text"]);
    assert!(two.elements().iter().all(|e| e["groupIds"] == two.elements()[0]["groupIds"] && e["groupIds"].as_array().unwrap().len() == 1));
    assert_eq!(two.classes(), [("excalidraw_write_shape_as_outline", 1), ("excalidraw_write_holes_filled", 1)]);
}

/// And a text beside its line.
#[test]
fn the_text_of_a_connector_is_bound_on_its_line() {
    // The middle of the text is `x` px along the line and `y` px over it.
    let line = |x: f64, y: f64| {
        let shape = line_px(1, (0.0, 100.0), (200.0, 100.0)).cell("EndArrow", "1");
        let cells = [("TxtPinX", x / 96.0), ("TxtPinY", y / 96.0), ("TxtWidth", 1.0), ("TxtHeight", 0.4), ("TxtLocPinX", 0.5), ("TxtLocPinY", 0.2)];
        font(cells.iter().fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string())), "Excalifont", 15.0).text("go")
    };
    let on = saved(&one_page(letter().shape(line(50.0, 0.0))));
    let (arrow, text) = (on.at(0, "arrow"), on.at(1, "text"));
    assert_eq!(text["containerId"], arrow["id"]);
    assert_eq!(arrow["boundElements"], json!([{"id": text["id"], "type": "text"}]));
    assert!((text["labelPosition"].as_f64().unwrap() - 0.25).abs() < 1e-3, "{text}");
    let (width, height) = (text["width"].as_f64().unwrap(), text["height"].as_f64().unwrap());
    assert!((text["x"].as_f64().unwrap() - (50.0 - width / 2.0)).abs() < 0.5 && (text["y"].as_f64().unwrap() - (100.0 - height / 2.0)).abs() < 0.5);
    assert!(on.classes().is_empty(), "{:?}", on.classes());

    let off = saved(&one_page(letter().shape(line(50.0, 30.0))));
    assert_eq!(off.classes(), [("excalidraw_write_text_moved", 1)]);
    let middle = |text: &Value| text["y"].as_f64().unwrap() + text["height"].as_f64().unwrap() / 2.0;
    assert!((middle(off.at(1, "text")) - 100.0).abs() < 0.5, "on the line");
}

#[test]
fn a_freehand_stroke_comes_back_as_a_line() {
    let doc = opened(&json!([{"id": "F", "type": "freedraw", "x": 10, "y": 10, "width": 60, "height": 40, "strokeWidth": 1,
        "points": [[0, 0], [20, 10], [40, 40], [60, 5]]}]));
    let saved = again(&doc);
    let line = saved.at(0, "line");
    assert_eq!(saved.elements().len(), 1);
    assert!(near(&line["strokeWidth"], 4.25), "{line}");
    assert_eq!(line["points"].as_array().unwrap().len(), 4);
    assert_eq!(line["id"], json!("F"));
    assert_eq!(saved.classes(), [("excalidraw_write_shape_as_outline", 1)]);
}

#[test]
fn a_frame_comes_back_as_its_box_and_its_name() {
    let doc = opened(&json!([
        {"id": "M", "type": "rectangle", "x": 20, "y": 20, "width": 40, "height": 30, "frameId": "F"},
        {"id": "F", "type": "frame", "x": 0, "y": 0, "width": 200, "height": 100, "seed": 9, "name": "Plan"}
    ]));
    let saved = again(&doc);
    assert_eq!(saved.elements().len(), 3, "{}", saved.scene);
    assert!(saved.elements().iter().all(|e| e["frameId"].is_null()));
    let (member, frame, name) = (saved.at(0, "rectangle"), saved.at(1, "rectangle"), saved.at(2, "text"));
    assert_eq!(member["id"], json!("M"));
    assert!(near(&member["width"], 40.0) && near(&member["height"], 30.0));
    assert_eq!((&frame["id"], &frame["seed"]), (&json!("F"), &json!(9)));
    assert!(near(&frame["width"], 200.0) && near(&frame["height"], 100.0) && near(&frame["strokeWidth"], 2.0));
    assert_eq!((&frame["strokeColor"], &frame["backgroundColor"]), (&json!("#bbbbbb"), &json!("transparent")));
    assert_eq!(floats(&frame["roundness"]), json!({"type": 3.0, "value": 8.0}));
    assert_eq!((&name["text"], &name["containerId"]), (&json!("Plan"), &Value::Null));
    let (frame_groups, name_groups) = (frame["groupIds"].as_array().unwrap(), name["groupIds"].as_array().unwrap());
    assert_eq!((frame_groups, frame_groups.len()), (name_groups, 2), "its own group, in the group of the frame and its members");
    assert_eq!(member["groupIds"].as_array().unwrap().last(), frame_groups.last());
}

/// A label that the open tied to its box or its arrow is bound to it again, with its own id.
#[test]
fn the_labels_of_an_opened_scene_are_bound_again() {
    let text = |id: &str, container: &str, x: f64, y: f64| {
        json!({"id": id, "type": "text", "containerId": container, "x": x, "y": y, "width": 30, "height": 25, "text": id, "originalText": id,
            "fontSize": 20, "fontFamily": 5, "lineHeight": 1.25, "textAlign": "center", "verticalAlign": "middle"})
    };
    let doc = opened(&json!([
        {"id": "R", "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 60, "boundElements": [{"id": "in", "type": "text"}, {"id": "go", "type": "arrow"}]},
        text("in", "R", 35.0, 17.5),
        {"id": "go", "type": "arrow", "x": 100, "y": 30, "width": 200, "height": 0, "points": [[0, 0], [200, 0]], "endArrowhead": "arrow",
            "boundElements": [{"id": "on", "type": "text"}], "startBinding": {"elementId": "R", "focus": 0, "gap": 1}},
        text("on", "go", 185.0, 17.5)
    ]));
    let saved = again(&doc);
    let kinds: Vec<&str> = saved.elements().iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["rectangle", "text", "arrow", "text"]);
    assert_eq!((&saved.at(1, "text")["id"], &saved.at(1, "text")["containerId"]), (&json!("in"), &json!("R")));
    assert_eq!((&saved.at(3, "text")["id"], &saved.at(3, "text")["containerId"]), (&json!("on"), &json!("go")));
    assert!((saved.at(3, "text")["labelPosition"].as_f64().unwrap() - 0.5).abs() < 1e-6);
    assert_eq!(saved.at(2, "arrow")["startBinding"]["elementId"], json!("R"));
    assert!(saved.classes().is_empty(), "{:?}", saved.classes());
}

/// A label that is longer than its box runs over the edge and is its text still.
#[test]
fn a_label_too_long_for_its_box_is_bound_again() {
    let doc = opened(&json!([
        {"id": "R", "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 10, "boundElements": [{"id": "tall", "type": "text"}]},
        {"id": "tall", "type": "text", "containerId": "R", "x": 35, "y": 5, "width": 30, "height": 75, "text": "a\nb\nc", "originalText": "a\nb\nc",
            "fontSize": 20, "fontFamily": 5, "lineHeight": 1.25, "textAlign": "center", "verticalAlign": "top"}
    ]));
    assert_eq!(again(&doc).at(1, "text")["containerId"], json!("R"));
}

/// What has no place in the file is counted once for each shape.
#[test]
fn what_the_file_has_no_place_for_is_counted() {
    let at = |id: u32| rect_px(id, f64::from(id) * 60.0, 0.0, 50.0, 50.0);
    let page = letter()
        .shape(at(1).cell("FillPattern", "5").cell("FillForegnd", "#112233"))
        .shape(at(2).cell("FillPattern", "28"))
        .shape(at(3).cell("ShdwPattern", "1").cell("GlowSize", "0.1"))
        .shape(user(at(4), "msvStructureType", "Container"));
    let saved = saved(&one_page(page));
    assert_eq!(saved.at(0, "rectangle")["backgroundColor"], json!("#112233"));
    let mut classes = saved.classes();
    classes.sort_unstable();
    assert_eq!(
        classes,
        [
            ("excalidraw_write_container_flattened", 1),
            ("excalidraw_write_effect_dropped", 1),
            ("excalidraw_write_fill_pattern", 1),
            ("excalidraw_write_gradient_dropped", 1)
        ]
    );
}

/// The shapes of a hidden layer are not written, and counted; the colour of a shape's one layer lies over its own.
#[test]
fn layers_hide_shapes_and_lay_their_colour_over_them() {
    let layer = |page: PageBuilder, ix: u32, visible: &str, colour: &str| {
        page.row_cell("Layer", None, RowKey::Ix(ix), "Name", "L").row_cell("Layer", None, RowKey::Ix(ix), "Visible", visible).row_cell(
            "Layer",
            None,
            RowKey::Ix(ix),
            "Color",
            colour,
        )
    };
    let page = layer(layer(letter(), 0, "0", "255"), 1, "1", "#FF0000");
    let page = page
        .shape(rect_px(1, 0.0, 0.0, 50.0, 50.0).cell("LayerMember", "0"))
        .shape(rect_px(2, 60.0, 0.0, 50.0, 50.0).cell("LayerMember", "0;1"))
        .shape(rect_px(3, 120.0, 0.0, 50.0, 50.0).cell("LayerMember", "1").cell("FillForegnd", "#00FF00"));
    let saved = saved(&one_page(page));
    assert_eq!(saved.elements().len(), 2);
    assert_eq!(saved.classes(), [("excalidraw_write_hidden_left_out", 1)]);
    assert_eq!(saved.at(0, "rectangle")["strokeColor"], json!("#000000"), "on two layers, no colour is laid over it");
    let tinted = saved.at(1, "rectangle");
    assert_eq!((&tinted["strokeColor"], &tinted["backgroundColor"]), (&json!("#ff0000"), &json!("#ffffff")));
}

/// Glue to what gives no element to hold on to is free, and counted.
#[test]
fn glue_to_an_outline_and_to_a_shape_that_is_not_there_is_dropped() {
    let triangle = lines(boxed(1, 2.0, 2.0, 1.0, 1.0), 0, &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)]);
    let doc = one_page(letter().shape(triangle).shape(line_px(2, (0.0, 0.0), (100.0, 0.0)).cell("EndArrow", "4")).shape(line_px(
        3,
        (0.0, 50.0),
        (100.0, 50.0),
    )));
    let saved = saved(&glued(doc, vec![glue(2, true, 1, None), glue(2, false, 9, None), glue(3, true, 1, None)]));
    assert_eq!(saved.at(1, "arrow")["startBinding"], Value::Null);
    saved.at(2, "line");
    assert_eq!(saved.count("excalidraw_write_glue_dropped"), 3);
}

/// A route DiaCraft keeps at right angles keeps its corners, and an arc is drawn near its curve.
#[test]
fn curves_are_drawn_as_points_near_them() {
    let half = geometry_at(
        boxed(1, 2.0, 2.0, 2.0, 1.0).cell("FillPattern", "0"),
        0,
        &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("ArcTo", &[("X", 2.0), ("Y", 0.0), ("A", -1.0)])],
    );
    let saved = saved(&one_page(letter().shape(half)));
    let line = saved.at(0, "line");
    let points = line["points"].as_array().unwrap();
    assert!((8..200).contains(&points.len()), "{}", points.len());
    let (x, y) = (line["x"].as_f64().unwrap() - 96.0, line["y"].as_f64().unwrap() - (11.0 - 1.5) * 96.0);
    for point in points {
        let (px, py) = (point[0].as_f64().unwrap() + x, point[1].as_f64().unwrap() + y);
        assert!(((px - 96.0).hypot(py) - 96.0).abs() < 0.01, "on the half circle about the middle of its chord: {point}");
    }
    assert_eq!(line["polygon"], json!(false));
}
