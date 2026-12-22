//! Pattern masters in the window (the Extras specs' S-R7): while a stencil of pattern masters is open, its fill patterns are tiles at the end of the Format Shape pane's
//! Pattern fill grid and its line patterns rows at the end of the Dash type list, each drawn from its master; a press puts the pattern on the selection with one `format.shape`, and the lists
//! lose them when the stencil is closed. The pattern masters are the engine's test fixtures (`stencil::synthetic::patterns`).

use diacraft_engine::stencil::synthetic::patterns::{self, BADGE, BRICKS, DASHES, SCALED, STENCIL, STRETCH, ZIGZAG};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::support::{Rest, Window, click, move_to, run_command};

/// Tall enough that the pane's pattern grid and the dash list's last rows are in the window (a press below the window does nothing).
const WIDE: [f32; 2] = [1280.0, 1600.0];

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    assert!(at.y < WIDE[1] && at.x < WIDE[0], "{name} is in the window: {at:?}");
    click(w, at);
    w.rest();
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// The wheel turned over the dash list just under its box, down to its end: the list scrolls in 300 points, and the stencils' rows are at its end.
fn to_the_end_of_the_dash_list(w: &mut Window) {
    let at = rect_of(w, "pane.format.line.dash").center() + egui::vec2(0.0, 80.0);
    move_to(w, at);
    w.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -4000.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
}

/// Opens the fixtures' stencil, and selects shape `id` again.
fn open_patterns(w: &mut Window, id: u32) {
    run_command(w, "stencil.open", json!({"id": STENCIL}));
    w.state_mut().select(&[id]);
    w.rest();
}

fn look(w: &mut Window, id: u32) -> Value {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": page})).unwrap()["shapes"][0].clone()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn fill_tile(id: &str) -> String {
    format!("pane.format.fill.pattern.master.{id}")
}

fn dash_row(id: &str) -> String {
    format!("pane.format.line.dash.master.{id}")
}

/// A rectangle dropped and selected, with the Format Shape pane open.
fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    w.rest();
    (w, id)
}

#[test]
fn the_pattern_fill_grid_ends_with_the_fill_patterns_of_an_open_stencil_and_a_press_puts_one_on() {
    let _installed = patterns::install();
    let (mut w, id) = window_with_a_shape();
    click_on(&mut w, "pane.format.fill.pattern");
    assert!(drawn(&w, "pane.format.fill.pattern.24"));
    assert!(!drawn(&w, &fill_tile(BRICKS)), "no stencil of patterns is open");
    open_patterns(&mut w, id);
    for master in [BRICKS, BADGE, STRETCH, SCALED] {
        assert!(drawn(&w, &fill_tile(master)), "{master} is a tile of the grid");
        assert!(w.state().element(&fill_tile(master)).unwrap().enabled, "{master} can be pressed");
        assert!(
            rect_of(&w, &fill_tile(master)).top() > rect_of(&w, "pane.format.fill.pattern.24").top(),
            "{master} comes after the numbered patterns"
        );
    }
    assert!(!drawn(&w, &fill_tile(ZIGZAG)) && !drawn(&w, &fill_tile(DASHES)), "a line pattern is not a fill");
    let before = steps(&w);
    click_on(&mut w, &fill_tile(BRICKS));
    assert_eq!(steps(&w), before + 1, "one undo step: {:?}", w.state().notice());
    let seen = look(&mut w, id);
    assert_eq!(seen["fill_pattern"], json!(254));
    assert_eq!(seen["fill_pattern_master"], json!("Pattern Bricks"));
    // The pane still shows the pattern fill, with the tile of the shape's pattern marked.
    assert!(drawn(&w, &fill_tile(BADGE)), "the grid stays");
    run_command(&mut w, "stencil.close", json!({"id": STENCIL}));
    w.rest();
    assert!(!drawn(&w, &fill_tile(BRICKS)), "a closed stencil's patterns leave the grid");
}

#[test]
fn the_dash_list_ends_with_the_line_patterns_of_an_open_stencil() {
    let _installed = patterns::install();
    let (mut w, id) = window_with_a_shape();
    open_patterns(&mut w, id);
    click_on(&mut w, "pane.format.line.dash");
    for master in [ZIGZAG, DASHES] {
        assert!(drawn(&w, &dash_row(master)), "{master} is a row of the dash list");
    }
    assert!(!drawn(&w, &dash_row(BRICKS)), "a fill pattern is not a dash");
    to_the_end_of_the_dash_list(&mut w);
    click_on(&mut w, &dash_row(ZIGZAG));
    let notice = w.state().notice().map(str::to_owned);
    let seen = look(&mut w, id);
    assert_eq!(seen["line_pattern_master"], json!("Pattern Zigzag"), "{notice:?}");
    run_command(&mut w, "stencil.close", json!({"id": STENCIL}));
    w.rest();
    click_on(&mut w, "pane.format.line.dash");
    assert!(!drawn(&w, &dash_row(ZIGZAG)), "a closed stencil's patterns leave the list");
}

/// Pictures of the pane's lists and of the patterns on the page, written to the folder `PATTERN_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the pattern lists to PATTERN_DUMP, for a person to look at"]
fn a_look_at_the_pattern_lists() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PATTERN_DUMP").expect("PATTERN_DUMP names the folder to write to"));
    let _installed = patterns::install();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size(WIDE)
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
        run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
        run_command(&mut w, "stencil.open", json!({"id": STENCIL}));
        w.rest();
        click_on(&mut w, "pane.format.fill.pattern");
        click_on(&mut w, &fill_tile(BRICKS));
        save_png(&dir.join(format!("{theme}-fill-grid.png")), paint(&w, &textures));
        click_on(&mut w, "pane.format.line.dash");
        to_the_end_of_the_dash_list(&mut w);
        save_png(&dir.join(format!("{theme}-dash-list.png")), paint(&w, &textures));
    }
}

/// Garden Accessories' twelve tiles are fill patterns only. While the stencil is open they end the Pattern fill grid, a press puts one on, and the
/// Shapes window shows none of them as a tile to drop.
#[test]
fn the_garden_tiles_end_the_pattern_fill_grid_and_are_no_tiles_of_the_shapes_window() {
    let (mut w, id) = window_with_a_shape();
    click_on(&mut w, "pane.format.fill.pattern");
    let tile = "garden-accessories.brick-pathway-one";
    assert!(!drawn(&w, &fill_tile(tile)), "Garden Accessories is not open");
    run_command(&mut w, "stencil.open", json!({"id": "garden-accessories"}));
    w.state_mut().select(&[id]);
    w.rest();
    for master in ["garden-accessories.brick-pathway-one", "garden-accessories.cobblestone-pathway-two", "garden-accessories.grass-lawn-pattern"] {
        assert!(drawn(&w, &fill_tile(master)), "{master} is a tile of the grid");
    }
    assert!(!drawn(&w, "shapes.tile.Brick pathway one"), "a tile is no master of the Shapes window");
    let before = steps(&w);
    click_on(&mut w, &fill_tile(tile));
    assert_eq!(steps(&w), before + 1, "one undo step: {:?}", w.state().notice());
    assert_eq!(look(&mut w, id)["fill_pattern"], json!(254));
}
