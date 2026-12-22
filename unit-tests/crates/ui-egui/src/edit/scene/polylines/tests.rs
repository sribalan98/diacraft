use super::*;
use crate::edit::scene::MAX_SHAPE_VERTICES;

/// The constructor of a polyline of `vertices` vertices.
fn polyline_text(vertices: usize) -> String {
    format!("POLYLINE(0,0{})", ",0.5,0.5".repeat(vertices))
}

/// A `PolylineTo` takes the vertices it reads from the shape's room and the page's, past what a shape's rows hold, and one past either is no polyline and takes none.
#[test]
fn a_polyline_is_read_while_its_shape_and_its_page_have_room_for_it() {
    let page = Polylines::new();
    let mut shape = MAX_SHAPE_VERTICES;
    assert_eq!(page.read(&polyline_text(3_000), &mut shape).map(|p| p.points.len()), Some(3_000), "more than a shape's rows may hold");
    assert_eq!((shape, page.vertices.get()), (MAX_SHAPE_VERTICES - 3_000, MAX_PAGE_VERTICES - 3_000));
    assert!(page.read(&polyline_text(shape + 1), &mut shape).is_none(), "past what the shape has left");
    assert_eq!(shape, MAX_SHAPE_VERTICES - 3_000, "and none of it is taken");
    page.vertices.set(10);
    let mut shape = MAX_SHAPE_VERTICES;
    assert!(page.read(&polyline_text(11), &mut shape).is_none(), "past what the page has left");
    assert!(page.read(&polyline_text(10), &mut shape).is_some());
    assert_eq!(page.vertices.get(), 0);
    assert!(
        Polylines::new().read("NURBS(1,2,3)", &mut 10).is_none() && Polylines::new().read("POLYLINE(0,0,1)", &mut 10).is_none(),
        "no constructor"
    );
}

/// A constructor too long for the vertices left is not looked at, and the page looks at no more bytes than it has.
#[test]
fn a_polyline_too_long_for_its_room_costs_a_look_at_its_length() {
    let page = Polylines::new();
    let mut shape = 4;
    assert!(page.read(&polyline_text(100_000), &mut shape).is_none());
    assert_eq!((page.bytes.get(), shape), (MAX_PAGE_CONSTRUCTOR_BYTES, 4), "no byte of it was looked at");
    // Short enough to look at, with more vertices than the room: its bytes are spent, and it is counted and not read.
    assert!(page.read(&polyline_text(5), &mut shape).is_none());
    assert_eq!(page.bytes.get(), MAX_PAGE_CONSTRUCTOR_BYTES - polyline_text(5).len());
    page.bytes.set(5);
    assert!(page.read(&polyline_text(1), &mut 10).is_none(), "the page has looked at all it looks at");
}
