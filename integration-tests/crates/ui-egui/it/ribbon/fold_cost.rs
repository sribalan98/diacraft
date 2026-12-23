//! The work a folded group of the ribbon does in a frame, **counted** and never timed (`diacraft_doc::work`): its button is drawn live or quiet from the
//! controls of the group, and that is asked again in every frame.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, fast_window};

/// The button Shape Styles is while it is folded.
const FOLD_STYLES: &str = "ribbon.Home.fold.GroupShapeStyles";
/// The shapes of the page, every one selected.
const SHAPES: u32 = 1_000;
/// The frames counted.
const FRAMES: u64 = 5;

/// A window of `width` on a page of [`SHAPES`] shapes, all selected, with the Home tab open, and the shapes its searches by number go past in a frame at rest.
fn visits_in_a_frame(width: f32) -> (Window, u64) {
    let dir = TempDir::new("fold-cost");
    let path = fixture::write(dir.path(), "many.vsdx", &fixture::detailed_vsdx(SHAPES, 5));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [width, 900.0]);
    w.rest();
    let all: Vec<u32> = (1..=SHAPES).collect();
    w.state_mut().select(&all);
    w.rest();
    diacraft_doc::work::reset();
    for _ in 0..FRAMES {
        w.step();
    }
    (w, diacraft_doc::work::finds_visited() / FRAMES)
}

/// With every shape of a big page selected, a frame of a still window does not search the page for each of them again, whether the window has room for Shape Styles or folds it into
/// one button.
#[test]
fn a_folded_group_searches_the_page_no_more_than_the_group_as_designed() {
    let most = 10 * u64::from(SHAPES);
    let (w, visits) = visits_in_a_frame(1500.0);
    assert!(w.state().element(FOLD_STYLES).is_none(), "Shape Styles is shown in full at 1500");
    assert!(visits <= most, "in full: {visits} shapes gone past in a frame, at most {most}");
    let (w, visits) = visits_in_a_frame(480.0);
    assert!(w.state().element(FOLD_STYLES).is_some(), "Shape Styles is folded at 480");
    assert!(visits <= most, "folded: {visits} shapes gone past in a frame, at most {most}");
}
