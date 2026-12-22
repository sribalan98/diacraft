//! A file opened in a session of its own, and what a test asks of the drawing: its shapes by name, their cells, text and glue, and what the open counted.

use diacraft_doc::{Document, Owner, Resolver, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::num;
use crate::run;
use crate::support::native_common::Dir;

pub struct Opened {
    pub s: Session,
    pub result: Value,
    _dir: Dir,
}

impl Opened {
    /// Opens `bytes` as the file called `name`.
    pub fn file(name: &str, bytes: &[u8]) -> Opened {
        let dir = Dir::new();
        let file = dir.path(name);
        std::fs::write(&file, bytes).unwrap();
        let mut s = Session::isolated();
        let result = run(&mut s, "file.open", json!({"path": file}));
        Opened { s, result, _dir: dir }
    }

    pub fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.doc().pages.get(0).unwrap().shapes.iter().map(AsRef::as_ref)
    }

    /// The shape of the node called `name`.
    pub fn node(&self, name: &str) -> u32 {
        self.shapes().find(|shape| shape.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape is called {name}")).id
    }

    pub fn nodes(&self) -> Vec<u32> {
        self.shapes().filter(|shape| shape.sheet.cell("BeginX").is_none()).map(|shape| shape.id).collect()
    }

    pub fn connectors(&self) -> Vec<u32> {
        self.shapes().filter(|shape| shape.sheet.cell("BeginX").is_some()).map(|shape| shape.id).collect()
    }

    pub fn shape(&self, id: u32) -> &Shape {
        self.shapes().find(|shape| shape.id == id).unwrap()
    }

    pub fn num(&self, id: u32, cell: &str) -> f64 {
        num(self.doc(), id, cell)
    }

    /// The value of a cell of shape `id` as text, from wherever it is inherited.
    pub fn cell(&self, id: u32, addr: &diacraft_doc::CellAddr) -> String {
        let at = self.doc().find_shape(Owner::Page(1), id).unwrap();
        let resolver = Resolver::new(self.doc());
        let found = resolver.resolve(&SheetRef::Shape(at), addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
        found.map(|value| value.text().to_owned()).unwrap_or_default()
    }

    pub fn text_cell(&self, id: u32, cell: &str) -> String {
        self.cell(id, &diacraft_doc::CellAddr::direct(cell))
    }

    pub fn letter(&self, id: u32, cell: &str) -> String {
        self.cell(id, &diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), cell))
    }

    /// The paragraphs of a shape: how each stands (`HorzAlign`) and its text.
    pub fn paragraphs(&self, id: u32) -> Vec<(String, String)> {
        let Some(text) = self.shape(id).text.as_ref() else { return Vec::new() };
        let mut row = 0;
        let mut found = vec![(0, String::new())];
        for part in &text.parts {
            match part {
                TextPart::Pp(ix) => {
                    row = *ix;
                    found.last_mut().unwrap().0 = row;
                }
                TextPart::Chars(chars) => {
                    for (place, line) in chars.split('\n').enumerate() {
                        if place > 0 {
                            found.push((row, String::new()));
                        }
                        let last = found.last_mut().unwrap();
                        last.0 = row;
                        last.1.push_str(line);
                    }
                }
                other => panic!("an unexpected part: {other:?}"),
            }
        }
        let align = |ix: u32| self.cell(id, &diacraft_doc::CellAddr::in_row("Paragraph", None, diacraft_doc::RowKey::Ix(ix), "HorzAlign"));
        found.into_iter().map(|(ix, line)| (align(ix), line)).collect()
    }

    /// The glue of each connector's ends: the connector, its end, the shape and the `ToPart`.
    pub fn glue(&self) -> Vec<(u32, String, u32, u32)> {
        let page = self.doc().pages.get(0).unwrap();
        page.connects.iter().map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or_default().to_owned(), c.to_sheet, c.to_part.unwrap())).collect()
    }

    pub fn count(&self, class: &str) -> u64 {
        let notes = self.result["imported"]["notes"].as_array().unwrap();
        notes.iter().find(|note| note["class"] == class).map_or(0, |note| note["count"].as_u64().unwrap())
    }

    /// The cases the open names of `class`.
    pub fn cases(&self, class: &str) -> Vec<String> {
        let notes = self.result["imported"]["notes"].as_array().unwrap();
        let cases = notes.iter().find(|note| note["class"] == class).and_then(|note| note["cases"].as_array());
        cases.into_iter().flatten().map(|case| case.as_str().unwrap().to_owned()).collect()
    }

    pub fn page(&self, cell: &str) -> f64 {
        let found = Resolver::new(self.doc()).resolve(&SheetRef::Page(1), &diacraft_doc::CellAddr::direct(cell));
        found.unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
    }

    /// The box of a shape on the page: left, bottom, right, top.
    pub fn bounds(&self, id: u32) -> [f64; 4] {
        let [x, y, w, h] = ["PinX", "PinY", "Width", "Height"].map(|cell| self.num(id, cell));
        [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
    }
}

pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

#[track_caller]
pub fn assert_near(what: &str, found: f64, wanted: f64) {
    assert!(near(found, wanted), "{what}: {found}, not {wanted}");
}

/// The white space an import leaves round a drawing it lays out: half an inch from the page's edge on every side to the outermost of `boxes`, each as left, bottom, right and top, and
/// the half of a line's width more, which the fit counts to the drawing. `page` is the width and the height of the page.
#[track_caller]
pub fn assert_white_space(what: &str, boxes: &[[f64; 4]], page: [f64; 2]) {
    let side = |at: usize, most: bool| {
        boxes.iter().map(|b| b[at]).fold(if most { f64::MIN } else { f64::MAX }, |a, b| if most { a.max(b) } else { a.min(b) })
    };
    let gaps = [("left", side(0, false)), ("bottom", side(1, false)), ("right", page[0] - side(2, true)), ("top", page[1] - side(3, true))];
    for (name, gap) in gaps {
        assert!((0.5..0.52).contains(&gap), "{what}: {gap} inch of white space on the {name}, with the page {page:?}");
    }
}
