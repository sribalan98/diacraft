use super::*;

#[test]
fn the_number_of_recent_drawings_keeps_the_leading_digits_up_to_50() {
    assert_eq!(parse_recent_count("0"), Ok(0));
    assert_eq!(parse_recent_count(" 50 "), Ok(50));
    assert_eq!(parse_recent_count("12"), Ok(12));
    // 999 stores 9 (observed); 51 gives 5 and 120 gives 12 (ours).
    assert_eq!(parse_recent_count("999"), Ok(9));
    assert_eq!(parse_recent_count("51"), Ok(5));
    assert_eq!(parse_recent_count("120"), Ok(12));
    assert_eq!(parse_recent_count("4294967296"), Ok(42));
    assert_eq!(parse_recent_count("007"), Ok(7));
    for bad in ["-1", "1.5", "", "ten", "12a", "+3"] {
        assert_eq!(parse_recent_count(bad), Err("Type a whole number from 0 to 50.".to_owned()), "{bad:?}");
    }
}

#[test]
fn a_refused_ok_moves_to_the_tab_that_shows_the_error() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.open_options_dialog(OptionsTab::CustomizeRibbon);
    if let Some(dialog) = app.ui.options_dialog.as_mut() {
        dialog.min_gap = "not a distance".to_owned();
    }
    app.apply_options_dialog();
    let dialog = app.ui.options_dialog.as_ref().expect("the dialog stays open");
    assert_eq!(dialog.tab, OptionsTab::Advanced, "the tab that shows the refusal opens");
    assert!(dialog.error.is_some());
}
