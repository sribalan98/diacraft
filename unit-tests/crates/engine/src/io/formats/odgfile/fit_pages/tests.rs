//! The pages an `.odg` save is given: what each page an `.odg` has no form for is written as, and what is said of it.

use diacraft_doc::CellName;

use super::*;

const SIZE: [(&str, &str); 2] = [("PageWidth", "4"), ("PageHeight", "3")];

/// A page with the cells `cells`, each a name and its value as text.
fn page(id: u32, cells: &[(&str, &str)]) -> Page {
    let mut page = Page::new(id, &format!("Page-{id}"));
    let sheet = Arc::make_mut(&mut page.sheet);
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
    }
    page
}

/// A drawing of `pages` whose root style holds the cells `root`.
fn drawing(root: &[(&str, &str)], pages: Vec<Page>) -> Document {
    let mut doc = Document::new_blank();
    let sheet = Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(0).unwrap()).sheet);
    for (name, value) in root {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
    }
    doc.pages = diacraft_doc::SharedVec::from_vec(pages.into_iter().map(Arc::new).collect());
    doc
}

fn number(page: &Page, name: &str) -> Option<f64> {
    page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number())
}

fn size(page: &Page) -> (Option<f64>, Option<f64>) {
    (number(page, "PageWidth"), number(page, "PageHeight"))
}

#[test]
fn a_drawing_an_odg_can_hold_is_given_as_it_is() {
    let mut on = page(1, &SIZE);
    on.back_page = Some(2);
    let mut back = page(2, &SIZE);
    back.background = true;
    assert!(fit_pages(&drawing(&[], vec![on, back])).is_none());
}

/// The size a page shows is its own cell's, else its root style's, else the paper's at the page's scale; only the paper's is told.
#[test]
fn a_page_with_no_size_is_given_the_one_it_shows_or_the_papers() {
    for (what, root, cells, wanted, told) in [
        ("none", &[][..], &[][..], (8.5, 11.0), 1),
        ("the root style's", &SIZE[..], &[][..], (4.0, 3.0), 0),
        ("a width alone", &[][..], &[("PageWidth", "4")][..], (4.0, 11.0), 1),
        ("a width of its own and the root style's height", &SIZE[..], &[("PageWidth", "7")][..], (7.0, 3.0), 0),
        ("no lengths", &[][..], &[("PageWidth", "0"), ("PageHeight", "-3")][..], (8.5, 11.0), 1),
        ("words", &[][..], &[("PageWidth", "wide"), ("PageHeight", "3")][..], (8.5, 3.0), 1),
        ("at a scale", &[][..], &[("PageScale", "1"), ("DrawingScale", "12")][..], (102.0, 132.0), 1),
    ] {
        let fit = fit_pages(&drawing(root, vec![page(1, cells)])).unwrap_or_else(|| panic!("{what}: given as it is"));
        assert_eq!(size(fit.doc.pages.get(0).unwrap()), (Some(wanted.0), Some(wanted.1)), "{what}");
        assert_eq!(fit.words.len(), told, "{what}: {:?}", fit.words);
    }
}

/// A cell of the size keeps its formula and its unit.
#[test]
fn a_size_that_is_a_formula_keeps_it() {
    let mut one = page(1, &[("PageHeight", "3")]);
    Arc::make_mut(&mut one.sheet).cells.insert(CellName::new("PageWidth"), Cell::with_formula("PageHeight*2", None).with_unit("MM"));
    let fit = fit_pages(&drawing(&[], vec![one.clone()])).unwrap();
    let given = fit.doc.pages.get(0).unwrap().sheet.cell("PageWidth").unwrap().clone();
    assert_eq!((given.value.as_ref().and_then(Value::number), given.unit.as_deref()), (Some(6.0), Some("MM")));
    assert_eq!(given.formula, one.sheet.cell("PageWidth").unwrap().formula);
    assert_eq!(fit.words, Vec::<String>::new(), "it shows that size");
}

/// A margin and an orientation that are formulas with no saved value are given what they work out to.
#[test]
fn a_margin_that_is_a_formula_with_no_value_is_worked_out() {
    let mut one = page(1, &SIZE);
    let sheet = Arc::make_mut(&mut one.sheet);
    sheet.cells.insert(CellName::new("PageLeftMargin"), Cell::with_formula("PageWidth/8", None));
    sheet.cells.insert(CellName::new("PrintPageOrientation"), Cell::with_formula("1+1", None));
    let fit = fit_pages(&drawing(&[], vec![one])).unwrap();
    let given = fit.doc.pages.get(0).unwrap();
    assert_eq!(
        (number(given, "PageLeftMargin"), number(given, "PrintPageOrientation"), number(given, "PageTopMargin")),
        (Some(0.5), Some(2.0), None)
    );
    assert_eq!(fit.words, Vec::<String>::new());
}

#[test]
fn a_back_page_that_names_no_background_is_left_out() {
    let on =
        |id: u32, back: u32| Page { back_page: Some(back), raw: RawAttrs::from_pairs([("BackPage", "9"), ("ViewScale", "1")]), ..page(id, &SIZE) };
    let back = Page { background: true, ..page(5, &SIZE) };
    let itself = Page { background: true, ..on(6, 6) };
    let fit = fit_pages(&drawing(&[], vec![on(1, 9), on(2, 1), on(3, 5), on(4, 4), back, itself])).unwrap();
    assert_eq!(fit.doc.pages.iter().map(|page| page.back_page).collect::<Vec<_>>(), [None, None, Some(5), None, None, None]);
    let first = fit.doc.pages.get(0).unwrap();
    assert_eq!(first.raw.iter().collect::<Vec<_>>(), [("ViewScale", "1")]);
    assert_eq!(fit.words.len(), 1);
    assert!(fit.words[0].starts_with("4 pages of the drawing name a background page that the drawing does not have"), "{:?}", fit.words);
}

/// The page added is on the background page that no other is on, and has its size and scale.
#[test]
fn background_pages_alone_are_given_a_page() {
    let under = Page { background: true, ..page(1, &[("PageWidth", "9"), ("PageHeight", "9")]) };
    let over = Page { background: true, back_page: Some(1), ..page(2, &[("PageWidth", "4"), ("PageHeight", "3"), ("DrawingScale", "12")]) };
    let doc = drawing(&[], vec![under, over]);
    let fit = fit_pages(&doc).unwrap();
    assert_eq!(
        fit.doc.pages.iter().map(|page| (page.id, page.background, page.back_page)).collect::<Vec<_>>(),
        [(3, false, Some(2)), (1, true, None), (2, true, Some(1))]
    );
    let added = fit.doc.pages.get(0).unwrap();
    assert_eq!((&*added.name, size(added), number(added, "DrawingScale")), ("Page-3", (Some(4.0), Some(3.0)), Some(12.0)));
    assert!(added.shapes.is_empty());
    assert_eq!(fit.words.len(), 1);
    assert!(fit.words[0].contains("the file holds one page more, Page-3,"), "{:?}", fit.words);
    // The same drawing gives the same copy.
    assert!(fit_pages(&doc).is_some_and(|again| again.doc == fit.doc && again.words == fit.words));
}

/// All three at once: each is told once, and what comes of it needs no more.
#[test]
fn what_is_given_needs_nothing_more() {
    let lost = Page { background: true, back_page: Some(7), ..page(1, &[]) };
    let fit = fit_pages(&drawing(&[], vec![lost])).unwrap();
    assert_eq!(fit.words.len(), 3, "{:?}", fit.words);
    assert!(fit_pages(&fit.doc).is_none());
}

/// A drawing with no page is given one.
#[test]
fn a_drawing_with_no_page_is_given_one() {
    let fit = fit_pages(&drawing(&[], Vec::new())).unwrap();
    assert_eq!(fit.doc.pages.iter().map(|page| (page.id, page.back_page)).collect::<Vec<_>>(), [(1, None)]);
}
