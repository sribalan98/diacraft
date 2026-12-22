use super::super::*;
use crate::ext::docfile::tests::constant;
use crate::ext::docfile::tests::document;
use crate::ext::docfile::tests::native_page;
use crate::ext::docfile::tests::sheet_with;
use crate::write::Structure;
use diacraft_doc::Page;

/// What the reader rebuilt is bookkeeping: two reports are equal whatever it was.
#[test]
fn what_the_reader_rebuilt_is_no_part_of_what_two_reads_are_compared_by() {
    let one = Native::default();
    let other = Native { sheet: sheet_with(&[("A", "1")]), pages: vec![native_page(4, sheet_with(&[]))], styles: Vec::new(), ..Native::default() };
    assert_eq!(one, other);
}

/// The markup after a save has the model's value of each cell of the page's layout, a cell the model lacks taken out and one it has put in, and the
/// cells that are not the layout's as they were.
#[test]
fn the_native_markup_after_a_save_has_the_models_page_layout_cells_and_leaves_the_others() {
    let native = Native {
        sheet: Arc::default(),
        pages: vec![native_page(1, sheet_with(&[("PageWidth", "1"), ("PageHeight", "2"), ("DrawingScale", "5")]))],
        styles: Vec::new(),
        ..Native::default()
    };
    let doc = document(1, None, sheet_with(&[("PageWidth", "9"), ("PageLeftMargin", "3"), ("DrawingScale", "7")]));
    let after = native.after(&doc, &Structure::identity(1), &crate::write::Entries::default());
    let cells = &after.pages[0].sheet.cells;
    assert_eq!(cells.get("PageWidth"), Some(&constant("9")), "a changed layout cell is the model's");
    assert_eq!(cells.get("PageHeight"), None, "a layout cell the model lacks is gone");
    assert_eq!(cells.get("PageLeftMargin"), Some(&constant("3")), "a layout cell the model has is there");
    assert_eq!(cells.get("DrawingScale"), Some(&constant("5")), "a cell that is not the layout's is the markup's");
    // The same model makes no change, and the page keeps its id and universal name.
    let same = document(1, None, native.pages[0].sheet.clone());
    let kept = native.after(&same, &Structure::identity(1), &crate::write::Entries::default());
    assert_eq!(kept.pages[0].sheet, native.pages[0].sheet);
    // The page is read under the `ID` of its place, from 0, and under its name as its universal name.
    assert_eq!((kept.pages[0].id, kept.pages[0].name_u.clone()), (0, Some(Arc::from("P"))));
}

/// A page the save adds has no layer set of its own: it is read with the `Layer` rows of the document's, and with the other sections of the markup of the first page, and
/// not with the first page's own layer rows.
#[test]
fn a_page_added_is_read_with_the_documents_layer_rows_and_the_other_sections_of_the_first_page() {
    let section = |name: &str, del: bool| {
        let mut s = diacraft_doc::Section::new(name, None);
        s.del = del;
        Arc::new(s)
    };
    let key = |name: &str| diacraft_doc::SectionKey::new(name, None);
    // The first page: a section of another name, and layer rows of its own (`del` stands for which rows they are).
    let first = Arc::new(Sheet { sections: vec![section("User", false), section("Layer", false)], ..Sheet::default() });
    let mut native = Native { pages: vec![native_page(0, first)], ..Native::default() };
    let mut doc = document(0, None, sheet_with(&[]));
    doc.pages.push(Arc::new(Page::new(5, "New")));
    let structure = Structure { matched: vec![Some(0), None], template: Some(0), ..Structure::default() };
    // The document's layer rows differ from the first page's.
    native.new_page_layers = Some(section("Layer", true));
    let after = native.after(&doc, &structure, &crate::write::Entries::default());
    let sheet = &after.pages[1].sheet;
    assert_eq!(sheet.section(&key("Layer")), native.new_page_layers.as_ref(), "the page added has the document's rows");
    assert_eq!(sheet.section(&key("User")), Some(&section("User", false)), "and the other sections the first page's markup gives");
    assert_eq!(sheet.sections.len(), 2);
    assert_eq!(after.pages[0].sheet.section(&key("Layer")), Some(&section("Layer", false)), "the page that stays has its own");
    // A document whose layer set holds no row: the page added has none.
    native.new_page_layers = None;
    let after = native.after(&doc, &structure, &crate::write::Entries::default());
    assert_eq!(after.pages[1].sheet.sections, vec![section("User", false)]);
    // The same rows as the first page's: nothing to change.
    native.new_page_layers = Some(section("Layer", false));
    let after = native.after(&doc, &structure, &crate::write::Entries::default());
    assert_eq!(after.pages[1].sheet.sections, vec![section("User", false), section("Layer", false)]);
}
