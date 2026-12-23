//! Helpers for the reader's tests: reading, looking cells up and taking a shape's geometry to the page.

use diacraft_doc::{Document, Shape, Sheet};
use diacraft_svg::read::{Limits, ReadError, Selection, read};

/// The pose of a shape in the frame it is in: the map from its own coordinates.
#[derive(Clone, Copy)]
pub struct Pose {
    pin: (f64, f64),
    loc: (f64, f64),
    angle: f64,
}

impl Pose {
    pub fn of(sheet: &Sheet) -> Pose {
        let angle = sheet.cells.get("Angle").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
        Pose { pin: (num(sheet, "PinX"), num(sheet, "PinY")), loc: (num(sheet, "LocPinX"), num(sheet, "LocPinY")), angle }
    }

    /// A point of the shape in the frame it is in.
    pub fn out(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (x - self.loc.0, y - self.loc.1);
        let (s, c) = self.angle.sin_cos();
        (self.pin.0 + c * dx - s * dy, self.pin.1 + s * dx + c * dy)
    }
}

/// Reads an SVG that must read.
pub fn ok(svg: &str) -> Selection {
    match read(svg.as_bytes(), &Limits::default()) {
        Ok(s) => s,
        Err(e) => panic!("the SVG should read: {e:?}"),
    }
}

/// Reads an SVG that must be refused.
pub fn refused(svg: &str) -> ReadError {
    match read(svg.as_bytes(), &Limits::default()) {
        Ok(s) => panic!("the SVG should be refused, and made {} shapes", s.ids.len()),
        Err(e) => e,
    }
}

/// The wrapper of a drawing `width` by `height` inches with 100 user units to the inch.
pub fn drawing(width: f64, height: f64, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}in\" height=\"{height}in\" viewBox=\"0 0 {} {}\">{body}</svg>",
        width * 100.0,
        height * 100.0
    )
}

/// The shapes at the top of the selection's page.
pub fn top(s: &Selection) -> Vec<&Shape> {
    s.document.page(s.page).expect("the page").shapes.iter().map(|a| &**a).collect()
}

/// A number a sheet holds in the cell `name`.
pub fn num(sheet: &Sheet, name: &str) -> f64 {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("no number in {name}"))
}

/// The text a sheet holds in the cell `name`.
pub fn txt(sheet: &Sheet, name: &str) -> String {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_else(|| panic!("no value in {name}"))
}

/// Whether two numbers are the same to a millionth.
pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Asserts two numbers are the same to a millionth.
#[track_caller]
pub fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1e-6, "{what}: {got}, wanted {want}");
}

/// One row of one Geometry section as its type and the points it names, taken to the shape's frame (a relative row's shares times the
/// size).
pub fn rows(sheet: &Sheet) -> Vec<(String, Vec<(f64, f64)>)> {
    let (w, h) = (num(sheet, "Width"), num(sheet, "Height"));
    let mut out = Vec::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        for row in section.rows.iter() {
            let kind = row.row_type.as_deref().unwrap_or("").to_owned();
            let get = |n: &str| row.cells.get(n).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
            let rel = kind.starts_with("Rel");
            let pairs: [(&str, &str); 3] = [("X", "Y"), ("A", "B"), ("C", "D")];
            let points = pairs.iter().filter_map(|(a, b)| Some((get(a)?, get(b)?))).map(|(x, y)| if rel { (x * w, y * h) } else { (x, y) }).collect();
            out.push((kind, points));
        }
    }
    out
}

/// The end points of every row of a shape, in page coordinates, through the poses of the groups it is in (outermost first).
pub fn page_ends(path: &[&Shape]) -> Vec<(f64, f64)> {
    let shape = path.last().expect("a shape");
    rows(&shape.sheet)
        .into_iter()
        .filter_map(|(_, p)| p.first().copied())
        .map(|p| path.iter().rev().fold(p, |at, s| Pose::of(&s.sheet).out(at)))
        .collect()
}

/// The characters of a shape's text.
pub fn text_of(shape: &Shape) -> String {
    let Some(text) = shape.text.as_ref() else { return String::new() };
    text.parts
        .iter()
        .filter_map(|p| match p {
            diacraft_doc::TextPart::Chars(c) => Some(c.to_string()),
            _ => None,
        })
        .collect()
}

/// A cell of row `ix` of the text section `section`.
pub fn row_num(sheet: &Sheet, section: &str, ix: u32, cell: &str) -> Option<f64> {
    sheet.sections.iter().find(|s| s.name.as_str() == section)?.rows.iter().find(|r| r.ix == Some(ix))?.cells.get(cell)?.value.as_ref()?.number()
}

/// A text cell of row `ix` of the section `section`.
pub fn row_txt(sheet: &Sheet, section: &str, ix: u32, cell: &str) -> Option<String> {
    sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == section)?
        .rows
        .iter()
        .find(|r| r.ix == Some(ix))?
        .cells
        .get(cell)?
        .value
        .as_ref()
        .map(|v| v.text().to_owned())
}

/// Every shape of the selection, groups before their members.
pub fn all_shapes(doc: &Document, page: u32) -> Vec<Shape> {
    fn walk(shape: &Shape, out: &mut Vec<Shape>) {
        out.push(shape.clone());
        for child in shape.children.iter() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    for s in doc.page(page).expect("the page").shapes.iter() {
        walk(s, &mut out);
    }
    out
}
