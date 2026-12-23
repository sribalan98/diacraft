//! Documents of the format made from what a test is about, and what a test asks of the drawing they give.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Page, Row, RowKey, SectionKey, Shape, Sheet};
use diacraft_vdx::{Error, Limits, Report, read};

pub const CORE: &str = "http://schemas.microsoft.com/visio/2003/core"; // brand-ok: a namespace the format defines
pub const OLD: &str = "urn:schemas-microsoft-com:office:visio"; // brand-ok: a namespace the format defines
pub const VX: &str = "http://schemas.microsoft.com/visio/2006/extension"; // brand-ok: a namespace the format defines
pub const V14: &str = "http://schemas.microsoft.com/office/visio/2010/extension"; // brand-ok: a namespace the format defines
pub const V14_EARLY: &str = "http://schemas.microsoft.com/office/visio/2009/7/extension"; // brand-ok: a namespace the format defines
pub const ROOT: &str = "VisioDocument"; // brand-ok: the root element the format defines

/// What a read gave, as the tests ask for it.
pub struct Opened {
    pub doc: Document,
    pub report: Report,
}

impl Opened {
    pub fn page(&self) -> &Page {
        self.doc.pages.get(0).unwrap()
    }

    /// The shape at the top of the first page with this number.
    pub fn top(&self, id: u32) -> &Arc<Shape> {
        self.page().shapes.iter().find(|shape| shape.id == id).unwrap_or_else(|| panic!("no shape {id}"))
    }

    pub fn sheet(&self) -> &Sheet {
        &self.top(1).sheet
    }

    /// Holds the summary to these classes, counts and cases, and no other.
    #[track_caller]
    pub fn counted(&self, want: &[(&str, u64, &[&str])]) {
        let got: Vec<(&str, u64, Vec<&str>)> =
            self.report.notes.iter().map(|(class, noted)| (*class, noted.count, noted.cases.iter().map(String::as_str).collect())).collect();
        let mut want: Vec<(&str, u64, Vec<&str>)> = want.iter().map(|(class, count, cases)| (*class, *count, cases.to_vec())).collect();
        want.sort_unstable();
        assert_eq!(got, want);
    }
}

/// A document whose root holds `body`, in the core namespace.
pub fn document(body: &str) -> String {
    format!("<{ROOT} xmlns='{CORE}' xmlns:vx='{VX}' xmlns:v14='{V14}'>{body}</{ROOT}>")
}

/// A document of one page that holds `shapes`, with `parts` before it.
pub fn with_shapes(parts: &str, shapes: &str) -> String {
    document(&format!("{parts}<Pages><Page ID='0' NameU='P'><Shapes>{shapes}</Shapes></Page></Pages>"))
}

pub fn open_bytes(bytes: &[u8]) -> Result<Opened, Error> {
    read(bytes, &Limits::default()).map(|imported| {
        let (doc, report) = imported.into_parts();
        Opened { doc, report }
    })
}

/// Opens `xml`, which a test says opens.
pub fn open(xml: &str) -> Opened {
    open_bytes(xml.as_bytes()).unwrap_or_else(|error| panic!("{error}: {}", &xml[..xml.len().min(400)]))
}

/// Opens one page of `shapes`.
pub fn shapes(shapes: &str) -> Opened {
    open(&with_shapes("", shapes))
}

/// Opens one plain shape that holds `inside`.
pub fn shape(inside: &str) -> Opened {
    shapes(&format!("<Shape ID='1' Type='Shape'>{inside}</Shape>"))
}

/// The words of the refusal of `xml`, which a test says is refused.
pub fn refused(xml: &str) -> String {
    match open_bytes(xml.as_bytes()) {
        Ok(_) => panic!("opened: {}", &xml[..xml.len().min(400)]),
        Err(error) => error.to_string(),
    }
}

/// The row `key` of the section called `name`.
#[track_caller]
pub fn row<'s>(sheet: &'s Sheet, name: &str, key: &RowKey) -> &'s Arc<Row> {
    let section = sheet.section(&SectionKey::new(name, None)).unwrap_or_else(|| panic!("no section {name}"));
    section.row(key).unwrap_or_else(|| panic!("no row {key:?} in {name}"))
}

/// The text of a cell's value, `None` for a cell with none.
pub fn value(cell: Option<&Cell>) -> Option<&str> {
    cell.expect("the cell is there").value.as_ref().map(|value| value.text())
}

/// The text of a cell's own formula.
pub fn formula(cell: Option<&Cell>) -> Option<&str> {
    match &cell.expect("the cell is there").formula {
        diacraft_doc::FormulaSlot::Local(formula) => Some(&formula.source),
        _ => None,
    }
}
