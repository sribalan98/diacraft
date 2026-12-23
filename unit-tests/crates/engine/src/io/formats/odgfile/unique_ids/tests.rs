use super::*;

/// A shape with the ID given and the members given.
fn shape(id: u32, members: Vec<Shape>) -> Shape {
    Shape { children: members.into_iter().map(Arc::new).collect(), ..Shape::new(id) }
}

/// A drawing of one page for each list of shapes.
fn drawing(pages: Vec<Vec<Shape>>) -> Arc<Document> {
    let mut doc = Document::empty();
    for (at, shapes) in pages.into_iter().enumerate() {
        let id = u32::try_from(at).unwrap();
        doc.pages.push(Arc::new(Page { shapes: shapes.into_iter().map(Arc::new).collect(), ..Page::new(id, "Page") }));
    }
    Arc::new(doc)
}

/// The IDs of each page, a shape before its members.
fn ids(doc: &Document) -> Vec<Vec<u32>> {
    doc.pages.iter().map(|page| page.shapes.walk().map(|(shape, _)| shape.id).collect()).collect()
}

#[test]
fn the_first_shape_keeps_the_id_and_each_after_it_gets_one_no_shape_of_the_page_has() {
    let doc = drawing(vec![
        vec![shape(9, vec![shape(1, Vec::new())]), shape(1, Vec::new()), shape(4, Vec::new())],
        vec![shape(1, Vec::new()), shape(2, Vec::new())],
        vec![shape(5, vec![shape(5, vec![shape(5, Vec::new())])])],
    ]);
    let (mended, said) = settled(Arc::clone(&doc)).unwrap();
    assert_eq!(ids(&mended), [vec![9, 1, 10, 4], vec![1, 2], vec![5, 6, 7]]);
    assert!(said.unwrap().starts_with("3 shapes repeated the ID of another shape of the page and were given a new one"));
    // The page with no repeat is the page it was.
    assert!(Arc::ptr_eq(doc.pages.get(1).unwrap(), mended.pages.get(1).unwrap()));
    // What was mended has nothing to mend.
    let (again, said) = settled(Arc::clone(&mended)).unwrap();
    assert!(Arc::ptr_eq(&again, &mended) && said.is_none());
}

#[test]
fn a_deleted_members_marker_repeats_no_id_and_the_greatest_number_is_given_to_no_shape() {
    let marker = || Shape { del: true, ..Shape::new(u32::MAX) };
    let doc = drawing(vec![vec![shape(1, vec![marker(), marker()]), shape(2, vec![marker()])]]);
    let (same, said) = settled(Arc::clone(&doc)).unwrap();
    assert!(Arc::ptr_eq(&same, &doc) && said.is_none());
    // Past the last number a shape can have, the first free one is given.
    let last = u32::MAX - 1;
    let doc = drawing(vec![vec![shape(1, Vec::new()), shape(last, Vec::new()), shape(last, Vec::new()), shape(3, Vec::new()), shape(3, Vec::new())]]);
    let (mended, said) = settled(doc).unwrap();
    assert_eq!(ids(&mended), [vec![1, last, 2, 3, 4]]);
    assert!(said.unwrap().starts_with("2 shapes "));
}

#[test]
fn one_shape_is_told_of_as_one() {
    let (_, said) = settled(drawing(vec![vec![shape(7, Vec::new()), shape(7, Vec::new())]])).unwrap();
    assert!(said.unwrap().starts_with("1 shape repeated the ID of another shape of the page and was given a new one"));
}
