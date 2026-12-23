use super::*;

#[test]
fn design_pictures_of_another_width_are_let_go() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ctx = Context::default();
    let narrow = app.design_pictures(&ctx, Family::Border, 60);
    let kept = app.ui.page_designs.len();
    assert!(kept > 0 && kept == narrow.len());
    app.design_pictures(&ctx, Family::Border, 90);
    assert_eq!(app.ui.page_designs.len(), kept, "one set of pictures is kept");
}
