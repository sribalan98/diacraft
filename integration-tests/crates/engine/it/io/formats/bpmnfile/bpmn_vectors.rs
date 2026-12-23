//! The drawing a BPMN file opens as: the test vectors. The reader's own tests (`crates/bpmn`) hold the language and its values.

mod diagrams;
mod ends;
mod kinds;
mod limits;
mod pools;
mod saved;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::num;
use crate::run;
use crate::support::native_common::Dir;

const DEFS: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" targetNamespace="urn:t">"#;

/// The process.
const V1: &str = r#"<bpmn:process id="p"><bpmn:startEvent id="s" name="Order in"/><bpmn:task id="t" name="Check"/><bpmn:endEvent id="e"/><bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="t"/><bpmn:sequenceFlow id="f2" sourceRef="t" targetRef="e"/></bpmn:process>"#;

struct Opened {
    s: Session,
    result: Value,
    _dir: Dir,
}

impl Opened {
    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    fn page_shapes(&self, page: usize) -> Vec<&Shape> {
        self.doc().pages.get(page).unwrap().shapes.iter().map(AsRef::as_ref).collect()
    }

    /// The `ID` of the shape of the element `id` on the first page.
    fn of(&self, id: &str) -> u32 {
        self.try_of(id).unwrap_or_else(|| panic!("no shape is of {id}"))
    }

    fn try_of(&self, id: &str) -> Option<u32> {
        self.page_shapes(0).into_iter().map(|shape| shape.id).find(|shape| self.data(*shape, "BpmnId") == id)
    }

    fn cell(&self, id: u32, addr: &CellAddr) -> String {
        let at = self.doc().find_shape(Owner::Page(1), id).unwrap();
        let resolver = Resolver::new(self.doc());
        let found = resolver.resolve(&SheetRef::Shape(at), addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
        found.map(|value| value.text().to_owned()).unwrap_or_default()
    }

    /// The value of a row of the Shape Data of `id`.
    fn data(&self, id: u32, row: &str) -> String {
        self.cell(id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"))
    }

    /// The values of the rows `rows` of the shape of the element `of`.
    fn rows<const N: usize>(&self, of: &str, rows: [&str; N]) -> [String; N] {
        let id = self.of(of);
        rows.map(|row| self.data(id, row))
    }

    fn num(&self, id: u32, cell: &str) -> f64 {
        num(self.doc(), id, cell)
    }

    fn nums<const N: usize>(&self, of: &str, cells: [&str; N]) -> [f64; N] {
        let id = self.of(of);
        cells.map(|cell| self.num(id, cell))
    }

    fn page(&self, cell: &str) -> f64 {
        let found = Resolver::new(self.doc()).resolve(&SheetRef::Page(1), &CellAddr::direct(cell));
        found.unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
    }

    fn shape(&self, id: u32) -> &Shape {
        self.page_shapes(0).into_iter().find(|shape| shape.id == id).unwrap()
    }

    /// The name of the master of the shape `id`.
    fn master(&self, id: u32) -> String {
        let master = self.shape(id).master.and_then(|master| self.doc().master(master)).unwrap_or_else(|| panic!("{id} has no master"));
        master.name.as_deref().unwrap_or_default().to_owned()
    }

    /// The text a person reads on the shape of `of`: its own, or its last member's.
    fn text(&self, of: &str) -> String {
        let shape = self.shape(self.of(of));
        let held = shape.children.iter().next_back().map_or(shape, AsRef::as_ref);
        let parts = held.text.iter().flat_map(|text| text.parts.iter());
        parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
    }

    /// What the two ends of the connector of `of` are glued to, each with its `ToPart`.
    fn ends(&self, of: &str) -> Vec<(String, u32, u32)> {
        let id = self.of(of);
        let connects = &self.doc().pages.get(0).unwrap().connects;
        let rows = connects.iter().filter(|row| row.from_sheet == id);
        rows.map(|row| (row.from_cell.as_deref().unwrap_or_default().to_owned(), row.to_sheet, row.to_part.unwrap())).collect()
    }

    fn whole(&self, from: &str, to: &str) -> Vec<(String, u32, u32)> {
        vec![("BeginX".to_owned(), self.of(from), 3), ("EndX".to_owned(), self.of(to), 3)]
    }

    fn connectors(&self) -> usize {
        self.page_shapes(0).into_iter().filter(|shape| shape.sheet.cell("BeginX").is_some()).count()
    }

    /// The count and the first cases of `class`.
    fn noted(&self, class: &str) -> (u64, Vec<String>) {
        let notes = self.result["imported"]["notes"].as_array().unwrap();
        notes.iter().find(|note| note["class"] == class).map_or((0, Vec::new()), |note| {
            let cases = note["cases"].as_array().unwrap().iter().map(|case| case.as_str().unwrap().to_owned()).collect();
            (note["count"].as_u64().unwrap(), cases)
        })
    }

    fn assert_noted(&self, class: &str, count: u64, cases: &[&str]) {
        let cases: Vec<String> = cases.iter().map(|case| (*case).to_owned()).collect();
        assert_eq!(self.noted(class), (count, cases), "{class}: {}", self.result["imported"]);
    }

    /// Every class told, in order.
    fn classes(&self) -> Vec<String> {
        let notes = self.result["imported"]["notes"].as_array().unwrap();
        notes.iter().map(|note| note["class"].as_str().unwrap().to_owned()).collect()
    }

    /// The pools of the page, as `swimlane.info` tells them.
    fn pools(&mut self) -> Vec<Value> {
        let told = run(&mut self.s, "swimlane.info", json!({"page": 1}));
        told["structures"].as_array().unwrap().clone()
    }

    /// The members of the container `id`, as `container.info` tells them.
    fn members(&mut self, id: u64) -> Vec<u64> {
        let told = run(&mut self.s, "container.info", json!({"page": 1, "ids": [id]}));
        told["containers"][0]["members"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap()).collect()
    }
}

fn defs(body: &str) -> String {
    format!("{DEFS}{body}</bpmn:definitions>")
}

fn process(body: &str) -> String {
    defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>"#))
}

/// `S(of, x, y, w, h)`, with more attributes.
fn shape_with(of: &str, bounds: [f64; 4], more: &str) -> String {
    let [x, y, w, h] = bounds;
    format!(r#"<bpmndi:BPMNShape id="S_{of}" bpmnElement="{of}" {more}><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/></bpmndi:BPMNShape>"#)
}

fn shape(of: &str, bounds: [f64; 4]) -> String {
    shape_with(of, bounds, "")
}

fn edge_with(of: &str, points: &[(f64, f64)], more: &str) -> String {
    let points: String = points.iter().map(|(x, y)| format!(r#"<di:waypoint x="{x}" y="{y}"/>"#)).collect();
    format!(r#"<bpmndi:BPMNEdge id="E_{of}" bpmnElement="{of}" {more}>{points}</bpmndi:BPMNEdge>"#)
}

fn edge(of: &str, points: &[(f64, f64)]) -> String {
    edge_with(of, points, "")
}

/// `<dia>…</dia>` for a plane that names `of`.
fn diagram_of(of: &str, more: &str, body: &str) -> String {
    format!(r#"<bpmndi:BPMNDiagram {more}><bpmndi:BPMNPlane bpmnElement="{of}">{body}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#)
}

fn diagram(body: &str) -> String {
    diagram_of("p", "", body)
}

fn open(text: &str) -> Opened {
    let dir = Dir::new();
    let file = dir.write("t.bpmn", text.as_bytes());
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path": file}));
    Opened { s, result, _dir: dir }
}

/// The words an open is refused in. The session holds no drawing after it.
fn refused(text: &str) -> String {
    let dir = Dir::new();
    let file = dir.write("t.bpmn", text.as_bytes());
    let mut s = Session::isolated();
    let error = s.execute("file.open", &json!({"path": file})).unwrap_err().to_string();
    assert!(s.document().is_none(), "{error}");
    error
}

/// The lanes of a structure `swimlane.info` told: the `ID` and the heading of each.
fn lanes(pool: &Value) -> Vec<(u64, String)> {
    let lanes = pool["lanes"].as_array().unwrap();
    lanes.iter().map(|lane| (lane["id"].as_u64().unwrap(), lane["text"].as_str().unwrap().to_owned())).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn assert_near(what: &str, found: f64, wanted: f64) {
    assert!(near(found, wanted), "{what}: {found}, not {wanted}");
}

fn assert_all_near(what: &str, found: &[f64], wanted: &[f64]) {
    assert!(found.len() == wanted.len() && found.iter().zip(wanted).all(|(a, b)| near(*a, *b)), "{what}: {found:?}, not {wanted:?}");
}

fn strings<const N: usize>(words: [&str; N]) -> [String; N] {
    words.map(str::to_owned)
}
