use diacraft_doc::Owner;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// CodeRabbit s6-18 #17: the side that faces a way is the side whose outward normal points that way, not the side whose middle lies furthest that way. A long box
/// turned by 30 degrees has the middle of an end further up the page than the middle of its top, and still faces up with its top.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the four sides are numbered from 0 to 3, below u32")]
fn the_side_that_faces_a_way_is_chosen_by_its_normal_and_not_by_where_its_middle_lies() {
    let turned = ShapeBuilder::new(1)
        .cell("PinX", "10")
        .cell("PinY", "10")
        .cell("Width", "20")
        .cell("Height", "2")
        .cell("LocPinX", "10")
        .cell("LocPinY", "1")
        .cell("Angle", "0.5235987755982988");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(turned)).build();
    let reader = Reader::new(&doc);
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    let [c0, c1, c2, c3] = reader.corners(&at);
    let middle = |p: P, q: P| ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
    // The middles of the bottom, right, top and left sides, in that order, numbered as the points.
    let sides = [middle(c0, c1), middle(c1, c2), middle(c2, c3), middle(c3, c0)];
    let anchors: Vec<Anchor> = sides
        .iter()
        .enumerate()
        .map(|(i, at)| Anchor { glue: Some(EndGlue::Point { shape: 1, index: i as u32 }), at: *at, side: None, taken: false, new_row: None })
        .collect();
    for (way, side) in [(Dir::Up, 2), (Dir::Down, 0), (Dir::Right, 1), (Dir::Left, 3)] {
        let chosen = at_middle(&reader, &at, &anchors, way).unwrap();
        assert_eq!(chosen.glue, Some(EndGlue::Point { shape: 1, index: side }), "{way:?}: {sides:?}");
    }
}
