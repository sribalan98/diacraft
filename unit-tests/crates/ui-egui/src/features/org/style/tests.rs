use super::*;

#[test]
fn the_arrows_walk_the_grid_and_stay_inside_it() {
    // 13 tiles in rows of 4: the last row holds one.
    assert_eq!((walked(0, 13, Key::ArrowRight), walked(0, 13, Key::ArrowLeft), walked(0, 13, Key::ArrowUp)), (1, 0, 0));
    assert_eq!((walked(0, 13, Key::ArrowDown), walked(9, 13, Key::ArrowDown), walked(12, 13, Key::ArrowDown)), (4, 12, 12));
    assert_eq!((walked(12, 13, Key::ArrowRight), walked(12, 13, Key::ArrowUp), walked(3, 13, Key::ArrowRight)), (12, 8, 4));
    assert_eq!((walked(0, 0, Key::ArrowRight), walked(0, 1, Key::ArrowDown)), (0, 0));
}

#[test]
fn a_failed_list_is_asked_again_on_the_next_opening() {
    let mut gallery = Gallery {
        list: vec![(org_style::DEFAULT.to_owned(), "Default".to_owned())],
        error: Some("the list failed".to_owned()),
        ..Gallery::default()
    };
    gallery.forget_failure();
    assert!(gallery.list.is_empty(), "the list is asked again");
    assert!(gallery.error.is_none(), "and the failure is over");
}

/// A zoom draws the pictures at a new width. The set of the width before is let go, so the cache holds one set.
#[test]
fn the_cache_holds_the_pictures_of_one_width() {
    let ctx = egui::Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ids: Vec<String> = app.org_style_list().into_iter().map(|(id, _)| id).take(4).collect();
    assert_eq!(ids.len(), 4);
    let mut renderer = None;
    for width in [64_u32, 80, 96, 64] {
        for id in &ids {
            assert!(app.org_style_picture(&ctx, &mut renderer, id, width).is_some(), "{id} at {width}");
        }
        assert_eq!(app.ui.org_styles.pictures.len(), ids.len(), "after drawing at {width}");
    }
}
