//! The shape extension lines under a drawing tool: the pointer goes near a segment, dotted lines show, and what is
//! drawn lands on them. The pointer and the keyboard are given to egui as a person's would be.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::snap::{Extension, OPTIONS, SnapMark};
use diacraft_ui_egui::work;
use egui::{Color32, Key, Modifiers, Pos2, vec2};
use serde_json::{Map, Value, json};

use crate::edit::text::editing::{at, click_at, edit_window, hold, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, move_to, press, run_command};

type P = (f64, f64);

/// Turns Snap to shape extensions and the options `on` on, and every other option of the dialog off.
fn only(w: &mut Window, on: &[&str]) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue" | "snap_extensions") || on.contains(&o.name)))).collect();
    run_command(w, "snap.set", Value::Object(options));
}

fn draw(w: &mut Window, tool: &str, a: P, b: P) -> u32 {
    run_command(w, "shape.draw", json!({"page": 1, "tool": tool, "points": [a, b]}));
    *shape_ids(w).last().unwrap()
}

/// A window with a line from (1, 1) to (2, 2), the options `on`, and the Line tool on.
fn window_with_a_slope(on: &[&str]) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    only(&mut w, on);
    let slope = draw(&mut w, "line", (1.0, 1.0), (2.0, 2.0));
    key(&mut w, Key::Num6, ctrl());
    (w, slope)
}

/// The place on the screen `off` points from the place `p` of the page: the numbers of the tests hold at any zoom.
fn off(w: &Window, p: P, off: (f32, f32)) -> Pos2 {
    at(w, p.0, p.1) + vec2(off.0, off.1)
}

/// Takes the pointer to `spot` and lets the window answer, the page's reader too. A window with a drag on paints every frame and never comes to rest, so frames are counted.
fn go(w: &mut Window, spot: Pos2) {
    move_to(w, spot);
    w.step();
    w.step();
}

/// Takes the pointer to the place `by` points from the place `p` of the page.
fn go_by(w: &mut Window, p: P, by: (f32, f32)) {
    let spot = off(w, p, by);
    go(w, spot);
}

fn ends(w: &Window, id: u32) -> (P, P) {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap());
    let number = |cell: &str| {
        let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct(cell));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
    };
    ((number("BeginX"), number("BeginY")), (number("EndX"), number("EndY")))
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

/// The extension marks among `marks`: the kind, whether the place was pulled to it, and where the line ends.
fn extensions(marks: &[SnapMark]) -> Vec<(Extension, bool, P)> {
    marks
        .iter()
        .filter_map(|m| if let SnapMark::Extension { kind, points, hit, .. } = m { Some((*kind, *hit, *points.last()?)) } else { None })
        .collect()
}

fn shown(w: &Window) -> Vec<(Extension, bool, P)> {
    extensions(w.state().extension_marks())
}

/// V14 with the pointer: near the end of a line its extension shows as a stub, before any press; along it the place is on it; a press there begins the new line on it, and a release
/// on it ends one on it, as the drag's preview showed.
#[test]
fn a_line_begins_and_ends_on_the_extension_of_a_line_the_pointer_came_near() {
    let (mut w, _) = window_with_a_slope(&["ext_linear"]);
    let by = off(&w, (2.0, 2.0), (-6.0, 4.0));
    go(&mut w, by);
    assert!(matches!(shown(&w).as_slice(), [(Extension::Linear, false, _)]), "a stub shows: {:?}", shown(&w));
    let told = &w.state().window_state()["extensionMarks"];
    assert_eq!((&told[0]["mark"], &told[0]["option"], &told[0]["hit"]), (&json!("extension"), &json!("ext_linear"), &json!(false)), "{told}");
    let spot = off(&w, (3.0, 3.0), (4.0, 4.0));
    go(&mut w, spot);
    assert!(matches!(shown(&w).as_slice(), [(Extension::Linear, true, p)] if near(*p, (3.0, 3.0))), "followed: {:?}", shown(&w));
    // Begun on the extension.
    button(&mut w, spot, true);
    let free = at(&w, 5.0, 1.0);
    go(&mut w, free);
    button(&mut w, free, false);
    w.rest();
    let first = *shape_ids(&w).last().unwrap();
    let (begin, end) = ends(&w, first);
    assert!(near(begin, (3.0, 3.0)) && near(end, (5.0, 1.0)), "{begin:?} {end:?}");
    // Ended on it: the pointer goes near the first line during the drag.
    let start = at(&w, 6.0, 1.0);
    go(&mut w, start);
    button(&mut w, start, true);
    go(&mut w, by);
    let spot = off(&w, (3.5, 3.5), (-3.0, -5.0));
    go(&mut w, spot);
    let preview = w.state().drag_preview().expect("the drag is on");
    let (kind, hit, to) = *extensions(&preview.marks).iter().find(|m| m.1).expect("followed");
    assert!(kind == Extension::Linear && hit);
    button(&mut w, spot, false);
    w.rest();
    let (begin, end) = ends(&w, *shape_ids(&w).last().unwrap());
    assert!(near(begin, (6.0, 1.0)) && near(end, to) && (end.0 - end.1).abs() < 1.0e-6, "where the preview had it: {end:?} {to:?}");
}

/// None with the option off, with Alt held, with the Connector tool, and for a shape that is moved; what was gone near goes with the tool and with Escape.
#[test]
fn no_extension_line_without_the_option_with_alt_or_under_another_tool() {
    let (mut w, _) = window_with_a_slope(&["ext_linear"]);
    let (by, spot) = (off(&w, (2.0, 2.0), (-6.0, 4.0)), off(&w, (3.0, 3.0), (4.0, 4.0)));
    let follow = |w: &mut Window| {
        go(w, by);
        go(w, spot);
        shown(w).iter().any(|m| m.1)
    };
    assert!(follow(&mut w));
    // Another tool and back: the line is near no more.
    key(&mut w, Key::Num1, ctrl());
    assert!(shown(&w).is_empty());
    key(&mut w, Key::Num6, ctrl());
    go(&mut w, spot + vec2(1.0, 0.0));
    assert!(shown(&w).is_empty(), "the tool had come near nothing since");
    // Escape in the middle of a stroke takes the stroke and what was gone near, and leaves the tool on.
    assert!(follow(&mut w));
    button(&mut w, spot, true);
    go_by(&mut w, (4.0, 4.0), (4.0, 4.0));
    key(&mut w, Key::Escape, Modifiers::NONE);
    button(&mut w, spot, false);
    go(&mut w, spot);
    assert!(shown(&w).is_empty() && w.state().tool().name() == "line");
    hold(&mut w, Modifiers::ALT);
    assert!(!follow(&mut w), "Alt leaves the place where the pointer is");
    hold(&mut w, Modifiers::NONE);
    run_command(&mut w, "snap.set", json!({"snap_extensions": false}));
    work::reset();
    assert!(!follow(&mut w) && work::work().hovers == 0, "with the option off nothing is asked");
    run_command(&mut w, "snap.set", json!({"snap_extensions": true}));
    for tool in [Key::Num1, Key::Num3] {
        key(&mut w, tool, ctrl());
        work::reset();
        assert!(!follow(&mut w) && work::work().hovers == 0, "nothing is asked under a tool that draws nothing: {tool:?}");
    }
}

/// Whether a line of `colour` as thick as a drawing tool's preview is painted.
fn painted(w: &Window, colour: Color32) -> bool {
    fn any(shape: &egui::Shape, colour: Color32) -> bool {
        match shape {
            egui::Shape::Vec(list) => list.iter().any(|s| any(s, colour)),
            egui::Shape::Path(path) => path.stroke.width == 1.75 && path.stroke.color == egui::epaint::ColorMode::Solid(colour),
            egui::Shape::LineSegment { stroke, .. } => stroke.width == 1.75 && stroke.color == colour,
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| any(&clipped.shape, colour))
}

/// While a tangent of a curve holds its end the line being drawn is red, and it is not while another extension line does.
#[test]
fn the_line_being_drawn_is_red_while_a_tangent_holds_its_end() {
    let mut w = edit_window([1280.0, 900.0]);
    only(&mut w, &["ext_tangents"]);
    draw(&mut w, "ellipse", (3.0, 4.0), (5.0, 6.0));
    draw(&mut w, "line", (1.0, 1.0), (2.0, 2.0));
    key(&mut w, Key::Num6, ctrl());
    let t = diacraft_ui_egui::theme::Tokens::light();
    let start = at(&w, 7.0, 7.0);
    go(&mut w, start);
    button(&mut w, start, true);
    let half = 0.5_f64.sqrt();
    let top = (4.0 + half, 5.0 + half);
    go_by(&mut w, (top.0, top.1), (0.0, 0.0));
    assert!(painted(&w, t.edit_line) && !painted(&w, t.compare_removed), "on the curve itself the line is as any");
    // 0.8 inch along the tangent of the circle at 45 degrees, 5 points off it.
    let along = (top.0 - 0.8 * half, top.1 + 0.8 * half);
    go_by(&mut w, along, (3.5, -3.5));
    assert!(painted(&w, t.compare_removed) && !painted(&w, t.edit_line), "red on the tangent");
    let spot = off(&w, along, (3.5, -3.5));
    button(&mut w, spot, false);
    w.rest();
    let (_, end) = ends(&w, *shape_ids(&w).last().unwrap());
    assert!(near(end, along), "{end:?} {along:?}");
    run_command(&mut w, "snap.set", json!({"ext_tangents": false, "ext_linear": true}));
    go(&mut w, start);
    button(&mut w, start, true);
    go_by(&mut w, (2.0, 2.0), (-6.0, 4.0));
    go_by(&mut w, (3.0, 3.0), (4.0, 4.0));
    assert!(extensions(&w.state().drag_preview().unwrap().marks).iter().any(|m| m.1) && !painted(&w, t.compare_removed));
}

/// The end of a line dragged with the Pointer Tool goes along the extension line of another, and stays where the preview had it.
#[test]
fn the_end_of_a_line_that_is_dragged_goes_along_an_extension_line() {
    let (mut w, _) = window_with_a_slope(&["ext_linear"]);
    let other = draw(&mut w, "line", (6.0, 1.0), (7.0, 1.0));
    key(&mut w, Key::Num1, ctrl());
    click_at(&mut w, 6.5, 1.0);
    assert_eq!(w.state().selection(), [other]);
    let from = at(&w, 7.0, 1.0);
    go(&mut w, from);
    button(&mut w, from, true);
    go_by(&mut w, (2.0, 2.0), (-6.0, 4.0));
    let spot = off(&w, (3.0, 3.0), (4.0, 4.0));
    go(&mut w, spot);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert!(extensions(&preview.marks).iter().any(|m| m.1 && near(m.2, (3.0, 3.0))), "{:?}", preview.marks);
    button(&mut w, spot, false);
    w.rest();
    assert!(near(ends(&w, other).1, (3.0, 3.0)), "{:?}", ends(&w, other));
}

/// A straight stroke of the Pencil begins and ends on the extension lines that its ends come to.
#[test]
fn a_straight_stroke_of_the_pencil_ends_on_an_extension_line() {
    let (mut w, _) = window_with_a_slope(&["ext_linear"]);
    key(&mut w, Key::Num4, ctrl());
    go_by(&mut w, (2.0, 2.0), (-6.0, 4.0));
    let (from, to) = (at(&w, 6.0, 3.0), off(&w, (3.0, 3.0), (3.0, 3.0)));
    go(&mut w, from);
    button(&mut w, from, true);
    for i in 1..=12 {
        move_to(&mut w, from + (to - from) * (i as f32 / 12.0));
    }
    w.step();
    button(&mut w, to, false);
    w.rest();
    let (begin, end) = ends(&w, *shape_ids(&w).last().unwrap());
    assert!(near(begin, (6.0, 3.0)) && (end.0 - end.1).abs() < 1.0e-6 && near(end, (3.0, 3.0)), "{begin:?} {end:?}");
}

/// By counts and no time: the pointer over a crowded page with a drawing tool on asks once for each place, and the window's thread makes no index and no set of targets.
#[test]
fn the_pointer_under_a_drawing_tool_asks_once_for_each_place_and_builds_nothing_here() {
    let (mut w, _) = window_with_a_slope(&["ext_linear", "ext_centre_axes", "ext_isometric"]);
    run_command(&mut w, "snap.set", json!({"isometric_angles": [30, 60, 90]}));
    go_by(&mut w, (1.5, 1.5), (0.0, 0.0));
    work::reset();
    let from = at(&w, 1.5, 1.5);
    for i in 0..20 {
        move_to(&mut w, from + vec2(i as f32 * 2.0, 0.0));
        w.step();
    }
    let done = work::work();
    assert!(done.hovers <= 20 && done.snaps <= 20, "once for each place, and a frame with the pointer still asks nothing: {done:?}");
    assert_eq!((done.index_built_here, done.targets_built_here, done.snap_page_reads), (0, 0, 0), "{done:?}");
}

/// What the box of the isometric angles says.
fn angles(w: &Window) -> String {
    w.state().snap_dialog_angles().unwrap().to_owned()
}

/// Types `text` in the box of the isometric angles, over what it held.
fn type_angles(w: &mut Window, text: &str) {
    press(w, "snapglue.angles");
    key(w, Key::A, Modifiers::COMMAND);
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

/// The box takes words while Isometric angle lines is ticked; OK sends the list, refuses what is none in words and stays open, and the list comes back when the
/// dialog opens again.
#[test]
fn the_box_of_the_isometric_angles_takes_a_list_and_refuses_what_is_none() {
    let mut w = edit_window([1280.0, 900.0]);
    let settings = |w: &mut Window| w.state_mut().execute("snap.settings", &json!({})).unwrap()["isometric_angles"].clone();
    run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
    assert!(!w.state().element("snapglue.angles").unwrap().enabled, "the box waits for its option");
    press(&mut w, "snapglue.option.ext_isometric");
    assert!(w.state().element("snapglue.angles").unwrap().enabled);
    for (text, why) in [
        ("30, x", "Isometric angle 2 is `x`, not a number of degrees from -360 to 360."),
        ("1,2,3,4,5,6,7,8,9,10,11", "11 isometric angles are given and at most 10 are taken."),
        ("390", "Isometric angle 1 is `390`, not a number of degrees from -360 to 360."),
    ] {
        type_angles(&mut w, text);
        press(&mut w, "snapglue.ok");
        w.rest();
        assert_eq!(w.state().snap_dialog_error(), Some(why));
        assert_eq!(w.state().window_state()["snapGlue"], "Advanced", "the dialog stays open");
        assert_eq!(settings(&mut w), json!([]), "and nothing changed");
    }
    type_angles(&mut w, "30, 60,90");
    assert_eq!(w.state().snap_dialog_error(), None, "the refusal goes when the box is right");
    press(&mut w, "snapglue.ok");
    w.rest();
    assert!(w.state().window_state()["snapGlue"].is_null());
    assert_eq!(settings(&mut w), json!([30.0, 60.0, 90.0]));
    run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
    assert_eq!(angles(&w), "30, 60, 90");
    type_angles(&mut w, "");
    press(&mut w, "snapglue.ok");
    w.rest();
    assert_eq!(settings(&mut w), json!([]), "an empty box is no angle");
}

/// Pictures of the extension lines written to the folder `SNAP_EXTENSIONS_SHOTS` names, in the light and the dark theme: the stubs of the newest source before a press, a line drawn to
/// where two lines cross, one held by a tangent, and the Advanced tab of the dialog with a wrong angle. Not a test of anything.
#[test]
#[ignore = "writes pictures of the extension lines to SNAP_EXTENSIONS_SHOTS, for a person to look at"]
fn a_look_at_the_extension_lines() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("SNAP_EXTENSIONS_SHOTS").expect("SNAP_EXTENSIONS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        only(&mut w, &["ext_centre_axes", "ext_linear", "ext_alignment_box", "ext_tangents", "ext_perpendicular_end"]);
        draw(&mut w, "line", (1.0, 3.0), (2.0, 4.0));
        draw(&mut w, "rectangle", (3.0, 4.5), (4.5, 5.5));
        draw(&mut w, "ellipse", (6.0, 3.0), (8.0, 5.0));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        key(&mut w, Key::Num6, ctrl());
        go_by(&mut w, (4.5, 5.2), (6.0, 0.0));
        shot(&w, "before-the-press");
        let start = at(&w, 5.5, 6.5);
        go(&mut w, start);
        button(&mut w, start, true);
        go_by(&mut w, (2.0, 4.0), (4.0, 4.0));
        go_by(&mut w, (3.0, 5.0), (5.0, 4.0));
        shot(&w, "where-two-lines-cross");
        let half = 0.5_f64.sqrt();
        go_by(&mut w, (7.0 - half, 4.0 + half), (0.0, 0.0));
        go_by(&mut w, (7.0 - half + 0.9 * half, 4.0 + half + 0.9 * half), (3.0, 4.0));
        shot(&w, "held-by-a-tangent");
        key(&mut w, Key::Escape, Modifiers::NONE);
        button(&mut w, start, false);
        run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
        press(&mut w, "snapglue.option.ext_isometric");
        type_angles(&mut w, "30, x");
        press(&mut w, "snapglue.ok");
        w.rest();
        shot(&w, "advanced-tab-with-a-wrong-angle");
    }
}
