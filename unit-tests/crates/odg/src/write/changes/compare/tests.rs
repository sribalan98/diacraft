use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Sheet, Value};

use super::*;

pub(super) fn sheet(cells: &[(&str, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells {
        sheet.cells.insert(CellName::new(name), cell.clone());
    }
    sheet
}

pub(super) fn number(n: f64) -> Cell {
    Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text("0")))
}

/// The page's fields besides its shapes and its connections.
fn page_same(doc: &Page, base: &Page, steps: &mut u64) -> bool {
    page_fields_same(doc, base, &[], steps)
}

#[test]
fn a_length_is_off_by_rounding_only_when_both_are_finite_and_near() {
    assert!(rounded(1.0, 1.0 + 5e-10));
    assert!(!rounded(1.0, 1.001));
    assert!(rounded(1e7, 1e7 + 5e-3), "a large length is held to a part of its size");
    assert!(!rounded(1.0, f64::INFINITY));
    assert!(!rounded(f64::NAN, 1.0));
}

#[test]
fn the_page_unit_is_the_unit_its_width_cell_was_read_in() {
    let page = |unit: Option<&str>| {
        let mut page = Page::new(0, "p");
        let cell = Cell { unit: unit.map(Arc::from), ..Cell::new() };
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("PageWidth"), cell);
        page
    };
    let units =
        [(Some("MM"), LenUnit::Mm), (Some("IN"), LenUnit::In), (Some("PT"), LenUnit::Pt), (Some("P"), LenUnit::Pc), (Some("CM"), LenUnit::Cm)];
    for (unit, expected) in units {
        assert_eq!(page_unit(&page(unit)), expected, "{unit:?}");
    }
    assert_eq!(page_unit(&page(None)), LenUnit::Cm);
    assert_eq!(page_unit(&Page::new(0, "no width")), LenUnit::Cm, "a page with no width cell");
}

#[test]
fn a_recalculation_of_a_page_s_or_the_document_s_sheet_is_no_edit_and_a_changed_formula_or_constant_is() {
    // A cell with a formula is the same whatever the calculation made of it (its cached value); one without is the same by value.
    let formula = |f: &str, v: &str| Cell::read(Some(f), Some(v), None, None, &mut 1_000);
    let page = |cell: Cell| {
        let mut page = Page::new(0, "p");
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("PageScale"), cell);
        page
    };
    let (mut steps, base) = (0u64, page(formula("Width*2", "2")));
    assert!(page_same(&page(formula("Width*2", "9")), &base, &mut steps), "another cached value of the same formula");
    assert!(steps > 0, "what is compared is counted");
    assert!(!page_same(&page(formula("Width*3", "2")), &base, &mut steps), "another formula");
    assert!(!page_same(&page(number(2.0)), &base, &mut steps), "a formula taken away");
    assert!(page_same(&page(number(2.0)), &page(number(2.0)), &mut steps));
    assert!(!page_same(&page(number(3.0)), &page(number(2.0)), &mut steps), "a constant is the same only by its value");
    assert!(page_same(&page(Cell::constant(Value::from_text("2.0"))), &page(number(2.0)), &mut steps), "the same number written another way");
    // The document's sheet the same way.
    let doc = |cell: Cell| {
        let mut doc = Document::empty();
        Arc::make_mut(&mut doc.sheet).cells.insert(CellName::new("DocLangID"), cell);
        doc
    };
    assert!(own::sheet_same(&doc(formula("1+1", "2")).sheet, &doc(formula("1+1", "3")).sheet, &mut steps));
    assert!(!own::sheet_same(&doc(formula("1+2", "2")).sheet, &doc(formula("1+1", "2")).sheet, &mut steps));
    assert!(!own::sheet_same(&doc(number(2.0)).sheet, &doc(number(3.0)).sheet, &mut steps));
    // In a package the document's own cells are carried by DiaCraft's document file: no refusal of a save.
    assert!(document_same(&doc(number(2.0)), &doc(number(3.0)), false, &[], &mut steps, false));
    // A flat drawing has no document file: its cells are compared, a change of them is refused.
    assert!(document_same(&doc(formula("1+1", "2")), &doc(formula("1+1", "3")), true, &[], &mut steps, false));
    assert!(!document_same(&doc(formula("1+2", "2")), &doc(formula("1+1", "2")), true, &[], &mut steps, false));
    assert!(!document_same(&doc(number(2.0)), &doc(number(3.0)), true, &[], &mut steps, false));
}

#[test]
fn a_pose_is_the_same_by_value_or_by_number_and_by_every_cell() {
    let pose = |x: Cell, y: Cell| sheet(&[("PinX", x), ("PinY", y)]);
    let a = pose(number(1.0), number(2.0));
    assert!(pose_cells_same(&a, &a.clone()), "a sheet is the same as itself");
    assert!(pose_cells_same(&Sheet::default(), &Sheet::default()), "no pose cell in either");
    // The same number written another way is the same pose; another number is not, in either cell.
    let text = |t: &str| Cell::constant(Value::from_text(t));
    assert!(pose_cells_same(&a, &pose(text("1.0"), number(2.0))));
    assert!(pose_cells_same(&a, &pose(number(1.0), text("2.00"))));
    assert!(!pose_cells_same(&a, &pose(number(1.5), number(2.0))));
    assert!(!pose_cells_same(&a, &pose(number(1.0), number(2.5))));
    // A cell in one and not in the other, either way round.
    assert!(!pose_cells_same(&a, &sheet(&[("PinX", number(1.0))])));
    assert!(!pose_cells_same(&sheet(&[("PinX", number(1.0))]), &a));
    // A cell that is not a pose cell is no part of the comparison.
    assert!(pose_cells_same(&sheet(&[("Fill", number(1.0))]), &sheet(&[("Fill", number(2.0))])));
    // The same value under another formula is another pose.
    let formula = |f: &str| Cell::read(Some(f), Some("1"), None, None, &mut 1_000);
    assert!(pose_cells_same(&sheet(&[("PinX", formula("Width*0.5"))]), &sheet(&[("PinX", formula("Width*0.5"))])));
    assert!(!pose_cells_same(&sheet(&[("PinX", formula("Width*0.5"))]), &sheet(&[("PinX", formula("Width*0.25"))])));
}

#[test]
fn a_refusal_of_a_package_names_what_the_comparison_reads_though_the_title_changed_too() {
    let base = Document::empty();
    let mut doc = base.clone();
    doc.title = Arc::from("Another");
    doc.passthrough.push(0, diacraft_doc::RawNode::Text(Arc::from("x")));
    assert_eq!(document_difference(&doc, &base, false), "a change of the document's own fields (the elements of its root)");
}
