//! Two theme readings the book-file replay found, a theme shadow with a horizontal skew or a
//! vertical scale is an oblique shadow, the origin of a theme's path gradient is the origin nearest to its
//! `a:fillToRect` focus. Every part is the composed one of `diacraft_testkit::theme` with the
//! one entry a vector is about put first in its list, read by the reader a package's theme parts go through.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_doc::{CellAddr, Owner, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::{ThemeXml, ln, scheme_clr, srgb_clr};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

const SHADOW_CELLS: [&str; 8] = [
    "ShdwPattern",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwScaleFactor",
    "ShapeShdwObliqueAngle",
];

/// The cell `name` of a rectangle on the composed theme (all five scheme cells 40) with these Quick Style cells, the cells `themed` holding
/// `THEMEVAL()` and its marker, in a document whose one theme part is `x`.
fn cell(x: &ThemeXml, quick: &[(&str, &str)], themed: &[&str], name: &str) -> Value {
    let mut sb = ShapeBuilder::new(1);
    for n in FIVE {
        sb = sb.cell(n, "40");
    }
    for (n, v) in quick {
        sb = sb.cell(n, v);
    }
    for n in themed {
        sb = sb.formula(n, "THEMEVAL()", "Themed");
    }
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(sb)).build();
    doc.themes.push(x.part());
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), CellAddr::direct(name));
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Evaluator::new(&doc, &mut ctx).evaluate(&at)
}

fn number(id: &str, v: &Value) -> f64 {
    match v {
        Value::Number(q) => q.stored,
        other => panic!("{id}: expected a number, got {other:?}"),
    }
}

fn near(id: &str, v: &Value, want: f64, tol: f64) {
    let got = number(id, v);
    assert!((got - want).abs() <= tol, "{id}: got {got}, expected {want} within {tol}");
}

/// An effect entry with one outer shadow of these attributes (as XML text: `kx="1200000" sy="50000"`), black at 30% alpha, blur 38100,
/// distance and bearing 0.
fn skewed(attrs: &str) -> String {
    format!(
        "<a:effectStyle><a:effectLst><a:outerShdw blurRad=\"38100\" dist=\"0\" dir=\"0\" {attrs} algn=\"bl\" rotWithShape=\"0\">{}</a:outerShdw></a:effectLst></a:effectStyle>",
        srgb_clr("000000", &[("alpha", 30000)])
    )
}

fn shadow_theme(attrs: &str) -> ThemeXml {
    let mut x = ThemeXml::default();
    x.effects[0] = skewed(attrs);
    x
}

fn shadow_cell(x: &ThemeXml, name: &str) -> Value {
    cell(x, &[("QuickStyleEffectsMatrix", "1"), ("QuickStyleShadowColor", "0")], &SHADOW_CELLS, name)
}

#[test]
fn book_c4_v1_a_skewed_and_squashed_theme_shadow_is_an_oblique_shadow() {
    let x = shadow_theme("kx=\"1200000\" sy=\"50000\"");
    let at = |name: &str| shadow_cell(&x, name);
    near("ShdwPattern", &at("ShdwPattern"), 1.0, 0.0);
    // Wrong: 1, a simple shadow (DiaCraft at 7a8988b53).
    near("ShapeShdwType", &at("ShapeShdwType"), 2.0, 0.0);
    // k = 20 degrees in radians, s = 0.5: the scale is the root of k² + s², and the angle −atan2(k, s).
    let (k, s) = (20.0_f64.to_radians(), 0.5_f64);
    let scale = at("ShapeShdwScaleFactor");
    near("ShapeShdwScaleFactor", &scale, (k * k + s * s).sqrt(), 1e-12);
    near("ShapeShdwScaleFactor", &scale, 0.609793, 5e-7);
    // Wrong: 1 (DiaCraft at 7a8988b53), and 0.618445, the skew read through its tangent.
    assert!((number("tangent", &scale) - 0.618445).abs() > 1e-3);
    let angle = at("ShapeShdwObliqueAngle");
    near("ShapeShdwObliqueAngle", &angle, -k.atan2(s), 1e-12);
    near("ShapeShdwObliqueAngle", &angle, -0.609471, 5e-7);
    let degrees = number("angle", &angle).to_degrees();
    assert!((degrees + 34.9201).abs() <= 5e-5, "ShapeShdwObliqueAngle in degrees: {degrees}");
    near("ShapeShdwOffsetX", &at("ShapeShdwOffsetX"), 0.0, 1e-12);
    near("ShapeShdwOffsetY", &at("ShapeShdwOffsetY"), 0.0, 1e-12);
    // The colour, transparency and blur as for any theme shadow.
    near("ShdwForegndTrans", &at("ShdwForegndTrans"), 0.7, 1e-9);
    assert!(matches!(at("ShdwForegnd"), Value::Color(c) if (c.r, c.g, c.b) == (0, 0, 0)), "{:?}", at("ShdwForegnd"));
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the test's shadow values are small")]
fn book_c4_v1_the_book_file_entry_gives_the_scale_and_angle_the_reference_app_exports() {
    // The entry seen in the book files gives 0.3100009 and −56.99969° (−0.994832 radians); the reference app's export says 0.310001 and
    // −56.9997°, and a corpus file caches 0.31 and −0.99484 radians. The entry's numbers are found from the rule's outputs: s = scale × cos(angle)
    // and k = −scale × sin(angle), with k in 60000ths of a degree and s in 100000ths.
    let (scale, angle) = (0.310_000_9_f64, -56.999_69_f64.to_radians());
    let kx = (-scale * angle.sin()).to_degrees() * 60_000.0;
    let sy = scale * angle.cos() * 100_000.0;
    let x = shadow_theme(&format!("kx=\"{}\" sy=\"{}\"", kx.round() as i64, sy.round() as i64));
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 0.310001, 5e-6);
    near("ShapeShdwObliqueAngle", &shadow_cell(&x, "ShapeShdwObliqueAngle"), -0.994832, 5e-5);
}

#[test]
fn book_c4_v2_an_entry_with_no_skew_and_no_vertical_scale_stays_a_simple_shadow() {
    let x = shadow_theme("");
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 1.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 1.0, 0.0);
    // The stated identity is no skew either.
    let x = shadow_theme("kx=\"0\" sy=\"100000\"");
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 1.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 1.0, 0.0);
}

#[test]
fn book_c4_either_the_skew_or_the_vertical_scale_alone_makes_the_shadow_oblique() {
    // `kx` or `sy` other than identity. A skew alone: s = 1.
    let x = shadow_theme("kx=\"1200000\"");
    let k = 20.0_f64.to_radians();
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 2.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), (k * k + 1.0).sqrt(), 1e-12);
    near("ShapeShdwObliqueAngle", &shadow_cell(&x, "ShapeShdwObliqueAngle"), -k.atan2(1.0), 1e-12);
    // A vertical scale alone: k = 0, a shadow standing straight up at that height.
    let x = shadow_theme("sy=\"50000\"");
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 2.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 0.5, 1e-12);
    near("ShapeShdwObliqueAngle", &shadow_cell(&x, "ShapeShdwObliqueAngle"), 0.0, 1e-12);
}

#[test]
fn book_c4_e1_a_vertical_skew_or_a_horizontal_scale_alone_is_a_simple_shadow_scaled_by_sx() {
    let x = shadow_theme("sx=\"150000\" ky=\"600000\"");
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 1.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 1.5, 1e-12);
}

#[test]
fn book_c4_e2_a_negative_skew_gives_the_positive_angle_of_the_formula() {
    let x = shadow_theme("kx=\"-1200000\" sy=\"50000\"");
    near("ShapeShdwType", &shadow_cell(&x, "ShapeShdwType"), 2.0, 0.0);
    near("ShapeShdwScaleFactor", &shadow_cell(&x, "ShapeShdwScaleFactor"), 0.609793, 5e-7);
    near("ShapeShdwObliqueAngle", &shadow_cell(&x, "ShapeShdwObliqueAngle"), 0.609471, 5e-7);
}

#[test]
fn book_c4_the_theme_functions_by_name_read_the_oblique_shadow_too() {
    // `ShadowType`, `ShadowMagnification` and `ShadowDirection` name the same three properties.
    let x = shadow_theme("kx=\"1200000\" sy=\"50000\"");
    let named = |property: &str| {
        let setup = |sb: ShapeBuilder| FIVE.iter().fold(sb.cell("QuickStyleEffectsMatrix", "1"), |sb, n| sb.cell(n, "40"));
        let (mut doc, at) = crate::probe(setup, &format!("THEMEVAL(\"{property}\")"));
        doc.themes.push(x.part());
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        Evaluator::new(&doc, &mut ctx).evaluate(&at)
    };
    near("ShadowType", &named("ShadowType"), 2.0, 0.0);
    near("ShadowMagnification", &named("ShadowMagnification"), 0.609793, 5e-7);
    near("ShadowDirection", &named("ShadowDirection"), -0.609471, 5e-7);
}

/// A two-stop path gradient of `path` with this `a:fillToRect` (its attributes as XML text, or `None` for no element).
fn path_gradient(path: &str, focus: Option<&str>) -> String {
    let ph = |mods: &[(&str, i32)]| scheme_clr("phClr", mods);
    let rect = focus.map_or(String::new(), |attrs| format!("<a:fillToRect {attrs}/>"));
    format!(
        "<a:gradFill rotWithShape=\"1\"><a:gsLst><a:gs pos=\"0\">{}</a:gs><a:gs pos=\"100000\">{}</a:gs></a:gsLst><a:path path=\"{path}\">{rect}</a:path></a:gradFill>",
        ph(&[("tint", 50000)]),
        ph(&[("shade", 50000)])
    )
}

/// `FillGradientDir` of a rectangle whose fill entry 1 is that path gradient.
fn fill_dir(path: &str, focus: Option<&str>) -> Value {
    let mut x = ThemeXml::default();
    x.fills[0] = path_gradient(path, focus);
    cell(&x, &[("QuickStyleFillMatrix", "1"), ("QuickStyleFillColor", "2")], &["FillGradientEnabled", "FillGradientDir"], "FillGradientDir")
}

#[test]
fn book_c5_the_origin_of_a_path_gradient_is_the_one_nearest_its_focus() {
    // Each labelled by its focus.
    let cases: [(&str, &str, Option<&str>, f64); 7] = [
        // Wrong: 10 (DiaCraft at 7a8988b53).
        ("a rect focus at (1, 1)", "rect", Some("l=\"100000\" t=\"100000\""), 8.0),
        // V2.
        ("a rect focus at (0, 0)", "rect", Some("l=\"0\" t=\"0\" r=\"100000\" b=\"100000\""), 12.0),
        // Wrong: 3.
        ("a circle focus at (0.5, -0.8)", "circle", Some("l=\"50000\" t=\"-80000\" r=\"50000\" b=\"180000\""), 5.0),
        // V4.
        ("a circle focus at (0.5, 1.3)", "circle", Some("l=\"50000\" t=\"130000\" r=\"50000\" b=\"-30000\""), 4.0),
        // V5, the controls.
        ("a circle focus at the centre", "circle", Some("l=\"50000\" t=\"50000\" r=\"50000\" b=\"50000\""), 3.0),
        ("a rect with no focus rectangle", "rect", None, 10.0),
        ("a rect focus at (0.5, 0)", "rect", Some("l=\"50000\" t=\"0\" r=\"50000\" b=\"100000\""), 10.0),
    ];
    for (id, path, focus, want) in cases {
        near(id, &fill_dir(path, focus), want, 0.0);
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the test's inset values are small")]
fn book_c5_every_origin_of_both_layouts_is_reached_and_shape_stays_13() {
    // A focus on each origin of the table picks it: the corners, the middles of the top and bottom edges (radial only) and the centre.
    // The focus is (l + 100000 − r, t + 100000 − b) over 200000, so l = 2x × 100000 − 100000 with r = 0 puts x where it is wanted.
    let at = |x: f64, y: f64| {
        let inset = |f: f64| (2.0 * f * 100_000.0 - 100_000.0) as i64;
        format!("l=\"{}\" t=\"{}\" r=\"0\" b=\"0\"", inset(x), inset(y))
    };
    let radial = [(1.0, 1.0, 1.0), (0.0, 1.0, 2.0), (0.5, 0.5, 3.0), (0.5, 1.0, 4.0), (0.5, 0.0, 5.0), (1.0, 0.0, 6.0), (0.0, 0.0, 7.0)];
    for (x, y, want) in radial {
        near(&format!("circle at ({x}, {y})"), &fill_dir("circle", Some(&at(x, y))), want, 0.0);
    }
    let rectangular = [(1.0, 1.0, 8.0), (0.0, 1.0, 9.0), (0.5, 0.5, 10.0), (1.0, 0.0, 11.0), (0.0, 0.0, 12.0)];
    for (x, y, want) in rectangular {
        near(&format!("rect at ({x}, {y})"), &fill_dir("rect", Some(&at(x, y))), want, 0.0);
    }
    // A rectangular focus at the middle of the bottom edge is as near the centre as the two bottom corners: the centre.
    near("rect at (0.5, 1)", &fill_dir("rect", Some(&at(0.5, 1.0))), 10.0, 0.0);
    // `shape` follows the outline whatever its focus.
    near("shape", &fill_dir("shape", Some("l=\"100000\" t=\"100000\"")), 13.0, 0.0);
    // A focus far outside the box still takes the nearest origin: down and to the left of the box, the bottom-left corner.
    near("far", &fill_dir("circle", Some("l=\"-999999999999999999\" t=\"999999999999999999\"")), 2.0, 0.0);
}

#[test]
fn book_c5_e1_a_tie_with_no_centre_in_it_takes_the_first_origin_of_the_table() {
    // A radial focus at (0.25, 0) is as near the top-left corner (7) as the middle of the top edge (5): 5 comes first in the table.
    near("circle at (0.25, 0)", &fill_dir("circle", Some("l=\"-50000\" t=\"-100000\" r=\"0\" b=\"0\"")), 5.0, 0.0);
    // A rectangular focus at (0.25, 0.25) is as near the top-left corner as the centre: the centre.
    near("rect at (0.25, 0.25)", &fill_dir("rect", Some("l=\"-50000\" t=\"-50000\" r=\"0\" b=\"0\"")), 10.0, 0.0);
    // A rectangular focus at (0.5, 2) is nearest the two bottom corners at once (no centre): 8 comes first.
    near("rect at (0.5, 2)", &fill_dir("rect", Some("l=\"0\" t=\"300000\" r=\"0\" b=\"0\"")), 8.0, 0.0);
}

#[test]
fn book_c5_a_line_entry_s_path_gradient_reads_its_focus_the_same_way() {
    let mut x = ThemeXml::default();
    x.lines[0] = ln(9525, "flat", &path_gradient("rect", Some("l=\"100000\" t=\"100000\"")), "solid");
    let v = cell(&x, &[("QuickStyleLineMatrix", "1"), ("QuickStyleLineColor", "2")], &["LineGradientEnabled", "LineGradientDir"], "LineGradientDir");
    near("LineGradientDir", &v, 8.0, 0.0);
}
