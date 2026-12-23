//! The part the relationship ids of a shape belong to ([`Shape::rel_source`]): what a copied page says of its shapes, and which names are taken for a part's.

use std::sync::Arc;

use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, Media, Page, Passthrough, RawAttrs, RawElement, RawNode, Shape};

const PART: &str = "/pages/page2.xml";

fn foreign(id: u32, ty: &str, read: bool) -> Shape {
    let picture = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"picture"[..]) };
    let data = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", ty)]),
        rel_id: Some(Arc::from("rId1")),
        picture: read.then(|| Arc::new(picture)),
        ..ForeignData::default()
    };
    Shape { foreign: Some(Arc::new(data)), ..Shape::new(id) }
}

/// A shape that keeps an element with, in it, an element whose attribute is `name`.
fn keeping(id: u32, name: &str) -> Shape {
    let element = |tag: &str, attrs: RawAttrs, children| RawElement { name: Arc::from(tag), attrs, children };
    let inner = element("Rel", RawAttrs::from_pairs([(name, "rId1")]), Vec::new());
    let outer = element("ForeignData", RawAttrs::new(), vec![RawNode::Element(inner)]);
    let mut shape = Shape::new(id);
    shape.passthrough = Passthrough::from_nodes(vec![diacraft_doc::Placed { after: 0, node: RawNode::Element(outer) }]);
    shape
}

fn page_of(part: Option<&str>, shapes: Vec<Shape>) -> Page {
    let mut page = Page::new(2, "Page");
    page.part_name = part.map(Arc::from);
    page.shapes = shapes.into_iter().map(Arc::new).collect();
    page
}

/// What the shapes of `page` say after it left its package, the members of a group after it.
fn said_after_leaving(mut page: Page) -> Vec<(u32, Option<String>)> {
    page.leave_package();
    page.shapes.walk().map(|(shape, _)| (shape.id, shape.rel_source().map(str::to_owned))).collect()
}

fn named(id: u32) -> (u32, Option<String>) {
    (id, Some(PART.to_owned()))
}

#[test]
fn each_shape_of_a_copied_page_that_relies_on_a_relationship_names_the_part_the_page_left() {
    let mut group = Shape::new(5);
    group.children = [foreign(6, "Object", true), Shape::new(7)].into_iter().map(Arc::new).collect();
    let page = page_of(Some(PART), vec![foreign(1, "Object", true), foreign(2, "Bitmap", false), keeping(3, "r:id"), keeping(4, "rel:id"), group]);
    let said = said_after_leaving(page);
    assert_eq!(said, [named(1), named(2), named(3), named(4), (5, None), named(6), (7, None)]);
}

#[test]
fn a_shape_that_relies_on_no_relationship_is_the_same_allocation_in_a_copied_page() {
    let shapes = vec![
        Shape::new(1),
        foreign(2, "Bitmap", true),
        foreign(3, "EnhMetaFile", true),
        keeping(4, "id"),
        keeping(5, "xmlns:id"),
        keeping(6, "r:name"),
    ];
    let mut page = page_of(Some(PART), shapes);
    let before = page.clone();
    page.leave_package();
    for (a, b) in before.shapes.iter().zip(page.shapes.iter()) {
        assert!(Arc::ptr_eq(a, b), "shape {}", a.id);
        assert!(b.ext.get().is_none(), "shape {} pays for a slot", b.id);
    }
}

#[test]
fn the_copy_of_a_copy_keeps_the_name_of_the_part_the_first_page_left() {
    let mut page = page_of(Some(PART), vec![foreign(1, "Object", true)]);
    page.leave_package();
    // A shape put on the copy since names none: the copy has no part whose rows its id could name.
    page.shapes.push(Arc::new(foreign(2, "Object", true)));
    assert_eq!(said_after_leaving(page), [named(1), (2, None)]);
}

#[test]
fn a_page_that_has_a_part_gives_its_own_name_to_a_shape_that_names_another() {
    let mut shape = foreign(1, "Object", true);
    shape.set_rel_source(Some("/pages/page9.xml"));
    assert_eq!(said_after_leaving(page_of(Some(PART), vec![shape])), [named(1)]);
}

#[test]
fn a_name_that_no_part_can_have_is_none() {
    let long = |bytes: usize| format!("/{}", "a".repeat(bytes - 1));
    for good in [PART, "/a", "/Ünï/côdé.xml", &long(1024)] {
        let mut shape = foreign(1, "Object", true);
        shape.set_rel_source(Some(good));
        assert_eq!(shape.rel_source(), Some(good));
    }
    for bad in [
        "",
        "/",
        "pages/page2.xml",
        "//page2.xml",
        "/pages/",
        "/pages//page2.xml",
        "/pages/..",
        "/pages/page2.",
        "\\a",
        "/a\\b",
        "/a\u{0}b",
        "/a\nb",
        &long(1025),
    ] {
        let mut shape = foreign(1, "Object", true);
        shape.set_rel_source(Some(bad));
        assert_eq!(shape.rel_source(), None, "{bad:?}");
        assert!(shape.ext.get().is_none(), "{bad:?} is held");
    }
    assert_eq!(said_after_leaving(page_of(Some("no part"), vec![foreign(1, "Object", true)])), [(1, None)]);
}

#[test]
fn a_name_is_replaced_and_taken_away_whole() {
    let mut shape = foreign(1, "Object", true);
    let plain = shape.clone();
    shape.set_rel_source(Some("/pages/page1.xml"));
    shape.set_rel_source(Some(PART));
    assert_eq!(shape.rel_source(), Some(PART));
    assert_eq!(shape.ext.get().map(|slot| slot.vsdx.0.len()), Some(1), "one name, the last");
    shape.tidy_rel_source();
    assert_eq!(shape.rel_source(), Some(PART), "the object is there still");
    let mut without = shape.clone();
    without.foreign = None;
    without.tidy_rel_source();
    assert_eq!(without, Shape::new(1), "the object went, and its name with it");
    shape.set_rel_source(None);
    assert_eq!(shape, plain);
}

#[test]
fn members_past_the_deepest_a_drawing_has_are_left_as_they_are() {
    let mut shape = foreign(1, "Object", true);
    for id in 2..=u32::try_from(MAX_SHAPE_DEPTH).unwrap() + 5 {
        let mut group = Shape::new(id);
        group.children = [Arc::new(shape)].into_iter().collect();
        shape = group;
    }
    let mut page = page_of(Some(PART), vec![shape, foreign(1000, "Object", true)]);
    page.leave_package();
    assert_eq!(page.shapes.iter().next_back().and_then(|s| s.rel_source()), Some(PART));
}
