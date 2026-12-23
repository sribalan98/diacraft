//! A `.vsdx` save writes the `DATETIME` formula beside a Shape Data date. Every file is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Row};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use crate::read_ok;
use crate::write::model::model_writer::{model_write, parts};

const PAGE: &str = "/visio/pages/page1.xml"; // brand-ok: a part name the format defines

/// A date row: the value in `V`, with the unit `DATE` and, when given, a formula.
fn date_row(name: &str, value: &str, formula: Option<&str>) -> String {
    let f = formula.map_or(String::new(), |f| format!(r#" F="{f}""#));
    format!(r#"<Row N="{name}"><Cell N="Value" V="{value}" U="DATE"{f}/><Cell N="Label" V="{name}" U="STR"/><Cell N="Type" V="5"/></Row>"#)
}

/// A page whose shape 3 holds Shape Data of a date at midnight, a date at noon, a date with a formula of its own, a text and a date never set.
fn package() -> Vec<u8> {
    let rows = [
        date_row("Due", "2026-03-04T00:00:00", None),
        date_row("Noon", "2026-03-04T12:00:00", None),
        date_row("Own", "2026-03-04T00:00:00", Some("NOW()")),
        r#"<Row N="Plain"><Cell N="Value" V="x" U="STR"/><Cell N="Type" V="0"/></Row>"#.to_owned(),
        r#"<Row N="Unset"><Cell N="Value" V="0"/><Cell N="Type" V="5"/></Row>"#.to_owned(),
    ]
    .concat();
    let inner = format!(r#"<Section N="Property">{rows}</Section>"#);
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape(3, &inner))).build()
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), ..WriteOptions::default() }
}

/// A save into the file `original`.
fn save_into(doc: &Document, original: &[u8]) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &options()).unwrap()
}

/// The `Value` cell of the Property row `name` of shape 3.
fn value_cell(doc: &Document, name: &str) -> Cell {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 3).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Property").unwrap();
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no row {name}"));
    row.cells.get("Value").unwrap().clone()
}

/// The cell as `(value, unit, formula)` of text.
fn shown(cell: &Cell) -> (String, String, Option<String>) {
    (cell.value.as_ref().unwrap().text().to_owned(), cell.unit.as_deref().unwrap_or_default().to_owned(), cell.formula.text().map(str::to_owned))
}

/// Puts a date constant in the `Value` cell of row `name`, the way a pick, an entry or a refresh writes one.
fn put_date(doc: &mut Document, name: &str, value: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|s| s.id == 3).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Property").map(Arc::make_mut).unwrap();
    let cell = Cell::read(None, Some(value), Some("DATE"), None, &mut 0);
    match section.rows.iter_mut().find(|r| r.name.as_deref() == Some(name)) {
        Some(row) => {
            Arc::make_mut(row).cells.insert("Value".into(), cell);
        }
        None => {
            let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
            row.cells.insert("Value".into(), cell);
            section.rows.push(Arc::new(row));
        }
    }
}

fn page_text(written: &Written) -> String {
    String::from_utf8(parts(&written.bytes)[PAGE].clone()).unwrap()
}

#[test]
fn drs_v11_a_date_constant_is_written_with_its_datetime_formula_and_reads_back_as_the_same_date() {
    let (doc, _) = read_ok(&package());
    let written = model_write(&doc, false);
    let (back, _) = read_ok(&written.bytes);
    let date = |value: &str, formula: &str| (value.to_owned(), "DATE".to_owned(), Some(formula.to_owned()));
    assert_eq!(shown(&value_cell(&back, "Due")), date("2026-03-04T00:00:00", "DATETIME(46085)"));
    assert_eq!(shown(&value_cell(&back, "Noon")), date("2026-03-04T12:00:00", "DATETIME(46085.5)"));
    assert_eq!(shown(&value_cell(&back, "Own")), date("2026-03-04T00:00:00", "NOW()"), "a formula of its own is kept");
    assert_eq!(shown(&value_cell(&back, "Plain")), ("x".to_owned(), "STR".to_owned(), None), "a text has none");
    assert_eq!(shown(&value_cell(&back, "Unset")), ("0".to_owned(), String::new(), None), "a date never set has none");
}

#[test]
fn a_save_into_a_file_leaves_the_date_cells_it_does_not_touch_as_they_were_read() {
    let original = package();
    let (doc, _) = read_ok(&original);
    let written = save_into(&doc, &original);
    assert_eq!(parts(&written.bytes)[PAGE], parts(&original)[PAGE], "no change, no write");
    // A change of one date writes the page again, and the cell of that date alone gets a formula.
    let mut edited = doc.clone();
    put_date(&mut edited, "Due", "2026-03-06T00:00:00");
    let written = save_into(&edited, &original);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(shown(&value_cell(&back, "Due")).2.as_deref(), Some("DATETIME(46087)"));
    assert_eq!(shown(&value_cell(&back, "Noon")).2, None, "a cell the save did not write");
}

#[test]
fn a_date_that_is_picked_or_refreshed_over_another_is_written_with_its_own_formula() {
    let original = package();
    let (mut doc, _) = read_ok(&original);
    put_date(&mut doc, "Due", "2026-03-05T00:00:00");
    put_date(&mut doc, "Own", "2026-03-10T18:00:00");
    put_date(&mut doc, "Added", "2026-03-04T12:00:00");
    let written = save_into(&doc, &original);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(shown(&value_cell(&back, "Due")).2.as_deref(), Some("DATETIME(46086)"));
    assert_eq!(shown(&value_cell(&back, "Own")).2.as_deref(), Some("DATETIME(46091.75)"), "an entered value replaces the formula before it");
    assert_eq!(shown(&value_cell(&back, "Added")).2.as_deref(), Some("DATETIME(46085.5)"), "a row the edit added");
    assert_eq!(shown(&value_cell(&back, "Noon")).2, None, "a cell the edit did not touch");
    // The file written so holds a formula, and a later edit of the value writes over it.
    let (mut again, _) = read_ok(&written.bytes);
    put_date(&mut again, "Due", "2026-04-01T00:00:00");
    let saved = save_into(&again, &written.bytes);
    let (last, _) = read_ok(&saved.bytes);
    assert_eq!(shown(&value_cell(&last, "Due")), ("2026-04-01T00:00:00".to_owned(), "DATE".to_owned(), Some("DATETIME(46113)".to_owned())));
    assert!(!page_text(&saved).contains("DATETIME(46086)"), "the formula before it is gone");
}

#[test]
fn a_date_before_the_epoch_counts_its_time_of_day_away_from_zero() {
    let original = package();
    let (mut doc, _) = read_ok(&original);
    put_date(&mut doc, "Due", "1899-12-29T06:00:00");
    put_date(&mut doc, "Noon", "1899-12-30T12:00:00");
    let written = save_into(&doc, &original);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(shown(&value_cell(&back, "Due")).2.as_deref(), Some("DATETIME(-1.25)"));
    assert_eq!(shown(&value_cell(&back, "Noon")).2.as_deref(), Some("DATETIME(0.5)"));
}
