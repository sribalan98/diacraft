use diacraft_engine::formatting::Rgb;
use serde_json::json;

use super::*;

fn stop(position: f64, colour: Rgb) -> StopLook {
    StopLook { position, colour, transparency: 0.0 }
}

fn params(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

fn edit(v: Value) -> StopEdit {
    StopEdit::read(&params(v)).unwrap()
}

#[test]
fn a_stop_added_goes_in_the_widest_gap_in_the_colour_between_its_neighbours_and_is_the_one_selected() {
    let held = [stop(0.0, Rgb(255, 0, 0)), stop(0.2, Rgb(0, 255, 0)), stop(1.0, Rgb(0, 0, 255))];
    let (list, selected) = edit_stops(&held, 0, &edit(json!({"add_stop": true}))).unwrap();
    assert_eq!(list.len(), 4);
    assert_eq!((list[2].position, list[2].colour), (0.6, Rgb(0, 127, 127)), "between the green at 0.2 and the blue at 1");
    assert_eq!(selected, 2);
}

#[test]
fn a_stop_moved_past_another_is_still_the_one_selected() {
    let held = [stop(0.0, Rgb(255, 0, 0)), stop(0.5, Rgb(0, 255, 0)), stop(1.0, Rgb(0, 0, 255))];
    let (list, selected) = edit_stops(&held, 0, &edit(json!({"stop_position": 0.75}))).unwrap();
    assert_eq!(list[0].colour, Rgb(0, 255, 0));
    assert_eq!((list[1].colour, selected), (Rgb(255, 0, 0), 1), "the red one moved past the green, and it is still the stop selected");
}

#[test]
fn a_gradient_keeps_two_stops_and_at_most_ten() {
    let two = [stop(0.0, Rgb(0, 0, 0)), stop(1.0, Rgb(255, 255, 255))];
    assert!(edit_stops(&two, 0, &edit(json!({"remove_stop": true}))).unwrap_err().contains("at least 2"));
    let ten: Vec<StopLook> = (0..10).map(|i| stop(f64::from(i) / 9.0, Rgb(0, 0, 0))).collect();
    assert!(edit_stops(&ten, 0, &edit(json!({"add_stop": true}))).unwrap_err().contains("at most 10"));
    let three = [stop(0.0, Rgb(0, 0, 0)), stop(0.5, Rgb(9, 9, 9)), stop(1.0, Rgb(255, 255, 255))];
    let (list, selected) = edit_stops(&three, 2, &edit(json!({"remove_stop": true}))).unwrap();
    assert_eq!((list.len(), selected), (2, 1), "the last stop went and the one before it is the one selected");
}

#[test]
fn a_stop_edit_refuses_what_is_not_a_colour_or_a_place_in_words() {
    assert!(StopEdit::read(&params(json!({"stop_color": "red"}))).unwrap_err().contains("#3C78D8"));
    assert!(StopEdit::read(&params(json!({"stop_position": 1.5}))).unwrap_err().contains("from 0 to 1"));
    assert!(StopEdit::read(&params(json!({"stop_transparency": -1}))).unwrap_err().contains("0 to 100"));
}

#[test]
fn hundredths_of_a_percent_are_whole_numbers_that_compare() {
    assert_eq!(hundredths(35.0), 3500);
    assert_eq!(hundredths(0.005 * 100.0), 50);
    assert_eq!(hundredths(f64::NAN), 0);
}

#[test]
fn a_gradient_is_linear_between_its_stops_and_the_nearest_stop_beyond_them() {
    let g = GradientLook {
        dir: 0,
        angle: 90.0,
        rotate_with_shape: true,
        stops: vec![stop(0.25, Rgb(0, 0, 0)), StopLook { position: 0.75, colour: Rgb(200, 100, 0), transparency: 50.0 }],
    };
    assert_eq!(gradient_colour_at(&g, 0.0), (0, 0, 0, 255), "before the first stop it is the first");
    assert_eq!(gradient_colour_at(&g, 0.5), (100, 50, 0, 192), "half way between, opacity too");
    assert_eq!(gradient_colour_at(&g, 1.0), (200, 100, 0, 128), "after the last stop it is the last");
    assert_eq!(gradient_colour_at(&GradientLook { stops: Vec::new(), ..g }, 0.5), (0, 0, 0, 0));
}
