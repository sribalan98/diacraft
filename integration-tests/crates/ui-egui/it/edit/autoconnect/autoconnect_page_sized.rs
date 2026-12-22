//! A page-sized master and AutoConnect.
//!
//! A Title Blocks frame or zone grid takes the page's size and stands on its middle. Let go on an arrow it is dropped with no connector. Held, its ghost is the 4 in square with the
//! master's own figure inside. Pointed at in the flyout, its ghost is the page's size on the page's middle. Clicked, it is made there and joined, and the step is "Drop On Page".
//!
//! The drawing: a metric A4 portrait page, a rectangle at (45, 145) mm, AutoConnect on, Title Blocks the stencil on view.

use diacraft_engine::draw::shape_corners;
use diacraft_ui_egui::edit::autoconnect::{ARROWS_DELAY, FLYOUT_DELAY};
use diacraft_ui_egui::theme::Tokens;
use egui::{Color32, Pos2, Rect, Shape, vec2};
use serde_json::json;

use crate::edit::autoconnect::autoconnect::{arrow, flyout, flyout_tiles, glide, glued, rectangle_at, rest_at, show_arrows};
use crate::edit::select_look::selection_look::painted;
use crate::edit::text::editing::{at, edit_window, edit_window_with, shape_ids};
use crate::support::{Rest, TempDir, Window, button, click, move_to, run_command};

/// The metric A4 portrait page, in paper inches.
const WIDE: f64 = 210.0 / 25.4;
const HIGH: f64 = 297.0 / 25.4;
/// The rectangle, in millimetres.
const RECT: (f64, f64) = (45.0, 145.0);

/// The margins between the box of a page-sized master and its border, in drawing millimetres, as the built-in master's own handles hold them (`family_drawing_aids/facts.rs`): the Frame, 0.048 and 0.034 of
/// the A4 master, and the zone grids, 0.024 and 0.017.
const FRAME_MARGIN: (f64, f64) = (0.048 * 210.0, 0.034 * 297.0);
const ZONE_MARGIN: (f64, f64) = (0.024 * 210.0, 0.017 * 297.0);

/// Millimetres in inches.
fn mm(v: f64) -> f64 {
    v / 25.4
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn last(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// A new metric drawing (A4 portrait) at 50%, the rectangle on it, and `stencil` on view. → the window and the rectangle's `ID`.
fn drawing(stencil: &str) -> (Window, u32) {
    drawing_at_scale(stencil, 1.0)
}

/// [`drawing`] with the page at a drawing scale of 1 to `scale`, set before the rectangle is put on it (the rectangle's place is on paper).
fn drawing_at_scale(stencil: &str, scale: f64) -> (Window, u32) {
    set_up(edit_window([1400.0, 900.0]), stencil, scale)
}

/// [`drawing_at_scale`] in a window that is given.
fn set_up(mut w: Window, stencil: &str, scale: f64) -> (Window, u32) {
    run_command(&mut w, "file.new", json!({"units": "metric"}));
    w.rest();
    if scale > 1.0 {
        let page = page_id(&w);
        run_command(&mut w, "page.scale", json!({"page": page, "paper": 1.0, "drawing": scale}));
    }
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    let rect = rectangle_at(&mut w, mm(RECT.0), mm(RECT.1));
    run_command(&mut w, "stencil.open", json!({"id": stencil}));
    run_command(&mut w, "window.stencil", json!({"stencil": stencil}));
    (w, rect)
}

/// The rectangle's middle on the screen.
fn middle(w: &Window) -> Pos2 {
    at(w, mm(RECT.0), mm(RECT.1))
}

/// The tile `name`'s middle on the screen.
fn tile_at(w: &Window, name: &str) -> Pos2 {
    let drawn = || w.state().elements().iter().filter(|e| e.name.starts_with("shapes.")).map(|e| e.name.clone()).collect::<Vec<_>>();
    w.state().element(&format!("shapes.tile.{name}")).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", drawn())).rect.center()
}

/// Drags the tile `name` over the rectangle until its arrows show and on to its right arrow, the button still down. → the arrow's place.
fn hold_on_the_right_arrow(w: &mut Window, name: &str) -> Pos2 {
    let (start, over) = (tile_at(w, name), middle(w));
    rest_at(w, start);
    button(w, start, true);
    glide(w, start, over);
    w.advance(ARROWS_DELAY);
    w.step();
    let target = arrow(w, "right");
    glide(w, over, target);
    target
}

/// Shows the arrows on the rectangle and opens the flyout of its right one. → the arrow's place.
fn open_the_right_flyout(w: &mut Window) -> Pos2 {
    let over = middle(w);
    show_arrows(w, over);
    let target = arrow(w, "right");
    glide(w, over, target);
    w.advance(FLYOUT_DELAY);
    w.step();
    assert!(flyout(w).is_some(), "the flyout is up");
    target
}

/// The box of shape `id` on the first page: left, bottom, right, top, in paper inches.
fn boxed(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let c = shape_corners(w.state().session().document().unwrap(), page_id(w), id).unwrap();
    let (xs, ys) = (c.iter().map(|p| p.0), c.iter().map(|p| p.1));
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

/// Shape `id` stands on the middle of the page at the page's size: its four corners are the page's.
fn assert_fills_the_page(w: &Window, id: u32, what: &str) {
    let b = boxed(w, id);
    assert!(near(b.0, 0.0) && near(b.1, 0.0) && near(b.2, WIDE) && near(b.3, HIGH), "{what}: {b:?} on a page {WIDE} by {HIGH}");
}

fn has_connector(w: &Window) -> bool {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().any(|s| s.sheet.cell("BeginX").is_some())
}

/// The box of what the line segments of `colour` inside `within` cover, with those on the rim of `within` (the square's own outline) left out.
fn dashes_inside(w: &Window, colour: Color32, within: Rect) -> Option<Rect> {
    let inner = within.shrink(3.0);
    let ends: Vec<Pos2> = painted(w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::LineSegment { points, stroke } if stroke.color == colour && points.iter().all(|p| inner.contains(*p)) => Some(points),
            _ => None,
        })
        .flatten()
        .collect();
    (!ends.is_empty()).then(|| Rect::from_points(&ends))
}

/// Whether the last frame painted a closed line of `colour` whose box is `want`, within a point.
fn painted_closed_line(w: &Window, colour: Color32, want: Rect) -> bool {
    painted(w).iter().any(|s| match s {
        Shape::Path(path) if path.closed && path.stroke.width > 0.0 => {
            let got = Rect::from_points(&path.points);
            matches!(path.stroke.color, egui::epaint::ColorMode::Solid(c) if c == colour)
                && (got.min - want.min).length() < 1.0
                && (got.max - want.max).length() < 1.0
        }
        _ => false,
    })
}

/// The page's rectangle on the screen.
fn page_on_screen(w: &Window) -> Rect {
    Rect::from_two_pos(at(w, 0.0, 0.0), at(w, WIDE, HIGH))
}

/// Screen points to a paper millimetre.
fn points_per_mm(w: &Window) -> f32 {
    (at(w, 1.0, 0.0).x - at(w, 0.0, 0.0).x) / 25.4
}

// ---- the drag ---------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_page_sized_master_let_go_on_an_arrow_is_dropped_on_the_page_and_joined_to_nothing() {
    for name in ["Frame", "Zones - 4", "Zones - 8"] {
        let (mut w, rect) = drawing("title-blocks");
        let target = hold_on_the_right_arrow(&mut w, name);
        // Held long on the arrow: no AutoConnect preview shows beside the ghost of the drag.
        w.advance(FLYOUT_DELAY);
        w.step();
        assert!(w.state().autoconnect_ghost().is_none(), "{name}: no preview of AutoConnect while a drag is held");
        button(&mut w, target, false);
        w.rest();
        let ids = shape_ids(&w);
        assert_eq!(ids.len(), 2, "{name}: the rectangle and the master, no connector: {ids:?}");
        assert!(!has_connector(&w), "{name}: no connector was made");
        assert_eq!(ids[0], rect);
        assert_eq!(w.state().selection(), [ids[1]], "{name}: the new shape alone is selected");
        assert_fills_the_page(&w, ids[1], name);
        assert_eq!(last(&w).as_deref(), Some("Drop On Page"), "{name}");
        assert!(w.state().notice().is_none(), "{name}: no notice: {:?}", w.state().notice());
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(shape_ids(&w), [rect], "{name}: one undo takes the master away");
    }
}

#[test]
fn a_plain_master_let_go_on_an_arrow_is_still_joined() {
    let (mut w, rect) = drawing("basic");
    let target = hold_on_the_right_arrow(&mut w, "Rectangle");
    button(&mut w, target, false);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the rectangle, the new one and its connector: {ids:?}");
    assert_eq!(glued(&w, ids[2]), (Some(rect), Some(ids[1])));
    assert_eq!(last(&w).as_deref(), Some("Drop On Page"), "an AutoConnect with a master is a drop");
}

// ---- the held ghost ---------------------------------------------------------------------------------------------------------------------------------------------

/// Drags the tile `name` to the page place `(x, y)` and holds it. → the ghost's rectangle on the screen.
fn hold_over_the_page(w: &mut Window, name: &str, (x, y): (f64, f64)) -> Rect {
    let (from, to) = (tile_at(w, name), at(w, x, y));
    move_to(w, from);
    button(w, from, true);
    glide(w, from, to);
    w.state().tile_ghost_rect().expect("the ghost is drawn")
}

#[test]
fn the_held_ghost_of_a_page_sized_master_draws_the_masters_own_figure_inside_its_square() {
    for (name, margin) in [("Frame", FRAME_MARGIN), ("Zones - 4", ZONE_MARGIN), ("Zones - 8", ZONE_MARGIN)] {
        let (mut w, _) = drawing("title-blocks");
        let ghost = hold_over_the_page(&mut w, name, (3.07, 4.13));
        // The square stays 4 in on paper.
        let side = 4.0 * points_per_mm(&w) * 25.4;
        assert!((ghost.size() - egui::Vec2::splat(side)).abs().max_elem() < 0.1, "{name}: {:?} for {side}", ghost.size());
        // Inside it, the master's own figure at the square's size: its border the master's own margins in from the square (about 10 mm for the Frame).
        let inset = vec2(margin.0 as f32, margin.1 as f32) * (ghost.width() / 101.6);
        let drawn = dashes_inside(&w, Tokens::light().edit_line, ghost).unwrap_or_else(|| panic!("{name}: a figure is drawn inside the square"));
        let want = ghost.shrink2(inset);
        assert!((drawn.min - want.min).length() < 1.5 && (drawn.max - want.max).length() < 1.5, "{name}: {drawn:?} for {want:?} in {ghost:?}");
        // It follows the pointer with the square.
        let to = at(&w, 5.0, 6.0);
        move_to(&mut w, to);
        let moved = w.state().tile_ghost_rect().expect("the ghost is drawn");
        let drawn = dashes_inside(&w, Tokens::light().edit_line, moved).expect("still drawn");
        assert!((drawn.center() - moved.center()).length() < 1.5, "{name}: {drawn:?} in {moved:?}");
        button(&mut w, to, false);
        w.rest();
    }
}

#[test]
fn the_held_ghost_of_a_plain_master_has_nothing_inside_its_outline() {
    let (mut w, _) = drawing("basic");
    let ghost = hold_over_the_page(&mut w, "Rectangle", (5.0, 6.0));
    assert_eq!(dashes_inside(&w, Tokens::light().edit_line, ghost), None, "the rectangle is its own outline: {ghost:?}");
}

// ---- the flyout's preview ---------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_flyouts_preview_of_a_page_sized_master_is_the_page_on_its_middle() {
    // The drawing, and the same page at a drawing scale of 1 to 4: the paper is what the preview is on either way.
    for scale in [1.0, 4.0] {
        let (mut w, _) = drawing_at_scale("title-blocks", scale);
        let mut from = open_the_right_flyout(&mut w);
        let (_, names) = flyout(&w).unwrap();
        assert_eq!(names, ["Zones - 4", "Zones - 8", "Frame", "Projection symbol"], "the census's four tiles");
        for (i, margin) in [(0, ZONE_MARGIN), (1, ZONE_MARGIN), (2, FRAME_MARGIN)] {
            let what = format!("{} at 1 to {scale}", names[i]);
            let tile = flyout_tiles(&w)[i];
            glide(&mut w, from, tile.center());
            from = tile.center();
            let centre = w.state().autoconnect_ghost().unwrap_or_else(|| panic!("{what}: a preview"));
            let size = w.state().autoconnect_ghost_size().unwrap();
            assert!(near(centre.0, WIDE / 2.0) && near(centre.1, HIGH / 2.0), "{what}: centred on the page: {centre:?}");
            assert!(near(size.0, WIDE) && near(size.1, HIGH), "{what}: the page's size: {size:?}");
            // The master's own figure at that size: its border the master's own margins in from the page's edges (drawing millimetres, so a quarter on paper at 1 to 4).
            let inset = vec2(margin.0 as f32, margin.1 as f32) * (points_per_mm(&w) / scale as f32);
            let want = page_on_screen(&w).shrink2(inset);
            assert!(painted_closed_line(&w, Tokens::light().edit_line, want), "{what}: the border at {want:?}");
        }
    }
}

#[test]
fn the_flyouts_preview_of_a_plain_master_stays_beside_the_shape_at_its_listed_size() {
    let (mut w, rect) = drawing("basic");
    let from = open_the_right_flyout(&mut w);
    let (_, names) = flyout(&w).unwrap();
    let stencils = w.state_mut().stencil_list();
    let master = stencils.iter().find(|s| s.id == "basic").unwrap().masters.iter().find(|m| m.name == names[0]).unwrap().clone();
    let tile = flyout_tiles(&w)[0];
    glide(&mut w, from, tile.center());
    let (page, doc) = (page_id(&w), w.state().session().document().unwrap());
    let k = diacraft_engine::draw::units_per_inch(doc, page);
    let beside =
        diacraft_engine::draw::autoconnect_centre(doc, page, rect, diacraft_engine::draw::route::Dir::Right, (master.width, master.height)).unwrap();
    let centre = w.state().autoconnect_ghost().expect("a preview");
    let size = w.state().autoconnect_ghost_size().unwrap();
    assert!(near(centre.0, beside.0 / k) && near(centre.1, beside.1 / k), "{centre:?} for {beside:?}");
    assert!(near(size.0, master.width / k) && near(size.1, master.height / k), "{size:?} for the listed size");
}

/// The drop on a copy that tells a flyout's master is page-sized, and draws its figure, is made once for the drawing as it is, however long the pointer stays on the tile.
#[test]
fn the_flyouts_preview_is_worked_out_once_for_each_tile_and_not_for_each_frame() {
    let (mut w, _) = drawing("title-blocks");
    let from = open_the_right_flyout(&mut w);
    let tile = flyout_tiles(&w)[2];
    diacraft_engine::snap::reset_counts();
    glide(&mut w, from, tile.center());
    let first = diacraft_engine::snap::counts().drops;
    assert!(first > 0, "the master was dropped on a copy");
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(diacraft_engine::snap::counts().drops, first, "thirty still frames drop nothing");
    // Away to another tile and back: what was worked out for the drawing as it is stays.
    let other = flyout_tiles(&w)[0].center();
    glide(&mut w, tile.center(), other);
    let second = diacraft_engine::snap::counts().drops;
    glide(&mut w, other, tile.center());
    assert_eq!(diacraft_engine::snap::counts().drops, second, "a tile pointed at before is not worked out again");
}

// ---- the click --------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_click_on_a_page_sized_tile_makes_the_master_on_the_page_joins_it_and_is_drop_on_page() {
    let (mut w, rect) = drawing("title-blocks");
    let from = open_the_right_flyout(&mut w);
    let tile = flyout_tiles(&w)[2];
    glide(&mut w, from, tile.center());
    click(&mut w, tile.center());
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the rectangle, the Frame and its connector: {ids:?}");
    assert_eq!(glued(&w, ids[2]), (Some(rect), Some(ids[1])));
    assert_eq!(w.state().selection(), [ids[1]], "the Frame is selected");
    assert_fills_the_page(&w, ids[1], "Frame");
    assert_eq!(last(&w).as_deref(), Some("Drop On Page"));
    assert!(w.state().notice().is_none(), "no notice: {:?}", w.state().notice());
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w), [rect], "one undo takes both");
}

// ---- a stencil file's master: page-sized by its own formulas ----------------------------------------------------------------------------------------------------

/// A drawing that holds the built-in Frame, saved as a stencil file: its master is page-sized by its own formulas, and is no built-in id.
fn frames_file(dir: &TempDir) -> std::path::PathBuf {
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "title-blocks.frame", "page": 1, "x": 2.0, "y": 3.0})).unwrap();
    let path = dir.file("Frames.vssx");
    s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// The drawing with the stencil file at `path` open and on view.
fn drawing_with_file(path: std::path::PathBuf) -> (Window, u32) {
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_stencil_picker(crate::stencils::stencil_files::picker(path)));
    run_command(&mut w, "file.new", json!({"units": "metric"}));
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    let rect = rectangle_at(&mut w, mm(RECT.0), mm(RECT.1));
    w.state_mut().execute("shapes.openStencil", &json!({})).unwrap();
    w.rest();
    (w, rect)
}

#[test]
fn a_stencil_files_page_sized_master_is_held_previewed_and_dropped_like_the_built_in_one() {
    let dir = TempDir::new("acpreview");
    let path = frames_file(&dir);
    // Held over the page: the square, the master's figure inside.
    let (mut w, _) = drawing_with_file(path.clone());
    let ghost = hold_over_the_page(&mut w, "Frame", (3.07, 4.13));
    let side = 4.0 * points_per_mm(&w) * 25.4;
    assert!((ghost.size() - egui::Vec2::splat(side)).abs().max_elem() < 0.1, "{:?} for {side}", ghost.size());
    let inset = vec2(FRAME_MARGIN.0 as f32, FRAME_MARGIN.1 as f32) * (ghost.width() / 101.6);
    let drawn = dashes_inside(&w, Tokens::light().edit_line, ghost).expect("the file's figure is drawn inside the square");
    let want = ghost.shrink2(inset);
    assert!((drawn.min - want.min).length() < 1.5 && (drawn.max - want.max).length() < 1.5, "{drawn:?} for {want:?} in {ghost:?}");
    let to = at(&w, 3.07, 4.13);
    button(&mut w, to, false);
    w.rest();
    // The flyout: the page's size on its middle, the figure at that size.
    let (mut w, _) = drawing_with_file(path.clone());
    let from = open_the_right_flyout(&mut w);
    let (_, names) = flyout(&w).unwrap();
    assert_eq!(names, ["Frame"], "the file's one master");
    let tile = flyout_tiles(&w)[0];
    glide(&mut w, from, tile.center());
    let centre = w.state().autoconnect_ghost().expect("a preview");
    let size = w.state().autoconnect_ghost_size().unwrap();
    assert!(near(centre.0, WIDE / 2.0) && near(centre.1, HIGH / 2.0) && near(size.0, WIDE) && near(size.1, HIGH), "{centre:?} {size:?}");
    let inset = vec2(FRAME_MARGIN.0 as f32, FRAME_MARGIN.1 as f32) * points_per_mm(&w);
    assert!(painted_closed_line(&w, Tokens::light().edit_line, page_on_screen(&w).shrink2(inset)), "the border on the page");
    // Let go on the arrow: dropped, not joined.
    let (mut w, rect) = drawing_with_file(path);
    let target = hold_on_the_right_arrow(&mut w, "Frame");
    button(&mut w, target, false);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2, "no connector: {ids:?}");
    assert!(!has_connector(&w));
    assert_eq!(ids[0], rect);
    assert_fills_the_page(&w, ids[1], "the file's Frame");
    assert_eq!(last(&w).as_deref(), Some("Drop On Page"));
}

// ---- the pictures a person looks at -----------------------------------------------------------------------------------------------------------------------------

/// Pictures of a page-sized master held on an arrow, held over the page, and pointed at in the flyout, in each theme, written to the folder `ACPREVIEW_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the ghosts to ACPREVIEW_DUMP, for a person to look at"]
fn a_look_at_a_page_sized_master_and_autoconnect() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ACPREVIEW_DUMP").expect("ACPREVIEW_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let (mut w, _) = set_up(crate::support::fast_window_with(app, [1400.0, 900.0], textures.clone()), "title-blocks", 1.0);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        w.rest();
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        // Held on the arrow.
        let target = hold_on_the_right_arrow(&mut w, "Frame");
        shot(&w, "held-frame-on-arrow");
        button(&mut w, target, false);
        w.rest();
        shot(&w, "frame-let-go-on-arrow");
        run_command(&mut w, "edit.undo", json!({}));
        w.rest();
        // Held over the page.
        for name in ["Frame", "Zones - 4"] {
            hold_over_the_page(&mut w, name, (3.07, 4.13));
            shot(&w, &format!("held-{}", name.replace(' ', "").to_lowercase()));
            let to = at(&w, 3.07, 4.13);
            button(&mut w, to, false);
            w.rest();
            run_command(&mut w, "edit.undo", json!({}));
            w.rest();
        }
        // Pointed at in the flyout.
        let mut from = open_the_right_flyout(&mut w);
        for (i, name) in ["zones4", "zones8", "frame"].into_iter().enumerate() {
            let tile = flyout_tiles(&w)[i];
            glide(&mut w, from, tile.center());
            from = tile.center();
            shot(&w, &format!("flyout-{name}"));
        }
        click(&mut w, from);
        w.rest();
        shot(&w, "frame-clicked");
    }
}
