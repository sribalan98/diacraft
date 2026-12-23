use std::sync::Arc;

use diacraft_doc::{KeptStyle, Passthrough, Placed, RawAttrs, RawElement, RawNode};

use super::super::super::shapes::scene_turn::*;
use crate::write::markup::scan::PartKind;
use crate::write::model::kept_styles::KeptStyles;

const TRIANGLE: &str = "M0 0 L0 2000 3000 2000 Z";

const LO_CAMERA: [(&str, &str); 3] =
    [("dr3d:projection", "perspective"), ("dr3d:vrp", "(0 0 10288.5714285714)"), ("dr3d:vpn", "(0 0 288.571428571429)")];

pub(super) fn element(name: &str, attrs: &[(&str, &str)]) -> Placed {
    Placed {
        after: 0,
        node: RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() }),
    }
}

pub(super) fn scene_in(attrs: &[(&str, &str)], solids: Vec<Placed>, styles: &[KeptStyle]) -> SceneIn {
    let attrs: Vec<(String, String)> = attrs.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
    let get = move |name: &str| attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone());
    SceneIn::of(&get, &Passthrough::from_nodes(solids), KeptStyles::of(styles, PartKind::Content, false)).expect("a camera")
}

fn scene_of(attrs: &[(&str, &str)], solids: Vec<Placed>) -> SceneIn {
    scene_in(attrs, solids, &[])
}

pub(super) fn assert_near(got: f64, want: f64, tolerance: f64, what: &str) {
    assert!((got - want).abs() <= tolerance, "{what}: {got} is not {want}");
}

/// The box of the written scene as (left, top, width, height), inches y down, for a frame given the same way.
fn corner_box(t: &Turned) -> (f64, f64, f64, f64) {
    (t.centre.0 - t.size.0 / 2.0, 11.0 - t.centre.1 - t.size.1 / 2.0, t.size.0, t.size.1)
}

/// A frame (left, top, width, height, inches y down) on a page 11 in high, as the middle and the size (y up).
fn frame((x, y, w, h): (f64, f64, f64, f64)) -> ((f64, f64), (f64, f64)) {
    ((x + w / 2.0, 11.0 - y - h / 2.0), (w, h))
}

pub(super) fn run(scene: &SceneIn, held: &str, frame_in: (f64, f64, f64, f64), degrees: f64, toggled: (bool, bool)) -> Turned {
    let (centre, size) = frame(frame_in);
    let was = Was { turn: 0.0, size };
    turned_scene(held, scene, toggled, &was, &Now { centre, size, turn: degrees.to_radians() }).expect("an axis")
}

fn assert_box(t: &Turned, want: (f64, f64, f64, f64), tolerance: f64) {
    let got = corner_box(t);
    for (g, w, what) in [(got.0, want.0, "x"), (got.1, want.1, "y"), (got.2, want.2, "width"), (got.3, want.3, "height")] {
        assert_near(g, w, tolerance, what);
    }
}

#[test]
fn v140_a_parallel_scene_whose_frame_is_not_in_its_proportions_is_stretched_then_turned() {
    let scene = scene_of(&[("dr3d:projection", "parallel")], vec![element("dr3d:extrude", &[("svg:d", TRIANGLE)])]);
    let t = run(&scene, "", (2.0, 1.5, 2.5, 2.5), 30.0, (false, false));
    assert_eq!(t.list, "scale (0.6666666667 1 1) rotatez (30)");
    assert_box(&t, (1.54247, 1.04247, 3.41506, 3.41506), 1e-5);
    assert_eq!(t.unfit, None);
    // With FlipX as well: the mirror, the stretch, the turn.
    let t = run(&scene, "", (2.0, 1.5, 2.5, 2.5), 30.0, (true, false));
    assert_eq!(t.list, "scale (-1 1 1) scale (0.6666666667 1 1) rotatez (30)");
    // Turned back, the list is the file's own, whatever the frame.
    let (centre, size) = frame((2.0, 1.5, 2.5, 2.5));
    let was = Was { turn: 30.0_f64.to_radians(), size };
    let back = turned_scene(&t.list, &scene, (true, false), &was, &Now { centre, size, turn: 0.0 }).expect("an axis");
    assert_eq!(back.list, "");
    assert_box(&back, (2.0, 1.5, 2.5, 2.5), 1e-9);
}

#[test]
fn v147_a_cube_at_a_slant_needs_no_stretch() {
    let mut attrs = LO_CAMERA.to_vec();
    attrs.push(("dr3d:vup", "(0 1 0)"));
    let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-500 -500 -500)"), ("dr3d:max-edge", "(500 500 500)")]);
    let scene = scene_of(&attrs, vec![cube]);
    let t = run(&scene, "rotatey (35) rotatex (25)", (4.0, 3.92059, 3.0, 3.15882), 30.0, (false, false));
    assert_eq!(t.list, "rotatey (35) rotatex (25) rotatez (30)");
    assert_box(&t, (3.6308, 3.93739, 3.61017, 3.07373), 1e-5);
}

#[test]
fn v148_an_extrusion_beside_a_lathe() {
    let extrude = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("dr3d:transform", "translate (-3500 -1000 0)")]);
    let lathe = element("dr3d:rotate", &[("svg:d", "M500 0 L1500 0 L1500 2000 L500 2000 Z"), ("dr3d:transform", "translate (2000 -1000 0)")]);
    let scene = scene_of(&LO_CAMERA, vec![extrude, lathe]);
    let t = run(&scene, "rotatex (20) rotatey (-30)", (3.5, 4.59374, 4.0, 1.81252), 60.0, (false, false));
    assert_eq!(t.list, "rotatex (20) rotatey (-30) rotatez (60)");
    assert_box(&t, (4.23015, 3.36871, 2.89533, 3.9278), 1e-5);
}

#[test]
fn v149_a_camera_that_is_not_straight_on_turns_by_a_matrix() {
    let attrs = [("dr3d:projection", "perspective"), ("dr3d:vrp", "(500 300 6000)"), ("dr3d:vpn", "(0.4 0.3 1)")];
    let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-3000 -1000 -1000)"), ("dr3d:max-edge", "(-1000 1000 1000)")]);
    let extrude = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("dr3d:transform", "translate (1000 -1000 -2000)")]);
    let scene = scene_of(&attrs, vec![cube, extrude]);
    let t = run(&scene, "", (3.5, 4.59903, 4.0, 1.80195), 45.0, (false, false));
    let terms = parse_terms(&t.list).expect("terms");
    assert_eq!(terms.len(), 1, "{}", t.list);
    let want = [
        0.7445971132,
        0.660573281,
        -0.09601082959,
        -0.604337783,
        0.7281950929,
        0.3232765853,
        0.2834624896,
        -0.1826878403,
        0.9414213562,
        359.4086809,
        -255.9420938,
        -66.98084422,
    ];
    assert_eq!(terms[0].name, "matrix");
    for (got, want) in terms[0].args.iter().zip(want) {
        assert_near(*got, want, if want.abs() > 100.0 { 1e-3 } else { 1e-6 }, &t.list);
    }
    assert_box(&t, (3.54465, 3.77059, 3.78557, 3.10343), 1e-5);
}

#[test]
fn v150_a_turn_past_a_quarter_and_past_a_half() {
    let sphere = element("dr3d:sphere", &[("dr3d:center", "(4000 1000 0)"), ("dr3d:size", "(1600 1600 1600)")]);
    let scene = scene_of(&LO_CAMERA, vec![element("dr3d:extrude", &[("svg:d", TRIANGLE)]), sphere]);
    let frame_in = (3.8, 4.70456, 3.4, 1.59089);
    let t = run(&scene, "rotatex (30)", frame_in, 135.0, (false, false));
    assert_eq!(t.list, "rotatex (30) rotatez (135)");
    assert_box(&t, (4.01929, 3.9906, 3.24525, 3.27394), 5e-4);
    let t = run(&scene, "rotatex (30)", frame_in, 250.0, (false, false));
    assert_eq!(t.list, "rotatex (30) rotatez (-110)");
    assert_box(&t, (4.29451, 3.63046, 2.5344, 3.60178), 5e-4);
}

#[test]
fn v151_a_perspective_scene_with_no_vrp_gets_the_upright_box_and_says_so() {
    let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-500 -500 -500)"), ("dr3d:max-edge", "(500 500 500)")]);
    let scene = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vpn", "(0 0 288.571428571429)")], vec![cube]);
    let t = run(&scene, "rotatey (35) rotatex (25)", (4.0, 3.92059, 3.0, 3.15882), 30.0, (false, false));
    assert_eq!(t.list, "rotatey (35) rotatex (25) rotatez (30)");
    assert_eq!(t.unfit, Some(Unfit::NoVrp));
    let (w, h) = upright_box((3.0, 3.15882), 30.0_f64.to_radians());
    assert_near(t.size.0, w, 1e-9, "width");
    assert_near(t.size.1, h, 1e-9, "height");
}

#[test]
fn the_cases_that_are_not_predicted_say_why() {
    let nested = element("dr3d:scene", &[]);
    let skewed = element("dr3d:cube", &[("dr3d:min-edge", "(0 0 0)"), ("dr3d:max-edge", "(1 1 1)"), ("dr3d:transform", "skewx (3)")]);
    let scaled = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("draw:style-name", "gr2")]);
    let props =
        RawElement { name: Arc::from("style:graphic-properties"), attrs: RawAttrs::from_pairs([("dr3d:back-scale", "50%")]), children: Vec::new() };
    let style = KeptStyle {
        family: Arc::from("auto:graphic"),
        name: Arc::from("gr2"),
        element: Arc::new(RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(props)] }),
    };
    for (solid, why) in [(nested, Unfit::Nested), (skewed, Unfit::Unreadable), (scaled, Unfit::BackScale)] {
        let scene = scene_in(&[("dr3d:projection", "parallel")], vec![solid], std::slice::from_ref(&style));
        let t = run(&scene, "", (1.0, 1.0, 2.0, 2.0), 30.0, (false, false));
        assert_eq!(t.unfit, Some(why));
    }
}

#[test]
fn a_parallel_scene_is_mirrored_by_a_scale_whatever_its_camera_says_and_a_perspective_one_through_its_eye() {
    let parallel = scene_of(&[("dr3d:projection", "parallel"), ("dr3d:vup", "(1 0 0)")], vec![]);
    let t = run(&parallel, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, true));
    assert_eq!(t.list, "scale (-1 1 1) scale (1 -1 1)");
    let sideways = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vup", "(1 0 0)")], vec![]);
    let t = run(&sideways, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, false));
    assert_eq!(t.list, "matrix (1 0 0 0 -1 0 0 0 1 0 0 0)");
    // Off the z axis the plane holds the eye: the reflection moves the origin.
    let off = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vrp", "(3000 0 6000)")], vec![]);
    let t = run(&off, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, false));
    assert_eq!(t.list, "matrix (-1 0 0 0 1 0 0 0 1 6cm 0 0)");
    // A flip back takes the term out again.
    let (centre, size) = frame((1.0, 1.0, 2.0, 2.0));
    let was = Was { turn: 0.0, size };
    let back = turned_scene(&t.list, &off, (true, false), &was, &Now { centre, size, turn: 0.0 }).expect("an axis");
    assert_eq!(back.list, "");
}
