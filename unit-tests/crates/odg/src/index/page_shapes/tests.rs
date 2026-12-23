use super::super::*;

/// The natives of a shape are kept in the map of their own, or, when they are no more than the fingerprint of `draw:name`, as that fingerprint alone (eight bytes for
/// each shape of a drawing); either way the shape's natives are what was noted, the first of an `ID` wins, and a shape with none has none.
#[test]
fn natives_are_kept_whole_or_as_the_fingerprint_of_the_name_alone() {
    use crate::ext::fingerprint::{name_fp, text_fp};
    use crate::ext::tier3::Natives;
    let name_only = Natives { name: Some(name_fp(Some("a"))), ..Natives::default() };
    let whole = Natives { name: Some(name_fp(Some("b"))), text: Some(text_fp("t")), ..Natives::default() };
    let mut page = PageShapes::new(PageSource::Page(0));
    page.note_natives(1, name_only.clone());
    page.note_natives(2, whole.clone());
    assert_eq!((page.names.len(), page.natives.len()), (1, 1), "the name alone in its map, the rest in the other");
    assert!(page.names.contains_key(&1) && page.natives.contains_key(&2));
    assert_eq!((page.natives(1), page.natives(2), page.natives(3)), (Some(name_only.clone()), Some(whole.clone()), None));
    // The first note of an `ID` stands.
    page.note_natives(1, Natives { name: Some(name_fp(Some("other"))), ..Natives::default() });
    page.note_natives(2, name_only.clone());
    assert_eq!((page.natives(1), page.natives(2)), (Some(name_only), Some(whole)));
    // Natives with no name are not "the name alone".
    let nameless = Natives { text: Some(text_fp("t")), ..Natives::default() };
    page.note_natives(4, nameless.clone());
    assert_eq!((page.names.len(), page.natives(4)), (1, Some(nameless)));
}

#[test]
fn shape_colour_records_follow_the_sheet_and_surviving_shapes() {
    use diacraft_doc::{Cell, CellAddr, FormulaSlot, Sheet};

    const LINE: &str = "LineColor";
    const FILL: &str = "FillForegnd";
    const LITERAL: &str = "#123456";
    const EXPRESSION: &str = "RGB(18,52,86)";
    let sheet = |line: Option<Cell>, fill: Option<Cell>| {
        let mut sheet = Sheet::default();
        for (name, cell) in [(LINE, line), (FILL, fill)] {
            if let Some(cell) = cell {
                sheet.set_cell(&CellAddr::direct(name), cell).unwrap();
            }
        }
        sheet
    };
    let local = |source| Some(Cell::with_formula(source, None));
    let check = |page: &PageShapes, id, name, expected: Option<&str>| {
        for source in [LITERAL, EXPRESSION] {
            let probe = Cell::with_formula(source, None);
            assert_eq!(page.matches_shape_colour_formula(id, name, &probe), expected == Some(source), "{id} {name} {source}");
        }
        assert!(!page.matches_shape_colour_formula(id, name, &Cell::inherited(None)));
    };
    let charge = |_: usize| Ok::<(), ()>(());
    let mut original = PageShapes::new(PageSource::Page(0));
    original.note(1, 7);
    original.note(2, 11);
    original.note_shape_colour_formulas(7, &sheet(local(LITERAL), local(EXPRESSION)), charge).unwrap();
    original.note_shape_colour_formulas(11, &sheet(local(EXPRESSION), local(LITERAL)), charge).unwrap();
    check(&original, 7, LINE, Some(LITERAL));
    check(&original, 7, FILL, Some(EXPRESSION));
    check(&original, 11, LINE, Some(EXPRESSION));
    check(&original, 11, FILL, Some(LITERAL));

    // Clearing a single line by any non-local slot (or a missing cell) leaves the fill and the second shape alone.
    for cleared in [None, Some(Cell::new()), Some(Cell::inherited(None)), Some(Cell { formula: FormulaSlot::NoFormula, ..Cell::new() })] {
        let mut old = original.clone();
        old.note_shape_colour_formulas(7, &sheet(cleared, local(EXPRESSION)), charge).unwrap();
        check(&old, 7, LINE, None);
        check(&old, 7, FILL, Some(EXPRESSION));
        check(&old, 11, LINE, Some(EXPRESSION));
        check(&old, 11, FILL, Some(LITERAL));

        for (keep_first, keep_second) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut next = PageShapes::new(PageSource::Page(0));
            if keep_second {
                next.note(1, 11);
            }
            if keep_first {
                next.note(1 + u32::from(keep_second), 7);
            }
            next.keep_shape_colour_formulas(&old, charge).unwrap();
            check(&next, 7, LINE, None);
            check(&next, 7, FILL, keep_first.then_some(EXPRESSION));
            check(&next, 11, LINE, keep_second.then_some(EXPRESSION));
            check(&next, 11, FILL, keep_second.then_some(LITERAL));
        }
    }
}

/// Exercise two simultaneously recorded shapes with different rows and a third, unrecorded ID.
#[test]
fn run_colour_lookup_separates_two_recorded_shapes() {
    use std::sync::Arc;

    let mut page = PageShapes::new(PageSource::Page(0));
    page.run_colour_rows.insert(7, Arc::from([(None, Some(3)), (Some(0), None)]));
    page.run_colour_rows.insert(11, Arc::from([(None, Some(0))]));

    for shape in [7, 11, 19] {
        for section in [None, Some(0), Some(1)] {
            for row in [None, Some(0), Some(1), Some(3), Some(u32::MAX)] {
                let expected = matches!((shape, section, row), (7, None, Some(3)) | (7, Some(0), None) | (11, None, Some(0)));
                assert_eq!(page.has_run_colour_formula(shape, section, row), expected, "shape {shape}, section {section:?}, row {row:?}");
            }
        }
    }
}

#[test]
fn the_parts_a_save_works_out_make_the_index_that_noting_them_makes() {
    let made = PageShapes::from_parts(PageSource::Page(0), [(7, 1)].into(), vec![2], 2, 7);
    let mut noted = PageShapes::new(PageSource::Page(0));
    noted.note(1, 7);
    noted.note_marker(2);
    assert_eq!(made, noted);
}
