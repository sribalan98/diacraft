use super::*;
use diacraft_engine::Session;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

#[test]
fn a_press_of_the_pane_whose_command_is_refused_shows_the_words() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a new drawing");
    app.execute("shapedata.set_add", &json!({"name": "Asset"})).expect("a set");
    let mut pane = Harness::builder()
        .with_context_setup(|ctx| ctx.set_fonts(crate::fonts::font_definitions()))
        .build_ui_state(|ui, app: &mut DiacraftApp| app.data_sets_buttons(ui, Some("Gone")), app);
    pane.get_by_label("Delete").click();
    pane.run();
    let said = pane.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("the drawing has no shape data set named \"Gone\""), "the notice says why: {said:?}");
}
