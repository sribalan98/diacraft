use diacraft_color::Rgba;
use kurbo::{Cap, Join, Stroke};

use super::*;

/// What a line along `path`, 20 twips wide with round caps, covers.
fn covers(path: BezPath) -> Option<Rect> {
    let stroke = Stroke::new(20.0).with_caps(Cap::Round).with_join(Join::Round);
    let bbox = path.bounding_box().inflate(20.0, 20.0);
    let mut layer = Layer { area: Area::NotYet(Shape::Line(path, stroke)), under: Under::Solid(Rgba::BLACK), clips: Vec::new(), bbox };
    layer.area(&mut Budget::default()).unwrap().map(|(area, _)| area.bounding_box())
}

#[test]
fn a_line_that_goes_nowhere_covers_nothing() {
    let mut path = BezPath::new();
    path.move_to((100.0, 100.0));
    path.line_to((100.0, 100.0));
    path.move_to((200.0, 100.0));
    path.close_path();
    assert_eq!(covers(path.clone()), None);
    path.move_to((300.0, 100.0));
    path.line_to((400.0, 100.0));
    let area = covers(path).unwrap();
    assert!(area.x0 > 280.0 && area.x1 < 420.0, "the line that goes somewhere alone: {area:?}");
}
