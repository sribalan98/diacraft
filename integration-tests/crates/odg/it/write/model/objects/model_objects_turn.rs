//! Items 5 and 6 of the bullet on objects written again: **a turned 3-D scene** is written into its
//! `dr3d:transform` (a stretch when the frame is not in the scene's proportions, then the turn, after the file's terms and the mirrors) in the box LibreOffice fits the scene into, worked out from
//! the solids and the camera; **a turned callout** is written upright about the middle of its frame. `Angle` rides in DiaCraft's data in both, in a save into the file and in a copy.
//!
//! `ODGSPLICEFLIP_OUT` names a folder into which the files are written, for a look by LibreOffice (headless).

use diacraft_odg::{Limits, WriteOptions, Written, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::model::plan::model_safe::schema_errors;
use crate::write::plan::write_core::{Open, num_of, open, part};
use crate::write::plan::write_splice_flip::{GR, attr, element, flips, id_of, keep_for_a_look, put, saved, shape_named, start_tag, style};

/// The callout.
const CAPTION: &str = r#"<draw:caption draw:style-name="gr1" draw:layer="layout" draw:name="Q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#;

/// The triangle.
const TRIANGLE: &str = r#"<dr3d:extrude svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/>"#;

/// LibreOffice's own camera.
const LO_CAMERA: &str = r#"dr3d:projection="perspective" dr3d:vrp="(0 0 10288.5714285714)" dr3d:vpn="(0 0 288.571428571429)" dr3d:vup="(0 1 0)""#;

const THIRTY: f64 = std::f64::consts::FRAC_PI_6;

/// A scene of a file: its camera attributes, its terms, its solids and its frame (left, top, width, height, inches).
struct Case {
    camera: &'static str,
    terms: &'static str,
    solids: String,
    frame: (f64, f64, f64, f64),
}

impl Case {
    fn xml(&self) -> String {
        let (x, y, w, h) = self.frame;
        let terms = if self.terms.is_empty() { String::new() } else { format!(r#" dr3d:transform="{}""#, self.terms) };
        format!(
            r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="S" svg:x="{x}in" svg:y="{y}in" svg:width="{w}in" svg:height="{h}in" {}{terms} dr3d:shade-mode="flat"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/>{}</dr3d:scene>"##,
            self.camera, self.solids
        )
    }

    fn open(&self) -> Open {
        open(&Drawing::a4().auto(GR).page(&self.xml()))
    }
}

fn content(bytes: &[u8]) -> String {
    part(bytes, "content.xml")
}

/// The inches of a length attribute `name` of the element `e`.
#[track_caller]
fn inches(e: &str, name: &str) -> f64 {
    let text = attr(start_tag(e), name).unwrap_or_else(|| panic!("no {name}: {e}"));
    text.strip_suffix("in").unwrap_or_else(|| panic!("{name} is not in inches: {text}")).parse().unwrap()
}

#[track_caller]
fn near(got: f64, want: f64, tolerance: f64, what: &str) {
    assert!((got - want).abs() <= tolerance, "{what}: {got} is not {want}");
}

fn style_of(content: &str, name: &str) -> String {
    let e = element(content, name);
    style(content, &attr(start_tag(&e), "draw:style-name").expect("a style"))
}

/// What a turned scene is in the file: no `draw:transform`, the terms, the box (left, top, width, height) and DiaCraft's data.
#[track_caller]
fn assert_turned_scene(text: &str, terms: &str, want: (f64, f64, f64, f64), tolerance: f64, what: &str) {
    let s = element(text, "S");
    assert_eq!(attr(start_tag(&s), "draw:transform"), None, "{what}: a draw:transform on the scene fails: {s}");
    assert_eq!(attr(start_tag(&s), "dr3d:transform").as_deref(), Some(terms), "{what}: {s}");
    for (name, want) in [("svg:x", want.0), ("svg:y", want.1), ("svg:width", want.2), ("svg:height", want.3)] {
        near(inches(&s, name), want, tolerance, &format!("{what}: {name}"));
    }
    let data = style_of(text, "S");
    for cell in ["Angle", "Width", "Height"] {
        assert!(data.contains(cell), "{what}: {cell} rides in tier 2: {data}");
    }
}

/// The scene turned by `degrees` (and flipped across when `flip_x`), saved into the file and written as a copy: the two files.
fn written_both(case: &Case, degrees: f64, flip_x: bool, name: &str) -> (Open, Written, Written, Open) {
    let o = case.open();
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "S"), "Angle", degrees.to_radians());
    if flip_x {
        put(&mut doc, id_of(&o, "S"), "FlipX", 1.0);
    }
    let (written, back) = saved(&o, &doc);
    keep_for_a_look(&format!("{name}_in_file.odg"), &written.bytes);
    let copy = write_with(&doc, None, &WriteOptions::default()).expect("the copy");
    keep_for_a_look(&format!("{name}_copy.odg"), &copy.bytes);
    if let Some(checked) = schema_errors(&copy.bytes, name) {
        checked.unwrap_or_else(|e| panic!("{name}: not valid ODF 1.4:\n{e}"));
    }
    (o, written, copy, back)
}

/// One vector: the scene turned by `degrees` is written as `terms` in `want`'s box, in a save into the file and in a copy, and reads back with its turn and its frame.
#[track_caller]
fn vector(case: &Case, degrees: f64, (terms, want, tolerance): (&str, (f64, f64, f64, f64), f64), name: &str) -> (Written, Written) {
    let (_, written, copy, back) = written_both(case, degrees, false, name);
    assert_turned_scene(&content(&written.bytes), terms, want, tolerance, "in the file");
    assert_turned_scene(&content(&copy.bytes), terms, want, tolerance, "a copy");
    let read_back = shape_named(&back.doc, "S");
    near(num_of(read_back, "Angle"), degrees.to_radians(), 1e-9, "Angle read back");
    near(num_of(read_back, "Width"), case.frame.2, 1e-9, "Width read back");
    near(num_of(read_back, "Height"), case.frame.3, 1e-9, "Height read back");
    let (reread, _) = read(&copy.bytes, &Limits::default()).expect("the copy reads");
    near(num_of(shape_named(&reread, "S"), "Angle"), degrees.to_radians(), 1e-9, "Angle read back from the copy");
    near(num_of(shape_named(&reread, "S"), "Width"), case.frame.2, 1e-9, "Width read back from the copy");
    (written, copy)
}

fn solid_cube(lo: &str, hi: &str) -> String {
    format!(r#"<dr3d:cube dr3d:min-edge="{lo}" dr3d:max-edge="{hi}"/>"#)
}

/// V140, a save into the file and a copy: the stretched, turned scene, with a flip, and undone.
#[test]
fn v140_a_scene_not_in_its_own_proportions_is_stretched_then_turned() {
    let case = Case { camera: r#"dr3d:projection="parallel""#, terms: "", solids: TRIANGLE.to_owned(), frame: (2.0, 1.5, 2.5, 2.5) };
    let (written, _) = vector(&case, 30.0, ("scale (0.6666666667 1 1) rotatez (30)", (1.54247, 1.04247, 3.41506, 3.41506), 1e-5), "v140");
    keep_for_a_look("v140_turned.odg", &written.bytes);

    // Flipped as well: the mirror, the stretch, the turn.
    let (o, written, copy, back) = written_both(&case, 30.0, true, "v140_flipped");
    let want = (1.54247, 1.04247, 3.41506, 3.41506);
    assert_turned_scene(&content(&written.bytes), "scale (-1 1 1) scale (0.6666666667 1 1) rotatez (30)", want, 1e-5, "turned and flipped");
    assert_turned_scene(&content(&copy.bytes), "scale (-1 1 1) scale (0.6666666667 1 1) rotatez (30)", want, 1e-5, "copy, flipped");
    assert_eq!(flips(shape_named(&back.doc, "S")), (1.0, 0.0));

    // Turned and flipped back, the file's bytes come back.
    let before = element(&content(&o.bytes), "S");
    let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
    let mut undone = o2.doc.clone();
    put(&mut undone, id_of(&o2, "S"), "Angle", 0.0);
    put(&mut undone, id_of(&o2, "S"), "FlipX", 0.0);
    let (restored, _) = saved(&o2, &undone);
    let after = element(&content(&restored.bytes), "S");
    let unstyled = |e: &str| match attr(start_tag(e), "draw:style-name") {
        Some(name) => e.replacen(&format!(" draw:style-name=\"{name}\""), "", 1),
        None => e.to_owned(),
    };
    assert_eq!(unstyled(&after), unstyled(&before), "the scene as the file had it");
}

/// A cube at a slant is in the scene's own proportions, so no stretch.
#[test]
fn v147_a_cube_at_a_slant_is_turned_in_the_box_of_its_picture() {
    let case = Case {
        camera: LO_CAMERA,
        terms: "rotatey (35) rotatex (25)",
        solids: solid_cube("(-500 -500 -500)", "(500 500 500)"),
        frame: (4.0, 3.92059, 3.0, 3.15882),
    };
    vector(&case, 30.0, ("rotatey (35) rotatex (25) rotatez (30)", (3.6308, 3.93739, 3.61017, 3.07373), 5e-5), "v147");
}

/// An extrusion beside a lathe.
#[test]
fn v148_an_extrusion_beside_a_lathe() {
    let extrude = r#"<dr3d:extrude svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z" dr3d:transform="translate (-3500 -1000 0)"/>"#;
    let lathe =
        r#"<dr3d:rotate svg:viewBox="0 0 2000 2000" svg:d="M500 0 L1500 0 L1500 2000 L500 2000 Z" dr3d:transform="translate (2000 -1000 0)"/>"#;
    let case =
        Case { camera: LO_CAMERA, terms: "rotatex (20) rotatey (-30)", solids: format!("{extrude}{lathe}"), frame: (3.5, 4.59374, 4.0, 1.81252) };
    vector(&case, 60.0, ("rotatex (20) rotatey (-30) rotatez (60)", (4.23015, 3.36871, 2.89533, 3.9278), 5e-5), "v148");
}

/// A camera that is not straight on turns by a matrix.
#[test]
fn v149_a_tilted_camera_turns_the_scene_by_a_matrix_about_its_line_of_sight() {
    let cube = solid_cube("(-3000 -1000 -1000)", "(-1000 1000 1000)");
    let extrude = r#"<dr3d:extrude svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z" dr3d:transform="translate (1000 -1000 -2000)"/>"#;
    let case = Case {
        camera: r#"dr3d:projection="perspective" dr3d:vrp="(500 300 6000)" dr3d:vpn="(0.4 0.3 1)""#,
        terms: "",
        solids: format!("{cube}{extrude}"),
        frame: (3.5, 4.59903, 4.0, 1.80195),
    };
    let (_, written, _, _) = written_both(&case, 45.0, false, "v149_terms");
    let s = element(&content(&written.bytes), "S");
    let transform = attr(start_tag(&s), "dr3d:transform").expect("a transform");
    let numbers: Vec<f64> = transform
        .strip_prefix("matrix (")
        .and_then(|t| t.strip_suffix(')'))
        .expect("a matrix")
        .split(' ')
        .map(|n| n.strip_suffix("cm").map_or_else(|| n.parse::<f64>().unwrap(), |cm| cm.parse::<f64>().unwrap()))
        .collect();
    let want = [
        0.744_597_113_2,
        0.660_573_281,
        -0.096_010_829_59,
        -0.604_337_783,
        0.728_195_092_9,
        0.323_276_585_3,
        0.283_462_489_6,
        -0.182_687_840_3,
        0.941_421_356_2,
        0.359_408_680_9,
        -0.255_942_093_8,
        -0.066_980_844_22,
    ];
    assert_eq!(numbers.len(), 12, "{transform}");
    for (got, want) in numbers.iter().zip(want) {
        near(*got, want, 1e-6, &transform);
    }
    vector(&case, 45.0, (&transform, (3.54465, 3.77059, 3.78557, 3.10343), 5e-5), "v149");
}

/// A turn past a quarter and past a half.
#[test]
fn v150_a_turn_past_a_quarter_and_past_a_half() {
    let sphere = r#"<dr3d:sphere dr3d:center="(4000 1000 0)" dr3d:size="(1600 1600 1600)"/>"#;
    let case = Case { camera: LO_CAMERA, terms: "rotatex (30)", solids: format!("{TRIANGLE}{sphere}"), frame: (3.8, 4.70456, 3.4, 1.59089) };
    vector(&case, 135.0, ("rotatex (30) rotatez (135)", (4.01929, 3.9906, 3.24525, 3.27394), 5e-4), "v150_135");
    vector(&case, 250.0, ("rotatex (30) rotatez (-110)", (4.29451, 3.63046, 2.5344, 3.60178), 5e-4), "v150_250");
}

/// A perspective scene with no `dr3d:vrp` is written in the upright box of the turned frame, and the save says so.
#[test]
fn v151_a_fit_that_is_not_predicted_gets_the_upright_box_and_a_note() {
    let case = Case {
        camera: r#"dr3d:projection="perspective" dr3d:vpn="(0 0 288.571428571429)""#,
        terms: "rotatey (35) rotatex (25)",
        solids: solid_cube("(-500 -500 -500)", "(500 500 500)"),
        frame: (4.0, 3.92059, 3.0, 3.15882),
    };
    let (_, written, copy, _) = written_both(&case, 30.0, false, "v151");
    let (w, h) = (3.0 * 30.0_f64.to_radians().cos() + 3.15882 * 0.5, 3.0 * 0.5 + 3.15882 * 30.0_f64.to_radians().cos());
    let want = (4.0 + 1.5 - w / 2.0, 3.92059 + 3.15882 / 2.0 - h / 2.0, w, h);
    for (what, file) in [("in the file", &written), ("a copy", &copy)] {
        assert_turned_scene(&content(&file.bytes), "rotatey (35) rotatex (25) rotatez (30)", want, 1e-5, what);
        let notes: Vec<_> = file.notes.iter().filter(|n| n.class() == "scene_turn_approximate").collect();
        assert_eq!(notes.len(), 1, "{what}: {:?}", file.notes);
        assert!(notes[0].to_string().contains("LibreOffice may draw this turned 3-D scene stretched"), "{}", notes[0]);
    }
}

/// V141, a save into the file and a copy.
#[test]
fn v141_a_turned_callout_is_written_upright_about_the_middle_of_its_frame_with_its_angle_in_data() {
    let o = open(&Drawing::a4().auto(GR).page(CAPTION));
    keep_for_a_look("v141_before.odg", &o.bytes);
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "Q"), "Angle", THIRTY);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v141_turned.odg", &written.bytes);
    let copy = write_with(&doc, None, &WriteOptions::default()).expect("the copy");
    keep_for_a_look("v141_copy_turned.odg", &copy.bytes);
    for (what, bytes) in [("in the file", &written.bytes), ("a copy", &copy.bytes)] {
        let text = content(bytes);
        let q = element(&text, "Q");
        assert_eq!(attr(start_tag(&q), "draw:transform"), None, "{what}: the rotate and translate fail: {q}");
        for (name, want) in [("svg:x", 1.0), ("svg:y", 2.0), ("svg:width", 2.0), ("svg:height", 1.0)] {
            near(inches(&q, name), want, 1e-5, what);
        }
        assert_eq!(attr(start_tag(&q), "draw:caption-point-x").as_deref(), Some("-0.5in"), "{what}: the point as kept");
        assert!(style_of(&text, "Q").contains("Angle"), "{what}: Angle rides in tier 2: {}", style_of(&text, "Q"));
    }
    near(num_of(shape_named(&back.doc, "Q"), "Angle"), THIRTY, 1e-9, "Angle read back");
    let (reread, _) = read(&copy.bytes, &Limits::default()).expect("the copy reads");
    near(num_of(shape_named(&reread, "Q"), "Angle"), THIRTY, 1e-9, "Angle read back from the copy");
}
