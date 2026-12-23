use diacraft_engine::Session;

use super::*;

#[test]
fn a_failed_info_is_kept_for_the_dialog_to_say() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    app.open_org_arrange(999, 1);
    let dialog = app.ui.org_arrange.as_ref().expect("the dialog opens");
    let words = dialog.error.as_deref().expect("the failure is kept");
    assert!(words.contains("999"), "{words}");
}

/// As the Card Styles cache (`features/org/style.rs`), the family pictures are kept for one width.
#[test]
fn the_cache_holds_the_pictures_of_one_width() {
    let ctx = egui::Context::default();
    let mut app = DiacraftApp::new(Session::new(), None);
    let ids: Vec<&str> = org_family::families().iter().map(|(id, _)| *id).take(3).collect();
    let mut renderer = None;
    for width in [64_u32, 80, 96, 64] {
        for id in &ids {
            assert!(app.org_family_picture(&ctx, &mut renderer, id, width).is_some(), "{id} at {width}");
        }
        assert_eq!(app.ui.org_families.pictures.len(), ids.len(), "after drawing at {width}");
    }
}
