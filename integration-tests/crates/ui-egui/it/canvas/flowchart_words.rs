//! In the window: the words on the Basic Flowchart's Start/End and Decision are painted apart from the shape's fill, as the engine's look of them says
//! (`integration-tests/crates/engine/it/theme/theme_text_on_fill.rs`). The window draws the page with the same renderer as an export, so this paints the window and reads its pixels.
//!
//! Set `FLOWLABEL_SHOTS` to a folder to have the painted window written there as `flowchart-words.png`.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::Rect;
use serde_json::json;

use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, run_command};

/// Where the shapes are dropped, in page inches: Start/End, Decision and Process, each with its word, about the middle of the page so that they stay
/// on the screen at 200 %.
const SHAPES: [(&str, f64, f64, &str); 3] = [("terminator", 3.5, 4.25, "Start"), ("decision", 5.5, 4.25, "Check"), ("process", 7.5, 4.25, "Work")];

/// The fill of Start/End and Decision on the template's Fernwood page.
const FILL: [f32; 3] = [167.0 / 255.0, 201.0 / 255.0, 87.0 / 255.0];

fn luminance([r, g, b]: [f32; 3]) -> f32 {
    let linear = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The window of a new drawing from the Basic Flowchart (US), with the three shapes dropped and their words typed, the page fitted to the window and
/// then shown at 200 %, where the 8 pt words are large enough to count their pixels.
fn flowchart_window(textures: &Textures) -> Window {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({"template": "basic_flowchart", "units": "us"})).expect("a new drawing from the Basic Flowchart");
    for (master, x, y, word) in SHAPES {
        let made = session.execute("shape.drop", &json!({"master": master, "stencil": "flowchart", "page": 1, "x": x, "y": y})).expect("a drop");
        let id = made["id"].as_u64().expect("the dropped shape's id");
        session.execute("shape.set_text", &json!({"id": id, "text": word})).expect("the word typed");
    }
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let builder = egui_kittest::Harness::builder().with_size([1280.0, 900.0]).with_pixels_per_point(1.0).renderer(textures.clone());
    let mut w = builder.build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w.rest();
    w
}

/// The pixels of the painted frame inside `area` (screen points at one pixel a point).
fn pixels_in(frame: &(usize, usize, Vec<[f32; 4]>), area: Rect) -> Vec<[f32; 3]> {
    let (width, height, pixels) = frame;
    let (x0, y0) = (area.min.x.max(0.0) as usize, area.min.y.max(0.0) as usize);
    let (x1, y1) = ((area.max.x.max(0.0) as usize).min(*width), (area.max.y.max(0.0) as usize).min(*height));
    (y0..y1).flat_map(|y| (x0..x1).filter_map(move |x| pixels.get(y * width + x).map(|p| [p[0], p[1], p[2]]))).collect()
}

#[test]
fn the_window_paints_the_words_on_start_end_and_decision_apart_from_their_fill() {
    let textures = Textures::default();
    let w = flowchart_window(&textures);
    let frame = paint(&w, &textures);
    if let Some(dir) = std::env::var_os("FLOWLABEL_SHOTS") {
        save_png(&std::path::Path::new(&dir).join("flowchart-words.png"), frame.clone());
    }
    for (master, x, y, word) in &SHAPES[..2] {
        // The middle of the shape, where its word is: a third of an inch each way, a tenth up and down.
        let area = Rect::from_two_pos(at(&w, x - 0.3, y + 0.1), at(&w, x + 0.3, y - 0.1));
        let inside = pixels_in(&frame, area);
        assert!(inside.len() > 100, "{master}: the middle of the shape is on the screen ({area:?})");
        let filled = inside.iter().filter(|p| contrast(**p, FILL) < 1.05).count();
        assert!(filled * 2 > inside.len(), "{master}: the middle of the shape is painted in its fill: {filled} of {} pixels", inside.len());
        let ink = inside.iter().filter(|p| contrast(**p, FILL) >= 3.0).count();
        assert!(ink >= 10, "{master}: the word {word:?} shows on the fill: {ink} pixels of {} stand apart from it", inside.len());
    }
}
