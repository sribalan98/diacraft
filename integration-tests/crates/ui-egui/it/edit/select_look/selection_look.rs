//! What a net and a selection look like: a translucent grey veil with a one-pixel outline while the button is down and
//! nothing marked on the shapes under it; after the release a dark blue frame on each shape of a multiple selection (twice as thick on the primary), one thin grey
//! box with eight round handles and a rotation handle round the lot, a connector inside the net drawn again in the frame colour, green marks at a single connector's
//! ends. What is checked is what the last frame painted (the shapes egui was given), found by the colours of the theme's tokens; the sizes are points and do not
//! change with the zoom.

use diacraft_testkit::package::{cell, shape};
use diacraft_ui_egui::theme::{Tokens, select};
use egui::epaint::ColorMode;
use egui::{Color32, Modifiers, Pos2, Rect, Shape, pos2};
use serde_json::json;

use crate::edit::draw::lock_ghost::{execute, protect, select, window};
use crate::edit::text::editing::{at, edit_window, frame_of, shape_ids, three_shapes};
use crate::features::operations::operations::developer_window;
use crate::files::fixture::{placed, rectangle};
use crate::support::{Rest, TempDir, Window, button, click, move_to, run_command};

/// The three shapes: the rectangle (3, 6), the diamond (7, 6) and the ellipse (5, 3), with the net that takes the rectangle and the diamond but not the ellipse.
pub(crate) const AROUND_TWO: ((f64, f64), (f64, f64)) = ((1.5, 7.2), (8.6, 4.2));

/// Every shape the last frame painted, groups opened, in painting order.
pub(crate) fn painted(w: &Window) -> Vec<Shape> {
    fn open(shape: &Shape, into: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(list) => list.iter().for_each(|s| open(s, into)),
            other => into.push(other.clone()),
        }
    }
    let mut all = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut all);
    }
    all
}

fn solid(mode: &ColorMode) -> Option<Color32> {
    match mode {
        ColorMode::Solid(c) => Some(*c),
        ColorMode::UV(_) => None,
    }
}

/// The rectangles of the frame colour (or any outline colour) the last frame drew with a stroke of `width` points, whether as a rectangle or as a closed path round a
/// turned shape, as the places they cover.
pub(crate) fn outlines(w: &Window, colour: Color32, width: f32) -> Vec<Rect> {
    painted(w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Rect(r) if r.fill == Color32::TRANSPARENT && r.stroke.color == colour && (r.stroke.width - width).abs() < 1e-3 => Some(r.rect),
            Shape::Path(p) if p.closed && solid(&p.stroke.color) == Some(colour) && (p.stroke.width - width).abs() < 1e-3 => {
                Some(Rect::from_points(&p.points))
            }
            _ => None,
        })
        .collect()
}

/// The round handles drawn: filled with the handle colour and ringed in the box grey; their centres and their outer widths.
pub(crate) fn handles(w: &Window) -> Vec<(Pos2, f32)> {
    let t = Tokens::light();
    painted(w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Circle(c) if c.fill == t.handle_fill && c.stroke.color == t.select_box => Some((c.center, 2.0 * c.radius + c.stroke.width)),
            _ => None,
        })
        .collect()
}

/// Where the net is drawn (the rectangle with the veil's fill), if it is.
fn net(w: &Window, t: &Tokens) -> Option<Rect> {
    painted(w).into_iter().find_map(|s| match s {
        Shape::Rect(r) if r.fill == t.net_fill => Some(r.rect),
        _ => None,
    })
}

/// The marks of a selection: every shape the frame colour or the box grey was drawn with.
fn marks_of_selection(w: &Window, t: &Tokens) -> usize {
    painted(w)
        .into_iter()
        .filter(|s| match s {
            Shape::Rect(r) => r.stroke.color == t.select_frame || r.stroke.color == t.select_box,
            Shape::Path(p) => matches!(solid(&p.stroke.color), Some(c) if c == t.select_frame || c == t.select_box),
            Shape::Circle(c) => c.stroke.color == t.select_box,
            Shape::LineSegment { stroke, .. } => stroke.color == t.select_box || stroke.color == t.select_frame,
            _ => false,
        })
        .count()
}

/// Presses on bare page at `from` and drags to `to`, leaving the button down. → the two places, on the screen.
pub(crate) fn hold_net(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> (Pos2, Pos2) {
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, a);
    }
    button(w, a, true);
    for step in 1..=5 {
        move_to(w, a + (b - a) * (step as f32 / 5.0));
    }
    w.step();
    (a, b)
}

pub(crate) fn three() -> (Window, Vec<u32>) {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    // Nothing selected: a click on the bare page clears the ellipse the drop selected.
    crate::edit::text::editing::click_at(&mut w, 8.0, 1.5);
    assert!(w.state().selection().is_empty());
    (w, ids)
}

fn on_screen(w: &Window, id: u32) -> Rect {
    let (x, y, width, height) = frame_of(w, id);
    Rect::from_two_pos(at(w, x, y), at(w, x + width, y + height))
}

fn near(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() < 1.0 && (a.max - b.max).length() < 1.0
}

/// The net is a rectangle between the press and the pointer, filled with the veil and outlined by one solid pixel of grey, drawn **over** the picture of the
/// shapes, and it looks the same whichever way it is dragged.
#[test]
fn the_net_is_a_veil_with_a_one_pixel_outline_over_the_shapes() {
    let t = Tokens::light();
    let (mut w, _) = three();
    let (a, b) = hold_net(&mut w, (1.5, 7.2), (8.6, 4.2));
    assert!(w.state().edit_dragging());
    let rect = net(&w, &t).expect("the net is drawn while the button is down");
    assert!(near(rect, Rect::from_two_pos(a, b)), "{rect:?} is between the press and the pointer");
    let shapes = painted(&w);
    let (veil, veil_shape) = shapes
        .iter()
        .enumerate()
        .find_map(|(n, s)| match s {
            Shape::Rect(r) if r.fill == t.net_fill => Some((n, r.clone())),
            _ => None,
        })
        .expect("the veil");
    assert_eq!(veil_shape.stroke.color, t.net_line, "the outline is the net's grey");
    assert_eq!(veil_shape.stroke.width, select::NET_LINE, "and one pixel wide");
    let picture =
        shapes.iter().position(|s| matches!(s, Shape::Mesh(m) if m.texture_id != egui::TextureId::default())).expect("the picture of the shapes");
    assert!(picture < veil, "the shapes' picture ({picture}) is under the veil ({veil}): the veil is drawn over them");
    // The other way, lower right to upper left, looks the same.
    button(&mut w, b, false);
    w.rest();
    let (c, d) = hold_net(&mut w, (8.6, 4.2), (1.5, 7.2));
    let again = net(&w, &t).expect("the net is drawn the other way too");
    assert!(near(again, Rect::from_two_pos(c, d)), "{again:?}");
    assert!((again.size() - rect.size()).length() < 1.0, "the same net: {again:?} {rect:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The veil is a veil of light grey at about 40 percent: over white about #E5E5E5 and over a blue (#4D89BA) about #7B9EBB, within the readings' error. It is a
/// translucent token in both themes, and the outline is an opaque grey.
#[test]
fn the_veil_blends_as_the_spec_reads() {
    for t in [Tokens::light(), Tokens::dark()] {
        assert!(t.net_fill.a() > 80 && t.net_fill.a() < 130, "about 40 percent: {}", t.net_fill.a());
        assert_eq!(t.net_line.a(), 255);
        let over = |under: [u8; 3]| -> [u8; 3] {
            let a = f32::from(t.net_fill.a()) / 255.0;
            let mix = |fill: u8, under: u8| (f32::from(fill) + f32::from(under) * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
            [mix(t.net_fill.r(), under[0]), mix(t.net_fill.g(), under[1]), mix(t.net_fill.b(), under[2])]
        };
        let white = over([255, 255, 255]);
        assert!(white.iter().all(|c| c.abs_diff(0xE5) <= 4), "over white {white:?}");
        let blue = over([0x4D, 0x89, 0xBA]);
        assert!(blue[0].abs_diff(0x7B) <= 4 && blue[1].abs_diff(0x9E) <= 4 && blue[2].abs_diff(0xBB) <= 4, "over blue {blue:?}");
    }
}

/// Nothing is marked on any shape while the button is down: a shape wholly inside the net and one only partly inside look alike.
#[test]
fn nothing_is_marked_before_the_release() {
    let t = Tokens::light();
    let (mut w, _) = three();
    // The net takes the rectangle and half of the ellipse's box.
    hold_net(&mut w, (1.5, 7.2), (5.2, 2.5));
    assert!(net(&w, &t).is_some());
    assert_eq!(marks_of_selection(&w, &t), 0, "no frame, handle or box while the button is down");
    assert!(w.state().selection().is_empty(), "and nothing is selected yet");
}

/// On the release the veil and its outline go and the marks come in the same frame; the net selects what lies wholly inside it.
#[test]
fn the_net_goes_on_the_release_and_the_marks_come_in_the_same_frame() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    assert!(net(&w, &t).is_some());
    button(&mut w, b, false);
    assert!(net(&w, &t).is_none(), "the veil goes in the frame of the release");
    assert_eq!(w.state().selection(), &ids[..2], "the rectangle and the diamond, not the ellipse (partly inside is not inside)");
    assert!(!outlines(&w, t.select_frame, select::FRAME).is_empty(), "and the frames are there in that frame");
    assert!(painted(&w).iter().all(|s| !matches!(s, Shape::Rect(r) if r.stroke.color == t.net_line)), "no outline of the net is left");
}

/// The veil shows from the first movement: there is no dead zone between the press and the first veil.
#[test]
fn the_veil_shows_from_the_first_movement() {
    let t = Tokens::light();
    let (mut w, _) = three();
    let a = at(&w, 8.0, 1.5);
    for _ in 0..3 {
        move_to(&mut w, a);
    }
    button(&mut w, a, true);
    assert!(net(&w, &t).is_none(), "no veil at the press: the net has no size");
    move_to(&mut w, a + egui::vec2(2.0, 1.0));
    let rect = net(&w, &t).expect("a small veil with the first movement");
    assert!(rect.width() > 1.0 && rect.width() < 4.0, "{rect:?}");
    button(&mut w, a + egui::vec2(2.0, 1.0), false);
    assert!(net(&w, &t).is_none());
}

/// The pointer is a crosshair from the press on bare page to the release, and the arrow before and after.
#[test]
fn the_pointer_is_a_crosshair_from_the_press_to_the_release() {
    let (mut w, _) = three();
    let a = at(&w, 8.0, 1.5);
    for _ in 0..3 {
        move_to(&mut w, a);
    }
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Default, "the arrow before the press");
    button(&mut w, a, true);
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Crosshair, "a crosshair at the press");
    move_to(&mut w, a + egui::vec2(60.0, 40.0));
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Crosshair, "and while it is dragged");
    button(&mut w, a + egui::vec2(60.0, 40.0), false);
    w.step();
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Default, "the arrow again after the release");
}

/// Every shape of a multiple selection has a frame of two points on its own box; the primary (the one selected first) has a frame of four.
#[test]
fn each_shape_of_a_multiple_selection_has_a_frame_and_the_primary_a_thicker_one() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, (1.0, 7.5), (9.0, 1.8));
    button(&mut w, b, false);
    w.rest();
    assert_eq!(w.state().selection(), ids.as_slice(), "all three");
    let thin = outlines(&w, t.select_frame, select::FRAME);
    let thick = outlines(&w, t.select_frame, select::FRAME_PRIMARY);
    assert_eq!(thin.len(), 2, "two ordinary frames: {thin:?}");
    assert_eq!(thick.len(), 1, "one primary frame: {thick:?}");
    assert!(
        near(thick[0], on_screen(&w, ids[0])),
        "the primary is the first selected (the backmost of a net's): {:?} against {:?}",
        thick[0],
        on_screen(&w, ids[0])
    );
    for id in &ids[1..] {
        let expected = on_screen(&w, *id);
        assert!(thin.iter().any(|r| near(*r, expected)), "shape {id} has a frame on its own box {expected:?}: {thin:?}");
    }
}

/// A Ctrl-click on a shape adds it with a plain frame and the primary keeps its thick one; removing the primary hands the thick frame to the first that is left.
#[test]
fn the_thick_frame_follows_the_primary() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    // Ctrl-click the ellipse: it joins, with a plain frame.
    crate::edit::text::editing::click_with(&mut w, (5.0, 3.0), Modifiers::CTRL);
    assert_eq!(w.state().selection(), ids.as_slice());
    let thick = outlines(&w, t.select_frame, select::FRAME_PRIMARY);
    assert_eq!((thick.len(), outlines(&w, t.select_frame, select::FRAME).len()), (1, 2));
    assert!(near(thick[0], on_screen(&w, ids[0])));
    // Ctrl-click the primary: it goes and the thick frame passes to the next.
    crate::edit::text::editing::click_with(&mut w, (3.0, 6.0), Modifiers::CTRL);
    assert_eq!(w.state().selection(), &ids[1..]);
    let thick = outlines(&w, t.select_frame, select::FRAME_PRIMARY);
    assert_eq!(thick.len(), 1);
    assert!(near(thick[0], on_screen(&w, ids[1])), "{:?}", thick[0]);
}

/// A multiple selection has one thin grey box round all of it, with eight round handles on its line (four corners and four side middles) and the rotation handle
/// above the top middle; no handle belongs to any single shape.
#[test]
fn a_multiple_selection_has_one_box_with_eight_round_handles() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    let boxes = outlines(&w, t.select_box, select::BOX_LINE);
    assert_eq!(boxes.len(), 1, "one box: {boxes:?}");
    let expected = on_screen(&w, ids[0]).union(on_screen(&w, ids[1])).expand(select::BOX_MARGIN);
    assert!(near(boxes[0], expected), "the box takes in every member, with its margin: {:?} against {expected:?}", boxes[0]);
    let found = handles(&w);
    assert_eq!(found.len(), 8, "eight handles: {found:?}");
    let r = boxes[0];
    let spots =
        [r.left_top(), r.center_top(), r.right_top(), r.right_center(), r.right_bottom(), r.center_bottom(), r.left_bottom(), r.left_center()];
    for spot in spots {
        assert!(found.iter().any(|(c, _)| (*c - spot).length() < 1.0), "a handle at {spot:?}: {found:?}");
    }
    for (_, width) in &found {
        assert!((width - select::HANDLE).abs() < 0.1 && (11.0..=12.0).contains(width), "handles are 11 to 12 across: {width}");
    }
    // The rotation handle: a stem from the top middle handle up to a glyph.
    let stems: Vec<[Pos2; 2]> = painted(&w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::LineSegment { points, stroke } if stroke.color == t.select_box && (stroke.width - select::ROTATE_STEM).abs() < 1e-3 => {
                Some(points)
            }
            _ => None,
        })
        .collect();
    assert_eq!(stems.len(), 1, "one stem: {stems:?}");
    assert!((stems[0][0].x - r.center().x).abs() < 1.0 && (stems[0][1].x - r.center().x).abs() < 1.0, "above the top middle: {stems:?}");
    assert!(stems[0][0].y < r.top() && stems[0][1].y < stems[0][0].y, "going up from the box: {stems:?}");
    // The shapes themselves wear no handle: the eight are the box's.
    assert_eq!(w.state().ui_panics(), 0);
}

/// The rotation handle has the proportions of the handle it is drawn beside: with handles of 12, the glyph is 19 to 24 across, the stem 18 to 23 long and
/// the glyph's centre 35 to 38 above the box line.
#[test]
fn the_rotation_handle_has_the_documented_proportions() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    let _ = ids;
    let r = outlines(&w, t.select_box, select::BOX_LINE)[0];
    let stem = painted(&w)
        .into_iter()
        .find_map(|s| match s {
            Shape::LineSegment { points, stroke } if stroke.color == t.select_box && (stroke.width - select::ROTATE_STEM).abs() < 1e-3 => {
                Some(points)
            }
            _ => None,
        })
        .expect("a stem");
    let length = (stem[0] - stem[1]).length();
    assert!((18.0..=23.0).contains(&length), "stem {length}");
    let ring: Vec<Pos2> = painted(&w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Path(p) if !p.closed && solid(&p.stroke.color) == Some(t.select_box) && (p.stroke.width - select::ROTATE_RING).abs() < 1e-3 => {
                Some(p.points)
            }
            _ => None,
        })
        .max_by_key(|points| points.len())
        .expect("the glyph's ring");
    let bounds = Rect::from_points(&ring);
    let across = bounds.width() + select::ROTATE_RING;
    assert!((19.0..=24.0).contains(&across), "glyph {across}");
    // The ring runs round most of the circle, so its bounds are as wide as the circle and reach its bottom.
    let centre_y = bounds.bottom() + select::ROTATE_RING / 2.0 - across / 2.0;
    let above = r.top() - centre_y;
    assert!((35.0..=38.0).contains(&above), "centre {above} above the box line");
}

/// A single selected shape has no frame and no primary mark: one box on the shape's own box (no margin), eight handles and the rotation handle.
#[test]
fn a_single_selection_has_the_box_and_the_handles_and_no_frame() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    crate::edit::text::editing::click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection(), &ids[..1]);
    assert!(outlines(&w, t.select_frame, select::FRAME).is_empty() && outlines(&w, t.select_frame, select::FRAME_PRIMARY).is_empty(), "no frame");
    let boxes = outlines(&w, t.select_box, select::BOX_LINE);
    assert_eq!(boxes.len(), 1);
    assert!(near(boxes[0], on_screen(&w, ids[0])), "the box is the shape's own: {:?}", boxes[0]);
    assert_eq!(handles(&w).len(), 8);
    assert!(
        painted(&w).iter().any(|s| matches!(s, Shape::LineSegment { stroke, .. } if stroke.color == t.select_box)),
        "and the rotation handle's stem"
    );
}

/// The sizes are screen points: the frames, the box line, the handles and the margin keep their size at any zoom.
#[test]
fn the_marks_keep_their_size_whatever_the_zoom() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    let widths_at_100 = (handles(&w).first().map(|h| h.1), outlines(&w, t.select_frame, select::FRAME_PRIMARY).len());
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
    w.rest();
    let found = handles(&w);
    assert!(found.iter().all(|(_, width)| (width - select::HANDLE).abs() < 0.1), "handles are as wide as at 100%: {found:?}");
    assert_eq!(widths_at_100.0.map(|w| w.round()), Some(select::HANDLE.round()));
    assert_eq!(outlines(&w, t.select_frame, select::FRAME_PRIMARY).len(), 1, "the frame is as thick at 200% as at 100%");
    assert_eq!(outlines(&w, t.select_frame, select::FRAME).len(), 1);
    let boxes = outlines(&w, t.select_box, select::BOX_LINE);
    let expected = on_screen(&w, ids[0]).union(on_screen(&w, ids[1])).expand(select::BOX_MARGIN);
    assert!(near(boxes[0], expected), "the margin is points at any zoom: {:?} against {expected:?}", boxes[0]);
}

/// A connector wholly inside the net joins the selection and is drawn again along its own path in the frame colour at two points (four for the primary); one with an end
/// outside is not selected and is left as it was.
#[test]
fn a_connector_inside_the_net_is_drawn_again_in_the_frame_colour() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let inside = w.state_mut().execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}, "page": page})).unwrap();
    let outside = w.state_mut().execute("connector.add", &json!({"from": {"id": ids[2]}, "to": {"id": ids[0]}, "page": page})).unwrap();
    w.rest();
    let (inside, outside) = (inside["id"].as_u64().unwrap() as u32, outside["id"].as_u64().unwrap() as u32);
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    let selected = w.state().selection().to_vec();
    assert!(selected.contains(&inside), "the connector between the two is selected: {selected:?}");
    assert!(!selected.contains(&outside), "the one that leaves the net is not: {selected:?}");
    let lines: Vec<(f32, Vec<Pos2>)> = painted(&w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Path(p) if !p.closed && solid(&p.stroke.color) == Some(t.select_frame) => Some((p.stroke.width, p.points)),
            Shape::LineSegment { points, stroke } if stroke.color == t.select_frame => Some((stroke.width, points.to_vec())),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1, "the one connector's path, once: {lines:?}");
    assert!((lines[0].0 - select::FRAME).abs() < 1e-3, "two points wide: {}", lines[0].0);
    // It runs between the two shapes along y = 6 (screen), not along the box.
    let (y, left, right) = (at(&w, 5.0, 6.0).y, at(&w, 3.7, 6.0).x, at(&w, 6.3, 6.0).x);
    assert!(lines[0].1.iter().all(|p| (p.y - y).abs() < 2.0), "{:?}", lines[0].1);
    assert!(lines[0].1.iter().any(|p| p.x > left) && lines[0].1.iter().any(|p| p.x < right));
}

/// A single selected connector shows its two ends: a green disc where it is glued, and a square where it is free.
#[test]
fn the_ends_of_a_single_selected_connector_are_marked_green_when_glued_and_square_when_free() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let glued = w.state_mut().execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}, "page": page})).unwrap();
    let free = w.state_mut().execute("connector.add", &json!({"from": {"x": 1.0, "y": 2.0}, "to": {"x": 2.5, "y": 1.2}, "page": page})).unwrap();
    w.rest();
    let discs = |w: &Window| painted(w).into_iter().filter(|s| matches!(s, Shape::Circle(c) if c.fill == t.glue_on)).count();
    let squares = |w: &Window| {
        painted(w).into_iter().filter(|s| matches!(s, Shape::Rect(r) if r.stroke.color == t.select_box && r.rect.width() < select::HANDLE)).count()
    };
    run_command(&mut w, "edit.select", json!({"ids": [glued["id"].as_u64().unwrap()]}));
    assert_eq!((discs(&w), squares(&w)), (2, 0), "both ends glued: two green discs");
    run_command(&mut w, "edit.select", json!({"ids": [free["id"].as_u64().unwrap()]}));
    assert_eq!((discs(&w), squares(&w)), (0, 2), "both ends free: two squares");
    assert!(outlines(&w, t.select_frame, select::FRAME).is_empty(), "no frame on a connector alone");
}

/// A group alone is one box with the handles and no frame on its members.
#[test]
fn a_group_alone_is_one_box_with_the_handles_and_no_member_frames() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
    run_command(&mut w, "shape.group", json!({"ids": [ids[0], ids[1]]}));
    let group = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    assert_eq!(w.state().selection(), &[group]);
    assert!(
        outlines(&w, t.select_frame, select::FRAME).is_empty() && outlines(&w, t.select_frame, select::FRAME_PRIMARY).is_empty(),
        "no member frame"
    );
    assert_eq!(outlines(&w, t.select_box, select::BOX_LINE).len(), 1, "one box");
    assert_eq!(handles(&w).len(), 8, "eight handles");
}

/// The marks are readable in the dark theme: the dark theme draws with its own tokens, and its frame can be seen on the white page and on the dark workspace round it;
/// the grey marks can be seen on both themes' workspace.
#[test]
fn the_marks_are_drawn_in_the_dark_themes_tokens_and_can_be_seen() {
    let (mut w, ids) = three();
    run_command(&mut w, "window.theme", json!({"theme": "dark"}));
    let t = Tokens::dark();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    assert!(net(&w, &t).is_some(), "the net is drawn in the dark theme");
    button(&mut w, b, false);
    w.rest();
    assert_eq!(w.state().selection(), &ids[..2]);
    assert_eq!(outlines(&w, t.select_frame, select::FRAME_PRIMARY).len(), 1, "the dark theme's frame colour");
    assert_eq!(outlines(&w, t.select_box, select::BOX_LINE).len(), 1);
    assert_ne!(Tokens::light().select_frame, t.select_frame, "the dark theme has a blue of its own");
    let contrast = |a: Color32, b: Color32| {
        let lum = |c: Color32| {
            let f = |v: u8| {
                let v = f64::from(v) / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    };
    for t in [Tokens::light(), Tokens::dark()] {
        for ground in [t.page_fill, t.canvas_fill] {
            assert!(contrast(t.select_frame, ground) >= 3.0, "the frame on {ground:?}: {}", contrast(t.select_frame, ground));
            assert!(contrast(t.select_box, ground) >= 1.9, "the grey on {ground:?}: {}", contrast(t.select_box, ground));
            assert!(contrast(t.net_line, ground) >= 1.5, "the net's outline on {ground:?}: {}", contrast(t.net_line, ground));
        }
    }
}

/// The handles of a combined box are not working handles yet: a click on one keeps the selection and sends nothing, where a click on the bare page clears it.
#[test]
fn a_click_on_a_handle_of_the_combined_box_keeps_the_selection() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    let corner = handles(&w).into_iter().map(|(c, _)| c).min_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y))).unwrap();
    let revision = w.state().session().revision();
    click(&mut w, corner);
    w.rest();
    assert_eq!(w.state().selection(), &ids[..2], "the selection is kept");
    assert_eq!(w.state().session().revision(), revision, "and nothing is sent");
    assert_eq!(outlines(&w, t.select_frame, select::FRAME_PRIMARY).len(), 1);
    // A click on bare page well away from the box clears it.
    crate::edit::text::editing::click_at(&mut w, 8.0, 1.5);
    assert!(w.state().selection().is_empty());
    let _ = pos2(0.0, 0.0);
}

/// Escape in the middle of a net drops it: the veil goes at once and nothing is selected when the button comes up.
#[test]
fn escape_drops_the_net_and_selects_nothing() {
    let t = Tokens::light();
    let (mut w, _) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    assert!(net(&w, &t).is_some());
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    assert!(net(&w, &t).is_none(), "the veil is gone");
    button(&mut w, b, false);
    w.rest();
    assert!(w.state().selection().is_empty(), "and the net took nothing");
    assert_eq!(marks_of_selection(&w, &t), 0);
}

// ---- a shape locked against turning has no rotation handle ---------------------------------------------------------------------------

/// The stems and the rings of the rotation handle the last frame drew.
fn rotation_marks(w: &Window) -> (usize, usize) {
    let t = Tokens::light();
    let all = painted(w);
    let stems = all
        .iter()
        .filter(
            |s| matches!(s, Shape::LineSegment { stroke, .. } if stroke.color == t.select_box && (stroke.width - select::ROTATE_STEM).abs() < 1e-3),
        )
        .count();
    let rings = all
        .iter()
        .filter(|s| matches!(s, Shape::Path(p) if !p.closed && solid(&p.stroke.color) == Some(t.select_box) && (p.stroke.width - select::ROTATE_RING).abs() < 1e-3))
        .count();
    (stems, rings)
}

fn lock_rotate(w: &mut Window, id: u32, on: u8) {
    run_command(w, "sheet.set_cell", json!({"id": id, "cell": "LockRotate", "formula": on.to_string()}));
    w.rest();
}

/// Where the rotation handle of an upright box is on the screen: 36 points above the middle of its top edge.
fn handle_above(w: &Window, id: u32) -> Pos2 {
    let (x, y, width, height) = frame_of(w, id);
    at(w, x + width / 2.0, y + height) - egui::vec2(0.0, select::ROTATE_CENTRE)
}

fn cursor_at(w: &mut Window, p: Pos2) -> egui::CursorIcon {
    for _ in 0..3 {
        move_to(w, p);
    }
    w.output().platform_output.cursor_icon
}

/// Presses at `from` and drags to `from + by`, leaving the button down.
fn press_drag(w: &mut Window, from: Pos2, by: egui::Vec2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + by * (step as f32 / 5.0));
    }
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn angle_degrees(w: &Window, id: u32) -> f64 {
    let doc = w.state().session().document().unwrap();
    diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap().angle.to_degrees()
}

/// A rectangle with `LockRotate` 1 shows no rotation handle (the eight sizing handles stay); the pointer at the handle's place is the plain
/// arrow; a press there over empty paper starts a net that clears the selection, and no command is sent. With the lock off the handle is back and turns the shape.
#[test]
fn a_shape_locked_against_turning_has_no_rotation_handle_and_a_press_there_is_empty_paper() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    crate::edit::text::editing::click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection(), &ids[..1]);
    assert_eq!(rotation_marks(&w), (1, 1), "the handle of an unlocked rectangle");
    lock_rotate(&mut w, ids[0], 1);
    assert_eq!(rotation_marks(&w), (0, 0), "no rotation handle on a locked rectangle");
    assert_eq!(handles(&w).len(), 8, "its sizing handles stay: LockRotate locks turning only");
    let spot = handle_above(&w, ids[0]);
    assert_eq!(cursor_at(&mut w, spot), egui::CursorIcon::Default, "the plain arrow where the handle would be");
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    press_drag(&mut w, spot, egui::vec2(60.0, -40.0));
    assert!(net(&w, &t).is_some(), "the press is on empty paper: a net");
    assert_eq!(w.state().drag_preview().and_then(|d| d.turned), None, "no turn is previewed");
    button(&mut w, spot + egui::vec2(60.0, -40.0), false);
    w.rest();
    assert!(w.state().selection().is_empty(), "the net cleared the selection: {:?}", w.state().selection());
    assert_eq!((w.state().session().revision(), undo_steps(&w)), (revision, steps), "no command, no undo step");
    assert!(angle_degrees(&w, ids[0]).abs() < 1e-9);
    // The lock off: the handle is there, the pointer is the grab hand, and a drag turns the rectangle.
    lock_rotate(&mut w, ids[0], 0);
    crate::edit::text::editing::click_at(&mut w, 3.0, 6.0);
    assert_eq!(rotation_marks(&w), (1, 1), "the handle is back");
    let spot = handle_above(&w, ids[0]);
    assert_eq!(cursor_at(&mut w, spot), egui::CursorIcon::Grab);
    let revision = w.state().session().revision();
    press_drag(&mut w, spot, egui::vec2(100.0, 80.0));
    button(&mut w, spot + egui::vec2(100.0, 80.0), false);
    w.rest();
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    assert!(angle_degrees(&w, ids[0]).abs() > 1.0, "the shape turned: {}", angle_degrees(&w, ids[0]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A line that `LockWidth`, `LockBegin` or `LockEnd` holds does not turn, so the box round such lines has no rotation handle; a free line in it brings it back.
#[test]
fn the_box_round_lines_locked_in_width_or_at_an_end_has_no_rotation_handle() {
    for lock in ["width", "begin", "end"] {
        let mut w = window();
        // Two lines that cross no other and are not parallel.
        let ids = [[[2.0, 5.0], [3.5, 6.0]], [[5.0, 6.0], [6.5, 5.0]]].map(|points| {
            let drawn = execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": points}));
            u32::try_from(drawn["id"].as_u64().unwrap()).unwrap()
        });
        protect(&mut w, ids[0], &[lock]);
        select(&mut w, &ids);
        assert_eq!(rotation_marks(&w), (1, 1), "{lock}: one line of the two can turn");
        protect(&mut w, ids[1], &[lock]);
        select(&mut w, &ids);
        assert_eq!(rotation_marks(&w), (0, 0), "{lock}: neither line can turn");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Where the handle of a locked shape would be, a press with another shape under it selects that shape.
#[test]
fn a_press_where_the_handle_of_a_locked_shape_would_be_selects_the_shape_under_it() {
    let (mut w, ids) = three();
    // A second rectangle over the place of the handle (3, 6.875 inches), clear of the first rectangle (y 5.5 to 6.5).
    let under =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 7.3})).unwrap()["id"].as_u64().unwrap() as u32;
    w.rest();
    lock_rotate(&mut w, ids[0], 1);
    w.state_mut().select(&ids[..1]);
    w.rest();
    let spot = handle_above(&w, ids[0]);
    assert!(Rect::from_two_pos(on_screen(&w, under).min, on_screen(&w, under).max).contains(spot), "the fixture puts the other rectangle there");
    let steps = undo_steps(&w);
    crate::support::click(&mut w, spot);
    w.rest();
    assert_eq!(w.state().selection(), [under], "the shape under the place is selected");
    assert_eq!(undo_steps(&w), steps, "no command");
}

/// R46 for several shapes (ours; a multiple selection was not read): the one box keeps its rotation handle while a shape in it can turn, and turns the shapes that can;
/// with every shape locked there is no handle, and a press where it would be is a press on empty paper.
#[test]
fn the_combined_box_keeps_its_rotation_handle_while_a_shape_in_it_can_turn() {
    let t = Tokens::light();
    let (mut w, ids) = three();
    let (_, b) = hold_net(&mut w, AROUND_TWO.0, AROUND_TWO.1);
    button(&mut w, b, false);
    w.rest();
    lock_rotate(&mut w, ids[0], 1);
    assert_eq!(rotation_marks(&w), (1, 1), "one shape can still turn");
    let r = outlines(&w, t.select_box, select::BOX_LINE)[0];
    let glyph = r.center_top() - egui::vec2(0.0, select::ROTATE_CENTRE);
    assert_eq!(cursor_at(&mut w, glyph), egui::CursorIcon::Grab);
    press_drag(&mut w, glyph, egui::vec2(200.0, 150.0));
    button(&mut w, glyph + egui::vec2(200.0, 150.0), false);
    w.rest();
    assert!(angle_degrees(&w, ids[0]).abs() < 1e-9, "the locked shape is left as it was");
    assert!(angle_degrees(&w, ids[1]).abs() > 1.0, "the other turned: {}", angle_degrees(&w, ids[1]));
    run_command(&mut w, "edit.undo", json!({}));
    lock_rotate(&mut w, ids[1], 1);
    assert_eq!(rotation_marks(&w), (0, 0), "every shape locked: no handle");
    assert_eq!(handles(&w).len(), 8, "the sizing handles of the box stay");
    let r = outlines(&w, t.select_box, select::BOX_LINE)[0];
    let glyph = r.center_top() - egui::vec2(0.0, select::ROTATE_CENTRE);
    assert_eq!(cursor_at(&mut w, glyph), egui::CursorIcon::Default);
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    press_drag(&mut w, glyph, egui::vec2(60.0, -20.0));
    assert!(net(&w, &t).is_some(), "the press is on empty paper");
    button(&mut w, glyph + egui::vec2(60.0, -20.0), false);
    w.rest();
    assert!(w.state().selection().is_empty());
    assert_eq!((w.state().session().revision(), undo_steps(&w)), (revision, steps), "no command, no undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the cells that turn marks off -------------------------------------------------------------------------------------

/// The rotation glyphs drawn: the arc of the box grey.
fn glyphs(w: &Window) -> usize {
    let t = Tokens::light();
    painted(w)
        .into_iter()
        .filter(|s| match s {
            Shape::Path(p) => !p.closed && solid(&p.stroke.color) == Some(t.select_box) && (p.stroke.width - select::ROTATE_RING).abs() < 1e-3,
            _ => false,
        })
        .count()
}

/// A window with a plain square, the first shape, and a second one, with `extra` cells on the first.
fn two_with(dir: &TempDir, extra: &str) -> Window {
    let square = |id: u32, x: f64, extra: &str| {
        shape(
            id,
            &[placed(x, 3.0, 2.0, 2.0), cell("FillPattern", "1"), cell("FillForegnd", "#FF0000"), extra.to_owned(), rectangle(2.0, 2.0)].concat(),
        )
    };
    developer_window(dir, &[square(1, 3.0, extra), square(2, 6.0, "")].concat(), [1280.0, 900.0])
}

fn marks_of_one(dir: &TempDir, extra: &str) -> (usize, usize, usize) {
    let t = Tokens::light();
    let mut w = two_with(dir, extra);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    (outlines(&w, t.select_box, select::BOX_LINE).len(), handles(&w).len(), glyphs(&w))
}

/// `NoAlignBox` leaves out the thin line and keeps the eight handles and the rotation handle. `NoObjHandles` leaves out the handles.
#[test]
fn no_align_box_leaves_out_the_line_and_no_obj_handles_the_handles() {
    for (extra, want) in [
        (String::new(), (1, 8, 1)),
        (cell("NoAlignBox", "1"), (0, 8, 1)),
        (cell("NoObjHandles", "1"), (1, 0, 0)),
        ([cell("NoAlignBox", "1"), cell("NoObjHandles", "1")].concat(), (0, 0, 0)),
    ] {
        let dir = TempDir::new("select-cells");
        assert_eq!(marks_of_one(&dir, &extra), want, "(box line, handles, rotation glyph) with `{extra}`");
    }
}

/// With `NoObjHandles` a press where a handle would be is a press on the shape: it moves and keeps its size.
#[test]
fn a_shape_with_no_obj_handles_is_not_sized_by_a_drag_of_its_corner() {
    let dir = TempDir::new("select-no-handles");
    let mut w = two_with(&dir, &cell("NoObjHandles", "1"));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    crate::edit::text::editing::drag_with(&mut w, (5.0, 5.0), (5.5, 5.5), Modifiers::NONE);
    let (_, _, width, height) = frame_of(&w, 1);
    assert_eq!((width, height), (2.0, 2.0));
}

/// A shape with `NoAlignBox` selected with a plain one has no frame of its own and counts in the box round both.
#[test]
fn a_shape_with_no_align_box_counts_in_the_box_round_several() {
    let t = Tokens::light();
    let dir = TempDir::new("select-several-cells");
    let mut w = two_with(&dir, &cell("NoAlignBox", "1"));
    run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
    let frames: usize = outlines(&w, t.select_frame, select::FRAME).len() + outlines(&w, t.select_frame, select::FRAME_PRIMARY).len();
    assert_eq!(frames, 1, "only the plain shape has a frame of its own");
    let combined = outlines(&w, t.select_box, select::BOX_LINE);
    assert_eq!(combined.len(), 1);
    let expected = on_screen(&w, 1).union(on_screen(&w, 2)).expand(select::BOX_MARGIN);
    assert!(near(combined[0], expected), "{:?} against {expected:?}", combined[0]);
    assert_eq!(handles(&w).len(), 8);
}

/// Nearly every connector in files has `NoAlignBox` 1: it looks as one without it does, with its two ends.
#[test]
fn a_connector_with_no_align_box_looks_as_one_without_it() {
    let t = Tokens::light();
    let dir = TempDir::new("select-connector-cells");
    let mut w = two_with(&dir, "");
    let wire =
        w.state_mut().execute("connector.add", &json!({"from": {"x": 3.0, "y": 7.0}, "to": {"x": 7.0, "y": 8.0}})).unwrap()["id"].as_u64().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [wire]}));
    let before = marks_of_selection(&w, &t);
    w.state_mut().execute("sheet.set_cells", &json!({"id": wire, "writes": [{"cell": "NoAlignBox", "formula": "1"}]})).unwrap();
    w.rest();
    assert_eq!(marks_of_selection(&w, &t), before, "a connector has no box either way");
    assert!(before > 0, "and it has its ends");
}
