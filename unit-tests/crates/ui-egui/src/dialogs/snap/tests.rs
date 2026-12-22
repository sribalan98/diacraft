use super::*;
use crate::test_support::dialogs::boxed_options;

#[test]
fn the_dialog_has_a_box_for_every_option_but_the_dynamic_grid_and_none_twice() {
    let mut boxed = boxed_options();
    let n = boxed.len();
    boxed.sort_unstable();
    boxed.dedup();
    assert_eq!(boxed.len(), n, "an option has two boxes");
    let mut all: Vec<&str> = OPTIONS.iter().map(|o| o.name).filter(|n| *n != "dynamic_grid").collect();
    all.sort_unstable();
    assert_eq!(boxed, all);
}

#[test]
fn ok_sends_only_what_was_changed() {
    let mut d = SnapDialog::new(SnapTab::General, SnapSettings::default());
    assert!(d.params().is_empty());
    d.toggle("grid");
    d.toggle("glue");
    d.toggle("ext_isometric");
    assert_eq!(Value::Object(d.params()), json!({"grid": false, "glue": false, "ext_isometric": true}));
    d.toggle("grid");
    assert_eq!(Value::Object(d.params()), json!({"glue": false, "ext_isometric": true}), "a box turned back is no change");
}

#[test]
fn the_settings_are_read_from_the_answer_of_snap_settings() {
    let read = settings_of(&json!({"snap": false, "grid": false, "glue_geometry": true, "words": {}}));
    assert!(!read.snap && !read.grid && read.glue_geometry && read.glue && read.ruler);
}

#[test]
fn the_strengths_are_read_from_the_answer_and_sent_when_they_differ() {
    let read = settings_of(&json!({"strength_ruler": 0, "strength_grid": 999, "strength_guides": "ten", "strength_points": 1000, "words": {}}));
    assert_eq!(
        (read.strength.ruler, read.strength.grid, read.strength.guides, read.strength.points),
        (0, 999, 10, 10),
        "text and 1000 are not numbers of pixels"
    );
    let mut d = SnapDialog::new(SnapTab::Advanced, SnapSettings::default());
    assert_eq!(d.texts, ["4", "5", "10", "10", "8", "13"]);
    d.set_strength(1, 9);
    d.set_strength(5, 40);
    d.toggle("grid");
    assert_eq!(Value::Object(d.params()), json!({"grid": false, "strength_grid": 9, "strength_extensions": 40}));
    assert_eq!(d.texts[1], "9", "the box follows the slider");
    d.set_strength(1, 5);
    assert_eq!(Value::Object(d.params()), json!({"grid": false, "strength_extensions": 40}), "a number put back is no change");
    assert!(!d.draft.strength.put(2, 1000), "past 999 is none");
    d.set_strength(2, 1000);
    assert_eq!(d.draft.strength.get(2), 10, "and the draft keeps its number");
}

#[test]
fn a_typed_number_is_the_drafts_when_it_is_a_whole_number_of_pixels_and_ok_is_refused_for_one_that_is_not() {
    let mut d = SnapDialog::new(SnapTab::Advanced, SnapSettings::default());
    assert_eq!(d.refusal(), None);
    d.texts[3] = "37".to_owned();
    d.typed(3);
    assert_eq!(d.draft.strength.points, 37);
    for bad in ["", "1000", "-1", "3.5", "ten", " 7"] {
        d.texts[1] = bad.to_owned();
        d.typed(1);
        assert_eq!(d.draft.strength.grid, 5, "{bad:?} is no number: the draft is as it was");
        assert_eq!(d.refusal().as_deref(), Some("Grid strength: type a whole number of screen pixels from 0 to 999."), "{bad:?}");
    }
    d.texts[1] = "0".to_owned();
    d.typed(1);
    assert_eq!((d.refusal(), d.draft.strength.grid), (None, 0));
    assert_eq!(Value::Object(d.params()), json!({"strength_grid": 0, "strength_points": 37}));
}

#[test]
fn the_isometric_angles_are_read_sent_when_they_differ_and_refused_by_the_entry_while_their_option_is_ticked() {
    let read = settings_of(&json!({"ext_isometric": true, "isometric_angles": [30, 90.5], "words": {}}));
    assert_eq!(read.angles.text(), "30, 90.5");
    let mut d = SnapDialog::new(SnapTab::Advanced, read);
    assert_eq!((d.angles.as_str(), d.params().is_empty()), ("30, 90.5", true));
    d.angles = "30, 60, 90".to_owned();
    d.typed_angles();
    assert_eq!(Value::Object(d.params()), json!({"isometric_angles": [30.0, 60.0, 90.0]}));
    d.angles = "30, x".to_owned();
    d.typed_angles();
    assert_eq!(d.refusal().as_deref(), Some("Isometric angle 2 is `x`, not a number of degrees from -360 to 360."));
    assert_eq!(d.draft.angles.text(), "30, 60, 90", "the draft keeps the last list that was one");
    d.toggle("ext_isometric");
    assert_eq!(d.refusal(), None, "the box takes no words while the option is not ticked");
    d.angles = "   ".to_owned();
    d.typed_angles();
    assert_eq!(d.params()["isometric_angles"], json!([]));
}

#[test]
fn a_box_names_its_option_by_the_one_key_of_its_parameters() {
    assert_eq!(box_option(r#"{"dynamic_grid":true}"#).as_deref(), Some("dynamic_grid"));
    assert_eq!(box_option(r#"{"a":true,"b":true}"#), None);
    assert_eq!(box_option("not json"), None);
    assert_eq!(lower("Ruler subdivisions"), "ruler subdivisions");
}
