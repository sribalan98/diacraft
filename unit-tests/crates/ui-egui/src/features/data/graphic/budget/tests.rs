use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic;
use egui::{Context, RawInput};
use serde_json::json;

use super::PICTURES_A_FRAME;
use crate::{DiacraftApp, work};

/// One frame that asks for the designs' pictures at no pixels, at which none can be drawn → how many it tried to draw.
fn tried(ctx: &Context, app: &mut DiacraftApp) -> usize {
    work::reset();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let _ = app.data_graphic_pictures(ui.ctx(), (0, 0));
    });
    out.textures_delta.clear();
    work::work().tile_pictures_made
}

#[test]
fn a_design_that_could_not_be_drawn_is_tried_again_only_when_the_drawing_changes() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).unwrap();
    let ctx = Context::default();
    let designs = data_graphic::designs().iter().filter(|d| d.follows.is_none()).count();
    let frames = designs.div_ceil(PICTURES_A_FRAME) + 1;
    assert_eq!((0..frames).map(|_| tried(&ctx, &mut app)).sum::<usize>(), designs, "each design is tried once");
    assert_eq!(tried(&ctx, &mut app), 0, "and not in the frames after");
    assert!(!app.data_graphic_pictures_waiting(&ctx), "none waits for a later frame, so none asks for one");
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    assert_eq!(tried(&ctx, &mut app), PICTURES_A_FRAME, "after an edit they are tried again, a few in a frame");
}
