use serde_json::json;

use super::super::pin_place;
use super::*;

#[test]
fn the_answer_of_shape_placement_is_read_for_a_box_and_for_a_line() {
    let answer = json!({"page": 1, "units_per_inch": 1.0, "shapes": [
        {"id": 2, "name": "Rectangle.2", "one_d": false, "group": false, "x": 5.0, "y": 7.0, "width": 1.5, "height": 1.0, "angle": 30.0,
         "pin": {"x": 0.75, "y": 0.5}, "pin_at": "center", "flip_x": false, "flip_y": false},
        {"id": 7, "name": "Dynamic connector.7", "one_d": true, "group": false, "x": 3.0, "y": 7.0, "width": 2.0, "height": 0.0, "angle": 0.0,
         "pin": {"x": 1.0, "y": 0.0}, "pin_at": null, "flip_x": false, "flip_y": false,
         "begin": {"x": 2.0, "y": 7.0, "glued": {"id": 1, "point": 3}}, "end": {"x": 4.0, "y": 7.0, "glued": null}, "length": 2.0}
    ]});
    let read = Placements::read(&answer).unwrap();
    assert_eq!(read.shapes.len(), 2);
    assert_eq!(read.shapes[0].name, "Rectangle.2");
    assert_eq!(pin_place(&read.shapes[0]), Some(4), "the centre is the fifth place");
    assert!(pin_place(&read.shapes[1]).is_none(), "a line has none");
    let line = &read.shapes[1];
    assert_eq!(line.begin.as_ref().unwrap().glued_to, Some(1));
    assert_eq!(line.end.as_ref().unwrap().glued_to, None);
    assert_eq!(line.length, Some(2.0));
    assert!(Placements::read(&json!({"shapes": [{"id": 1}]})).is_none(), "an entry without its numbers is not read");
    assert!(Placements::read(&json!({})).is_none());
}

#[test]
fn a_custom_pin_is_at_none_of_the_nine_places() {
    let mut place =
        Placements::read(&json!({"shapes": [{"id": 1, "x": 1.0, "y": 1.0, "width": 1.0, "height": 1.0, "angle": 0.0, "pin_at": "custom"}]}))
            .unwrap()
            .shapes
            .remove(0);
    assert_eq!(pin_place(&place), None);
    place.pin_at = Some("bottom-right".to_owned());
    assert_eq!(pin_place(&place), Some(8));
}
