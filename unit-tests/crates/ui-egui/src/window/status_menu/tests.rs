use super::*;

#[test]
fn every_item_but_pan_and_zoom_is_ticked_at_first_and_set_reaches_each_alone() {
    let first = StatusBarPrefs::default();
    for item in StatusItem::ALL {
        assert_eq!(first.shown(item), item != StatusItem::PanZoomWindow, "{item:?}");
        let mut one = with_all(false);
        one.set(item, true);
        for other in StatusItem::ALL {
            assert_eq!(one.shown(other), other == item, "{item:?} ticked: {other:?}");
        }
    }
    let mut every = with_all(true);
    every.set(StatusItem::PanZoomWindow, false);
    assert_eq!(every, first);
}

/// Settings with every item ticked, or every one clear.
fn with_all(on: bool) -> StatusBarPrefs {
    let mut prefs = StatusBarPrefs::default();
    for item in StatusItem::ALL {
        prefs.set(item, on);
    }
    prefs
}

#[test]
fn the_size_keeps_the_fields_that_are_ticked() {
    let summary = "Width: 1.5 in.   Height: 1 in.   Angle: 0 deg";
    let all = StatusBarPrefs::default();
    assert_eq!(all.size_fields(summary).as_deref(), Some(summary));
    let mut prefs = all;
    prefs.set(StatusItem::Height, false);
    assert_eq!(prefs.size_fields(summary).as_deref(), Some("Width: 1.5 in.   Angle: 0 deg"));
    prefs.set(StatusItem::Width, false);
    assert_eq!(prefs.size_fields(summary).as_deref(), Some("Angle: 0 deg"));
    prefs.set(StatusItem::Angle, false);
    assert_eq!(prefs.size_fields(summary), None);
    assert_eq!(prefs.size_fields("Vertical guide at 4 in").as_deref(), Some("Vertical guide at 4 in"), "a guide's place is no item");
    let line = "Length: 2.236 in.   Angle: 26.57 deg";
    assert_eq!(all.size_fields(line).as_deref(), Some(line));
    let mut prefs = all;
    prefs.set(StatusItem::Width, false);
    prefs.set(StatusItem::Height, false);
    assert_eq!(prefs.size_fields(line).as_deref(), Some(line), "Width and Height are no fields of a 1-D shape");
    prefs.set(StatusItem::Length, false);
    assert_eq!(prefs.size_fields(line).as_deref(), Some("Angle: 26.57 deg"));
    assert_eq!(all.size_fields(""), None);
}

#[test]
fn a_file_with_no_keys_reads_the_first_run_states_and_one_key_reads_alone() {
    let read: StatusBarPrefs = serde_json::from_value(json!({})).unwrap_or_else(|_| with_all(false));
    assert_eq!(read, StatusBarPrefs::default());
    assert!(read.switch_windows && read.permissions && read.upload_status && read.length && !read.pan_zoom_window);
    let read: StatusBarPrefs = serde_json::from_value(json!({"language": false})).unwrap_or_default();
    assert!(!read.shown(StatusItem::Language));
    assert!(read.shown(StatusItem::Zoom) && read.shown(StatusItem::SwitchWindows));
    let read: StatusBarPrefs = serde_json::from_value(json!({"pan_zoom_window": true, "switch_windows": false})).unwrap_or_default();
    assert!(read.shown(StatusItem::PanZoomWindow) && !read.shown(StatusItem::SwitchWindows));
}
