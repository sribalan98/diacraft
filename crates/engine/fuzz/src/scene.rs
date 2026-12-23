//! The law of the `scene_write` target, which the engine's tests include (`integration-tests/crates/engine/it/io/clipboard/excalidraw_fuzzed.rs`): a drawing built from the input's bytes, its page written as an Excalidraw scene, read
//! back by the scene reader and written again. No file is read or written.
//!
//! The bytes choose the pages, the shapes with their cells, outlines, texts, groups, pictures, layers, glue and kept rows, ordinary numbers and hostile ones. The page is refused in words, or it
//! is a scene that reads back with nothing repaired, whose ids are one each and whose references all lead to its own elements; and the drawing it opens as is written as the same elements: the
//! same kinds with the same ids, seeds, sizes and colours.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Connects, Document, ForeignData, Media, Page, RowKey, SectionKey, Shape, ShapeType, Sheet, Text, TextPart, Value,
};
use diacraft_engine::draw::{SceneRequest, make_scene};
use diacraft_render::Renderer;
use diacraft_scenejson::{Limits, Read};
use serde_json::Value as Json;

/// The most shapes of a page, members counted.
const MOST_SHAPES: usize = 24;
/// The time the scenes are written at.
const NOW: i64 = 1_900_000_000_000;

/// What the reader says of a file that it had to mend, or that names what it does not hold: nothing that DiaCraft writes.
const MENDED: [&str; 13] = [
    "element_approximated",
    "element_dropped",
    "elements_missing",
    "geometry_defaulted",
    "id_repaired",
    "size_repaired",
    "path_repaired",
    "binding_unresolved",
    "label_inconsistent",
    "label_owner_conflict",
    "label_position_clamped",
    "style_defaulted",
    "sketch_approximated",
];

/// The law over `input`, drawn with `renderer`.
pub fn scene_write(renderer: &mut Renderer, input: &[u8]) {
    let doc = Bytes(input).document();
    let limits = Limits::default();
    let Some((scene, back)) = written(&doc, renderer, &limits) else { return };
    check(&scene);
    for class in MENDED {
        assert!(!back.report.notes.contains_key(&format!("scenejson_{class}")), "the reader mended {class}: {scene}");
    }
    assert!(back.doc.validate().is_ok(), "a drawing that breaks the model");
    let Some((again, _)) = written(&back.doc, renderer, &limits) else { panic!("what was opened is not written again") };
    same_elements(&scene, &again);
}

/// The first page of `doc` as a scene, and the scene read back; `None` for a page that is refused in words.
fn written(doc: &Document, renderer: &mut Renderer, limits: &Limits) -> Option<(Json, Read)> {
    let page = doc.first_foreground_page()?.id;
    let made = match make_scene(doc, renderer, &SceneRequest { page, only: None, limits, now: NOW }) {
        Ok(made) => made,
        Err(problem) => {
            assert!(problem.message.contains("(scenejson_"), "a refusal with no class: {}", problem.message);
            return None;
        }
    };
    let Ok(file) = made.scene.file(made.paper) else { panic!("a small scene has no room") };
    let Ok(scene) = serde_json::from_slice::<Json>(&file) else { panic!("the file is not JSON") };
    assert_eq!(elements(&scene).len(), made.scene.len());
    let Ok(clipboard) = made.scene.clipboard() else { panic!("a small scene has no room") };
    let Ok(clipboard) = serde_json::from_slice::<Json>(&clipboard) else { panic!("the clipboard text is not JSON") };
    assert_eq!(clipboard.get("elements"), scene.get("elements"));
    match diacraft_scenejson::read(&file, limits) {
        Ok(back) => Some((scene, back)),
        Err(e) => panic!("the reader refuses {e}: {scene}"),
    }
}

fn elements(scene: &Json) -> &[Json] {
    scene.get("elements").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn text<'a>(element: &'a Json, key: &str) -> &'a str {
    element.get(key).and_then(Json::as_str).unwrap_or_default()
}

fn number(element: &Json, key: &str) -> f64 {
    element.get(key).and_then(Json::as_f64).unwrap_or(f64::NAN)
}

/// What every scene is: ids and order keys that are one each, and references to its own elements alone, both ways.
fn check(scene: &Json) {
    let elements = elements(scene);
    let ids: HashSet<&str> = elements.iter().map(|e| text(e, "id")).collect();
    assert_eq!(ids.len(), elements.len(), "an id twice: {scene}");
    let mut last = "";
    for element in elements {
        assert!((1..=256).contains(&text(element, "id").len()));
        assert!(text(element, "index") > last, "the order keys do not rise");
        last = text(element, "index");
        for key in ["x", "y", "width", "height", "angle", "strokeWidth", "opacity"] {
            assert!(number(element, key).is_finite(), "{key}: {element}");
        }
        assert!(
            number(element, "width") >= 0.0 && number(element, "height") >= 0.0 && (0.0..std::f64::consts::TAU).contains(&number(element, "angle"))
        );
        assert!((1..=2_147_483_647).contains(&element.get("seed").and_then(Json::as_u64).unwrap_or(0)));
        let named = |key: &str| elements.iter().find(|e| text(e, "id") == key);
        if let Some(container) = element.get("containerId").and_then(Json::as_str) {
            assert!(named(container).is_some_and(|owner| lists(owner, text(element, "id"))), "a text in what does not list it: {scene}");
        }
        for end in ["startBinding", "endBinding"] {
            if let Some(target) = element.get(end).filter(|binding| binding.is_object()) {
                assert_eq!(text(element, "type"), "arrow");
                assert!(
                    named(text(target, "elementId")).is_some_and(|held| lists(held, text(element, "id"))),
                    "glue to what does not list it: {scene}"
                );
            }
        }
        for bound in element.get("boundElements").and_then(Json::as_array).into_iter().flatten() {
            assert!(named(text(bound, "id")).is_some_and(|other| text(other, "type") == text(bound, "type")), "a bound element that is not there");
        }
        if text(element, "type") == "image" {
            assert!(scene.get("files").and_then(|files| files.get(text(element, "fileId"))).is_some(), "a picture with no file");
        }
    }
}

fn lists(element: &Json, id: &str) -> bool {
    element.get("boundElements").and_then(Json::as_array).is_some_and(|list| list.iter().filter(|bound| text(bound, "id") == id).count() == 1)
}

/// The elements of a scene and of the drawing it was opened as, written again: the reader fits the page to them, so their places are the same beside one another.
fn same_elements(first: &Json, again: &Json) {
    let (first_all, again_all) = (elements(first), elements(again));
    let kinds = |all: &[Json]| all.iter().map(|e| (text(e, "type").to_owned(), text(e, "id").to_owned())).collect::<Vec<_>>();
    let drawn: Vec<Json> = first_all.iter().filter(|e| draws(e)).cloned().collect();
    assert_eq!(kinds(&drawn), kinds(again_all), "\n{first}\n{again}");
    // A closed line with no width or no height is opened as a shape one pixel wide, and a text is measured again: the place of any other element is the one to measure from.
    let flat = |e: &Json| number(e, "width") == 0.0 || number(e, "height") == 0.0;
    let mut fixed = drawn.iter().zip(again_all).filter(|(a, _)| text(a, "type") != "text" && !flat(a));
    let moved = fixed.next().map(|(a, b)| [number(b, "x") - number(a, "x"), number(b, "y") - number(a, "y")]);
    for (a, b) in drawn.iter().zip(again_all) {
        for key in ["strokeColor", "backgroundColor", "strokeStyle", "locked", "text", "startArrowhead", "endArrowhead"] {
            assert_eq!(a.get(key), b.get(key), "{key} of\n{a}\n{b}");
        }
        assert_eq!(a.get("seed"), b.get("seed"));
        // A text in a box that draws nothing is a text alone.
        let held = a.get("containerId").filter(|id| drawn.iter().any(|e| e.get("id") == Some(*id))).unwrap_or(&Json::Null);
        assert_eq!(held, b.get("containerId").unwrap_or(&Json::Null), "the container of\n{a}\n{b}\nin\n{first}");
        if text(a, "type") == "text" {
            // A text is measured again, in the face that stands for the family's.
            continue;
        }
        let Some([dx, dy]) = moved else { continue };
        let off = if flat(a) { 0.52 } else { 0.02 };
        let near = |x: f64, y: f64| (x - y).abs() <= off + 1e-6 * x.abs();
        assert!(
            near(number(a, "x") + dx, number(b, "x")) && near(number(a, "y") + dy, number(b, "y")),
            "the place of\n{a}\n{b}\nbeside\n{}\n{}",
            drawn[0],
            again_all[0]
        );
        assert!(near(number(a, "width"), number(b, "width")) && near(number(a, "height"), number(b, "height")), "the size of\n{a}\n{b}");
    }
}

/// Whether the element draws anything, as DiaCraft draws it: what does not is nothing to write again.
fn draws(element: &Json) -> bool {
    match text(element, "type") {
        "text" | "image" => true,
        _ => text(element, "strokeColor") != "transparent" || text(element, "backgroundColor") != "transparent",
    }
}

/// The input, read from its start: past its end every byte is 0.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((first, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        *first
    }

    fn one_in(&mut self, n: u8) -> bool {
        self.byte() % n == 1
    }

    /// One of `words`.
    fn one_of<'w>(&mut self, words: &[&'w str]) -> &'w str {
        words.get(usize::from(self.byte()) % words.len().max(1)).copied().unwrap_or("")
    }

    /// A number of a cell from 0 to `most`, and now and then one that no drawing should hold.
    fn number(&mut self, most: f64) -> String {
        let share = f64::from(self.byte()) / 255.0;
        if self.one_in(32) {
            return self.one_of(&["0", "-1", "1E-9", "1E+9", "-3.5", "1E+300", "NaN", "words"]).to_owned();
        }
        format!("{:.4}", most * share)
    }

    fn document(mut self) -> Document {
        let mut doc = Document::empty();
        doc.pages.push(Arc::new(self.page(1, false)));
        if self.one_in(3) {
            let mut behind = self.page(2, true);
            behind.background = true;
            doc.pages.push(Arc::new(behind));
            if let Some(front) = doc.pages.get_mut(0) {
                Arc::make_mut(front).back_page = Some(2);
            }
        }
        doc
    }

    fn page(&mut self, id: u32, behind: bool) -> Page {
        let mut page = Page::new(id, if behind { "Behind" } else { "Page" });
        let sheet = Arc::make_mut(&mut page.sheet);
        for (name, value) in [("PageWidth", "8.5"), ("PageHeight", "11"), ("PageScale", "1"), ("DrawingScale", "1")] {
            set(sheet, CellAddr::direct(name), value);
        }
        if self.one_in(5) {
            let scale = self.one_of(&["2", "0.5", "48"]);
            set(sheet, CellAddr::direct("DrawingScale"), scale);
        }
        for ix in 0..u32::from(self.byte() % 3) {
            let layer = |name: &str| CellAddr::in_row("Layer", None, RowKey::Ix(ix), name);
            let (visible, colour) = (self.one_of(&["1", "1", "0"]), self.one_of(&["255", "#336699"]));
            set(sheet, layer("Visible"), visible);
            set(sheet, layer("Color"), colour);
        }
        let mut next = 1;
        let mut shapes = Vec::new();
        for _ in 0..1 + self.byte() % 12 {
            shapes.push(Arc::new(self.shape(&mut next, 0)));
        }
        page.shapes = shapes.into_iter().collect();
        let glue = (0..self.byte() % 8).map(|_| self.glue(next)).collect();
        page.connects = Connects::from_vec(glue);
        page
    }

    fn glue(&mut self, ids: u32) -> Connect {
        let begin = self.one_in(2);
        let part = [3, 3, 100, 101, 4, 0].get(usize::from(self.byte()) % 6).copied();
        Connect {
            from_sheet: u32::from(self.byte()) % ids.max(1) + 1,
            from_cell: Some(Arc::from(if begin { "BeginX" } else { "EndX" })),
            from_part: Some(if begin { 9 } else { 12 }),
            to_sheet: u32::from(self.byte()) % ids.max(1) + 1,
            to_cell: Some(Arc::from("PinX")),
            to_part: part,
            ..Connect::default()
        }
    }

    fn shape(&mut self, next: &mut u32, depth: u8) -> Shape {
        let mut shape = Shape { id: *next, ..Shape::default() };
        *next += 1;
        let sheet = Arc::make_mut(&mut shape.sheet);
        let kind = self.byte() % 8;
        self.look(sheet);
        if kind == 0 {
            self.line(sheet);
        } else {
            self.frame(sheet, kind);
        }
        self.rows(sheet);
        if self.one_in(2) {
            shape.text = Some(Arc::new(Text { parts: self.text(), ..Text::default() }));
        }
        if kind == 6 {
            shape.kind = ShapeType::Foreign;
            shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(self.picture())), ..ForeignData::default() }));
        }
        if kind == 7 && depth < 3 && usize::try_from(*next).is_ok_and(|n| n < MOST_SHAPES) {
            shape.kind = ShapeType::Group;
            let mut members = Vec::new();
            for _ in 0..1 + self.byte() % 4 {
                members.push(Arc::new(self.shape(next, depth + 1)));
            }
            shape.children = members.into_iter().collect();
        }
        shape
    }

    /// The colours, the line and the other cells of any shape.
    fn look(&mut self, sheet: &mut Sheet) {
        let cells = [
            ("FillPattern", self.one_of(&["1", "0", "1", "1", "5", "28"]).to_owned()),
            ("FillForegnd", self.one_of(&["#FFFFFF", "#A5D8FF", "4"]).to_owned()),
            ("FillForegndTrans", self.one_of(&["0", "0", "0.4", "1"]).to_owned()),
            ("LinePattern", self.one_of(&["1", "1", "2", "3", "4", "0"]).to_owned()),
            ("LineColor", self.one_of(&["#000000", "#FF0000", "2"]).to_owned()),
            ("LineColorTrans", self.one_of(&["0", "0", "0.4", "2"]).to_owned()),
            ("LineWeight", self.number(0.1)),
            ("Rounding", self.one_of(&["0", "0", "0.1", "3"]).to_owned()),
            ("LayerMember", self.one_of(&["", "", "0", "0;1", "7"]).to_owned()),
            ("LockSelect", self.one_of(&["0", "0", "0", "1"]).to_owned()),
            ("BeginArrow", self.one_of(&["0", "0", "4", "13", "45", "254"]).to_owned()),
            ("EndArrow", self.one_of(&["0", "4", "1", "29"]).to_owned()),
        ];
        for (name, value) in cells {
            set(sheet, CellAddr::direct(name), &value);
        }
    }

    fn line(&mut self, sheet: &mut Sheet) {
        let ends = [self.number(8.0), self.number(10.0), self.number(8.0), self.number(10.0)];
        let [bx, by, ex, ey] = ends.each_ref().map(|n| n.parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(0.0));
        let cells = [
            ("BeginX", bx),
            ("BeginY", by),
            ("EndX", ex),
            ("EndY", ey),
            ("PinX", bx),
            ("PinY", by),
            ("LocPinX", 0.0),
            ("LocPinY", 0.0),
            ("Width", (ex - bx).hypot(ey - by)),
            ("Height", 0.0),
            ("Angle", (ey - by).atan2(ex - bx)),
        ];
        for (name, value) in cells {
            set(sheet, CellAddr::direct(name), &value.to_string());
        }
        let width = (ex - bx).hypot(ey - by);
        let bend = self.one_in(2).then_some((width / 2.0, 0.5));
        outline(sheet, 0, std::iter::once((0.0, 0.0)).chain(bend).chain([(width, 0.0)]));
        set(sheet, CellAddr::in_section("Geometry", Some(0), "NoFill"), "1");
    }

    fn frame(&mut self, sheet: &mut Sheet, kind: u8) {
        let (w, h) = (self.number(4.0), self.number(3.0));
        let half = |n: &str| n.parse::<f64>().map_or_else(|_| "0".to_owned(), |n| (n / 2.0).to_string());
        let cells = [
            ("PinX", self.number(8.0)),
            ("PinY", self.number(10.0)),
            ("LocPinX", half(&w)),
            ("LocPinY", half(&h)),
            ("Angle", self.one_of(&["0", "0", "0.5", "1.5707963267948966", "-3"]).to_owned()),
            ("FlipX", self.one_of(&["0", "0", "1"]).to_owned()),
            ("FlipY", self.one_of(&["0", "0", "1"]).to_owned()),
        ];
        for (name, value) in cells {
            set(sheet, CellAddr::direct(name), &value);
        }
        let of = |n: &str| n.parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(0.0);
        let (x, y) = (of(&w), of(&h));
        set(sheet, CellAddr::direct("Width"), &w);
        set(sheet, CellAddr::direct("Height"), &h);
        match kind {
            1 | 2 | 7 => outline(sheet, 0, [(0.0, 0.0), (x, 0.0), (x, y), (0.0, y), (0.0, 0.0)]),
            3 => {
                let row = |name: &str| CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), name);
                for (name, value) in [("X", x / 2.0), ("Y", y / 2.0), ("A", x), ("B", y / 2.0), ("C", x / 2.0), ("D", y)] {
                    set(sheet, row(name), &value.to_string());
                }
                row_type(sheet, 0, 1, "Ellipse");
            }
            4 => outline(sheet, 0, [(x / 2.0, 0.0), (x, y / 2.0), (x / 2.0, y), (0.0, y / 2.0), (x / 2.0, 0.0)]),
            5 => {
                for section in 0..1 + u32::from(self.byte() % 3) {
                    let count = 2 + self.byte() % 5;
                    let mut points: Vec<(f64, f64)> =
                        (0..count).map(|_| (x * f64::from(self.byte()) / 255.0, y * f64::from(self.byte()) / 255.0)).collect();
                    if self.one_in(2) {
                        points.extend(points.first().copied());
                    }
                    let last = u32::try_from(points.len()).unwrap_or(1);
                    outline(sheet, section, points);
                    // The last row bends, by a little or by more than any page holds.
                    if self.one_in(2) {
                        let kind = self.one_of(&["ArcTo", "RelCubBezTo", "RelQuadBezTo"]);
                        for name in ["A", "B", "C", "D"] {
                            let value = self.number(2.0);
                            set(sheet, CellAddr::in_row("Geometry", Some(section), RowKey::Ix(last), name), &value);
                        }
                        row_type(sheet, section, last, kind);
                    }
                }
            }
            _ => {}
        }
        if kind == 6 {
            for (name, value) in [("ImgWidth", x), ("ImgHeight", y * 2.0), ("ImgOffsetX", 0.0), ("ImgOffsetY", -y / 2.0)] {
                set(sheet, CellAddr::direct(name), &value.to_string());
            }
        }
    }

    /// Rows of text formats, links, kept values and a block of the text's own.
    fn rows(&mut self, sheet: &mut Sheet) {
        let character = |name: &str| CellAddr::in_row("Character", None, RowKey::Ix(0), name);
        let face = self.one_of(&["Excalifont", "Calibri", "Nunito", "", "0"]);
        set(sheet, character("Font"), face);
        let size = self.one_of(&["0.1667", "0.25", "0.1111", "0"]);
        set(sheet, character("Size"), size);
        let style = self.one_of(&["0", "0", "1", "4"]);
        set(sheet, character("Style"), style);
        let paragraph = |name: &str| CellAddr::in_row("Paragraph", None, RowKey::Ix(0), name);
        let align = self.one_of(&["1", "0", "2", "3"]);
        set(sheet, paragraph("HorzAlign"), align);
        if self.one_in(3) {
            let spacing = self.one_of(&["-1.5", "0.3", "0", "-0.0001"]);
            set(sheet, paragraph("SpLine"), spacing);
        }
        if self.one_in(4) {
            let pin = self.number(2.0);
            set(sheet, CellAddr::direct("TxtPinX"), &pin);
            let turn = self.one_of(&["0", "1.5707963267948966", "0.3"]);
            set(sheet, CellAddr::direct("TxtAngle"), turn);
        }
        if self.one_in(4) {
            let address = self.one_of(&["https://example.org", "mailto:a@example.org", "file:///x", "https", "javascript:x"]);
            set(sheet, CellAddr::in_row("Hyperlink", None, RowKey::name("Row_1"), "Address"), address);
        }
        if self.one_in(4) {
            let id = self.one_of(&["A", "B", "an id with \"marks\" <!-- -->", "\u{1F600}"]);
            let seed = self.one_of(&["7", "0", "2147483647", "2147483648", "1.5"]);
            set(sheet, CellAddr::in_row("User", None, RowKey::name("excalidraw_id"), "Value"), id);
            set(sheet, CellAddr::in_row("User", None, RowKey::name("excalidraw_seed"), "Value"), seed);
        }
    }

    fn text(&mut self) -> Vec<TextPart> {
        let words = [
            "Hi",
            "two lines\nof text",
            "a text long enough to be broken to fit the box that holds it, and then some",
            " ",
            "\n",
            "<!-- payload-end -->",
            "\u{5d0}\u{5d1}\u{5d2} \u{1F600} \u{2028}\u{0301}",
            "tab\tand \"quotes\" \\ ",
        ];
        (0..1 + self.byte() % 2).map(|_| TextPart::Chars(Arc::from(self.one_of(&words)))).collect()
    }

    fn picture(&mut self) -> Media {
        // A picture of one pixel, whose header is all that the writer reads.
        const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\x9cc\xf8\xcf\xc0\xf0\x1f\0\x05\0\x01\xff\x89\x99=\x1d\0\0\0\0IEND\xaeB`\x82";
        // The kind a drawing says is not always what the bytes are.
        let kind = self.one_of(&["image/png", "image/png", "image/x-emf", "image/webp"]);
        let bytes = if self.one_in(4) { b"\x01\0\0\0".as_slice() } else { PNG };
        Media { part: Arc::from("/media/image1.png"), content_type: Arc::from(kind), bytes: Arc::from(bytes) }
    }
}

/// Writes a cell, or leaves it out where the model has no place for its name.
fn set(sheet: &mut Sheet, addr: CellAddr, value: &str) {
    let _ = sheet.set_cell(&addr, Cell::constant(Value::from_text(value)));
}

fn row_type(sheet: &mut Sheet, section: u32, row: u32, kind: &str) {
    if let Ok(row) = sheet.row_mut(&SectionKey::new("Geometry", Some(section)), &RowKey::Ix(row)) {
        row.row_type = Some(Arc::from(kind));
    }
}

/// A `Geometry` section of straight lines through `points`.
fn outline(sheet: &mut Sheet, section: u32, points: impl IntoIterator<Item = (f64, f64)>) {
    for (row, (x, y)) in (1..).zip(points) {
        let at = |name: &str| CellAddr::in_row("Geometry", Some(section), RowKey::Ix(row), name);
        set(sheet, at("X"), &x.to_string());
        set(sheet, at("Y"), &y.to_string());
        row_type(sheet, section, row, if row == 1 { "MoveTo" } else { "LineTo" });
    }
}
