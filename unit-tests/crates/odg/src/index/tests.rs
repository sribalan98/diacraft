use super::*;
use diacraft_doc::Page;

/// The native value of a cell the file carries is the fingerprint of the constant it says, so a caller that would replace a formula with
/// the constant it works out to can ask whether the file already says that value.
#[test]
fn a_native_cell_is_the_constant_its_fingerprint_rests_on() {
    use crate::ext::fingerprint::cell_fp;
    use crate::ext::tier3::Natives;
    use diacraft_doc::Cell;
    let constant = Cell::read(None, Some("#112233"), None, None, &mut 1_000);
    let other = Cell::read(None, Some("#445566"), None, None, &mut 1_000);
    let mut page = PageShapes::new(PageSource::Page(0));
    page.note_natives(
        1,
        Natives { cells: [("FillForegnd".to_owned(), cell_fp("FillForegnd", Some(&constant)))].into_iter().collect(), ..Natives::default() },
    );
    assert!(page.native_cell_is(1, "FillForegnd", &constant), "the file says the value");
    assert!(!page.native_cell_is(1, "FillForegnd", &other), "another value is not the file's");
    assert!(!page.native_cell_is(1, "LineColor", &constant), "a cell the file does not carry is not the file's");
    assert!(!page.native_cell_is(2, "FillForegnd", &constant), "a shape the index does not hold is not the file's");
}

/// The model's page a save holds is compared by the page it is: two saved pages are the same when they are the one page, and not when they only
/// read alike (a comparison by value would be a walk of the page, and an index is compared in tests and in the writer's own checks).
#[test]
fn a_saved_page_is_the_same_page_only_when_it_is_the_one_the_save_was_given() {
    let page = Arc::new(Page::new(0, "p"));
    let same = PageShapes::new(PageSource::Page(0)).with_saved(Arc::clone(&page));
    assert_eq!(same, PageShapes::new(PageSource::Page(0)).with_saved(Arc::clone(&page)));
    assert_ne!(same, PageShapes::new(PageSource::Page(0)).with_saved(Arc::new(Page::new(0, "p"))), "another page that reads alike");
    assert_ne!(same, PageShapes::new(PageSource::Page(0)), "no saved page is not a saved page");
    assert!(PageShapes::new(PageSource::Page(0)).saved().is_none() && same.saved().is_some_and(|p| Arc::ptr_eq(p, &page)));
}

/// An index that does not say which page each entry is (an entry made without an `ID`) is read by place, and one that does is aligned to the pages' `ID`s: the entry of each,
/// and an empty entry for a page it lacks.
#[test]
fn an_index_is_aligned_to_the_ids_of_the_pages_only_when_it_says_which_page_each_entry_is() {
    let entry = |id: Option<u32>| match id {
        Some(id) => PageShapes::new(PageSource::Page(0)).with_page_id(id),
        None => PageShapes::new(PageSource::Page(0)),
    };
    let mut without = ShapeIndex::default();
    without.push(entry(None));
    without.push(entry(Some(5)));
    assert!(without.aligned_to(&[5, 6]).is_none(), "one entry without an ID: by place");
    let mut with = ShapeIndex::default();
    with.push(entry(Some(5)));
    with.push(entry(Some(6)));
    assert!(with.aligned_to(&[5, 6]).is_none(), "already as the IDs say");
    let aligned = with.aligned_to(&[6]).expect("a page taken away");
    assert_eq!((aligned.pages(), aligned.page(0).and_then(PageShapes::page_id)), (1, Some(6)));
    let aligned = with.aligned_to(&[6, 9, 5]).expect("a page added and the order changed");
    let ids: Vec<Option<u32>> = (0..3).map(|k| aligned.page(k).and_then(PageShapes::page_id)).collect();
    assert_eq!(ids, [Some(6), Some(9), Some(5)]);
    // The largest number is an `ID` like any other (it stood for "no ID").
    let mut top = ShapeIndex::default();
    top.push(entry(Some(u32::MAX)));
    assert_eq!(top.page(0).and_then(PageShapes::page_id), Some(u32::MAX));
    assert!(top.aligned_to(&[u32::MAX]).is_none(), "already as the IDs say");
    let aligned = top.aligned_to(&[1, u32::MAX]).expect("a page added before it");
    assert_eq!((0..2).map(|k| aligned.page(k).and_then(PageShapes::page_id)).collect::<Vec<_>>(), [Some(1), Some(u32::MAX)]);
    // Two entries of one `ID`: the first is the page's.
    let mut twice = ShapeIndex::default();
    twice.push(PageShapes::new(PageSource::Page(3)).with_page_id(1));
    twice.push(PageShapes::new(PageSource::Page(4)).with_page_id(1));
    let aligned = twice.aligned_to(&[1, 2]).expect("another page");
    assert_eq!(aligned.page(0).map(|p| p.source), Some(PageSource::Page(3)));
}

/// The corners of the route the file holds of a connector a save kept, by the connector's `ID`: kept exactly (bits, so a value that is no
/// round number comes back as it went in), none for a connector with none, replaced as a whole by another set, and carried by a clone of the page.
#[test]
fn the_routes_a_save_kept_are_held_by_connector_exactly_and_go_with_a_clone_of_the_page() {
    let odd = (0.1 + 0.2, std::f64::consts::PI);
    let page = PageShapes::new(PageSource::Page(0));
    assert_eq!((page.kept_route(1), page.kept_route_ids().count()), (None, 0));
    let page = page.with_kept_routes(HashMap::from([(1, vec![odd, (-0.0, 1.0e-300)]), (7, vec![(2.0, 3.0)])]));
    assert_eq!(page.kept_route(1), Some(vec![odd, (-0.0, 1.0e-300)]));
    assert_eq!(page.kept_route(7), Some(vec![(2.0, 3.0)]));
    assert_eq!(page.kept_route(2), None);
    let mut ids: Vec<u32> = page.kept_route_ids().collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 7]);
    assert_eq!(page.clone().kept_route(7), Some(vec![(2.0, 3.0)]), "a clone holds them");
    assert_eq!(page, page.clone());
    let other = page.clone().with_kept_routes(HashMap::from([(7, vec![(2.0, 3.0)])]));
    assert_ne!(other, page, "a page that holds other routes is another page");
    assert_eq!(other.kept_route(1), None, "a set replaces the one before it");
}
