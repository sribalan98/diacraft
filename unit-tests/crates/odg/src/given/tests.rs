use super::*;
use crate::index::{PageSource, ReadCost};
use diacraft_doc::Page;

/// A group of this name in both its names, with these members.
fn group(id: u32, name: &str, members: Vec<Arc<Shape>>) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.name = Some(Arc::from(name));
    shape.name_u = Some(Arc::from(name));
    shape.children = ShapeList::from_vec(members);
    Arc::new(shape)
}

fn leaf(id: u32) -> Arc<Shape> {
    Arc::new(Shape::new(id))
}

fn drawing(shapes: Vec<Arc<Shape>>) -> Document {
    let mut page = Page::new(3, "One");
    page.shapes = ShapeList::from_vec(shapes);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

/// The names of the shapes of the first page that have members, in pre-order: `Name` and `NameU`.
fn names(doc: &Document) -> Vec<(u32, String, String)> {
    let text = |name: &Option<Arc<str>>| name.as_deref().unwrap_or_default().to_owned();
    let mut found = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).unwrap().shapes.iter().rev().cloned().collect();
    while let Some(shape) = stack.pop() {
        if !shape.children.is_empty() {
            found.push((shape.id, text(&shape.name), text(&shape.name_u)));
            stack.extend(shape.children.iter().rev().cloned());
        }
    }
    found
}

fn two(drawn: &str, given: &str) -> GivenName {
    GivenName { drawn: Arc::from(drawn), given: Arc::from(given) }
}

/// An index of the page 3 that says these names of its groups.
fn index(names: &[(u32, GivenName)]) -> ShapeIndex {
    let page = PageShapes::new(PageSource::Page(0)).with_page_id(3).with_given(names.iter().cloned().collect());
    ShapeIndex::from_pages(vec![page], ReadCost::default())
}

fn pair(id: u32, name: &str) -> (u32, String, String) {
    (id, name.to_owned(), name.to_owned())
}

#[test]
fn a_group_takes_the_name_it_is_to_be_drawn_with_at_any_depth_and_the_drawing_given_is_as_it_was() {
    let inner = group(5, "Engine", vec![leaf(6)]);
    let doc = drawing(vec![group(1, "Engine", vec![leaf(2)]), group(4, "Ship", vec![inner, leaf(7)])]);
    let said: GroupDrawn = Arc::new(HashMap::from([((3, 5), Arc::from("Engine_5"))]));
    let (renamed, found) = take(&doc, None, &said);
    assert_eq!(names(&renamed.unwrap()), [pair(1, "Engine"), pair(4, "Ship"), pair(5, "Engine_5")]);
    assert_eq!(found, Given::from([((3, 5), two("Engine_5", "Engine"))]));
    assert_eq!(names(&doc), [pair(1, "Engine"), pair(4, "Ship"), pair(5, "Engine")]);
}

#[test]
fn a_group_the_file_holds_under_another_name_takes_it_while_it_has_the_name_it_was_given() {
    let doc = drawing(vec![group(1, "Engine", vec![leaf(2)]), group(4, "Engine", vec![leaf(5)]), group(7, "Motor", vec![leaf(8)])]);
    let held = index(&[(4, two("Engine_4", "Engine")), (7, two("Engine_7", "Engine"))]);
    let (renamed, found) = take(&doc, Some(&held), &GroupDrawn::default());
    assert_eq!(names(&renamed.unwrap()), [pair(1, "Engine"), pair(4, "Engine_4"), pair(7, "Motor")], "a name changed since is the drawing's");
    assert_eq!(found, Given::from([((3, 4), two("Engine_4", "Engine"))]));
}

#[test]
fn a_drawing_whose_groups_have_one_name_each_is_not_copied() {
    let doc = drawing(vec![group(1, "Engine", vec![leaf(2)])]);
    let (renamed, found) = take(&doc, Some(&index(&[])), &GroupDrawn::default());
    assert!(renamed.is_none() && found.is_empty());
    // A name to draw that is the group's own is no other name.
    let said: GroupDrawn = Arc::new(HashMap::from([((3, 1), Arc::from("Engine"))]));
    let (renamed, found) = take(&doc, None, &said);
    assert!(renamed.is_none() && found.is_empty());
}

#[test]
fn the_names_the_groups_were_given_are_put_back_at_any_depth_and_only_where_the_group_was_drawn_so() {
    let mut shown = Shape::clone(&group(9, "Engine_9", vec![leaf(10)]));
    shown.name = Some(Arc::from("Shown"));
    let mut shapes = vec![group(4, "Ship", vec![group(5, "Engine_5", vec![leaf(6)])]), Arc::new(shown)];
    put_back(&mut shapes, &HashMap::from([(5, two("Engine_5", "Engine")), (9, two("Engine_9", "Engine")), (6, two("x", "y"))]));
    let doc = drawing(shapes);
    assert_eq!(names(&doc), [pair(4, "Ship"), pair(5, "Engine"), (9, "Shown".to_owned(), "Engine".to_owned())]);
    let inner = doc.pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap().children.get(0).unwrap().clone();
    assert!(inner.name_u.is_none(), "a shape with no members is no group");
}
