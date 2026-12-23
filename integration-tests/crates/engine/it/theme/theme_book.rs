//! Through the files: a theme whose shadow entry is skewed and whose
//! fill entries are path gradients with a focus, in a VSDX drawing built in code. Opened, saved unedited, saved as
//! `.diacraft` and opened again, and saved back to VSDX, the theme part stays byte for byte the file's and the shape's themed cells answer the
//! oblique shadow and the origins each time. An `.odg` save carries the theme and the themed cells, and its reread answers the same.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_container::zip::Archive;
use diacraft_doc::{CellAddr, Document, Owner, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use diacraft_testkit::theme::{ThemeXml, scheme_clr, srgb_clr};
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, opened};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The cells each box holds under `THEMEVAL()` with the marker.
const THEMED: [&str; 12] = [
    "ShdwPattern",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwBlur",
    "ShapeShdwScaleFactor",
    "ShapeShdwObliqueAngle",
    "FillGradientEnabled",
    "FillGradientDir",
    "FillForegnd",
];

/// The composed theme with the shadow as effect entry 1, the `rect` focus at (1, 1) as fill entry 1 and the `circle`
/// focus at (0.5, −0.8) as fill entry 2.
fn theme_xml() -> ThemeXml {
    let ph = |mods: &[(&str, i32)]| scheme_clr("phClr", mods);
    let path = |path: &str, rect: &str| {
        format!(
            "<a:gradFill rotWithShape=\"1\"><a:gsLst><a:gs pos=\"0\">{}</a:gs><a:gs pos=\"100000\">{}</a:gs></a:gsLst><a:path path=\"{path}\"><a:fillToRect {rect}/></a:path></a:gradFill>",
            ph(&[("tint", 50000)]),
            ph(&[("shade", 50000)])
        )
    };
    let mut x = ThemeXml::default();
    x.effects[0] = format!(
        "<a:effectStyle><a:effectLst><a:outerShdw blurRad=\"38100\" dist=\"0\" dir=\"0\" kx=\"1200000\" sy=\"50000\" algn=\"bl\" rotWithShape=\"0\">{}</a:outerShdw></a:effectLst></a:effectStyle>",
        srgb_clr("000000", &[("alpha", 30000)])
    );
    x.fills[0] = path("rect", "l=\"100000\" t=\"100000\"");
    x.fills[1] = path("circle", "l=\"50000\" t=\"-80000\" r=\"50000\" b=\"180000\"");
    x
}

/// A 2 by 1 box at (`x`, 1) on theme 40 that picks effect entry 1 and fill entry `fill`, with [`THEMED`] under the theme.
fn themed_box(id: u32, x: f64, fill: u32) -> String {
    let row =
        |t: &str, ix: u32, rx: f64, ry: f64| format!(r#"<Row T="{t}" IX="{ix}">{}{}</Row>"#, cell("X", &rx.to_string()), cell("Y", &ry.to_string()));
    let geometry = format!(
        r#"<Section N="Geometry" IX="0">{}{}{}{}{}{}</Section>"#,
        cell("NoFill", "0"),
        row("MoveTo", 1, 0.0, 0.0),
        row("LineTo", 2, 2.0, 0.0),
        row("LineTo", 3, 2.0, 1.0),
        row("LineTo", 4, 0.0, 1.0),
        row("LineTo", 5, 0.0, 0.0)
    );
    let frame =
        [("PinX", x.to_string()), ("PinY", "1".to_owned()), ("Width", "2".to_owned()), ("Height", "1".to_owned())].map(|(n, v)| cell(n, &v)).concat()
            + &cell("LocPinX", "0")
            + &cell("LocPinY", "0");
    let quick = [("QuickStyleEffectsMatrix", "1".to_owned()), ("QuickStyleFillMatrix", fill.to_string()), ("QuickStyleFillColor", "2".to_owned())]
        .map(|(n, v)| cell(n, &v))
        .concat();
    // The two stops of the entry's gradient, each row's colour, transparency and position under the theme, as a themed shape holds them.
    let stop = |ix: u32| {
        let cells = ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"].map(|n| cell_f(n, "Themed", "THEMEVAL()")).concat();
        format!(r#"<Row IX="{ix}">{cells}</Row>"#)
    };
    let stops = format!(r#"<Section N="FillGradient">{}{}</Section>"#, stop(0), stop(1));
    let inner = [
        frame,
        FIVE.map(|n| cell(n, "40")).concat(),
        quick,
        THEMED.map(|n| cell_f(n, "Themed", "THEMEVAL()")).concat(),
        cell("FillPattern", "1"),
        stops,
        geometry,
    ]
    .concat();
    shape_with(id, r#" LineStyle="0" FillStyle="0" TextStyle="0""#, &inner)
}

fn vsdx() -> Vec<u8> {
    let sheet = [cell("PageWidth", "8"), cell("PageHeight", "4"), cell("PageScale", "1"), cell("DrawingScale", "1")].concat();
    VsdxBuilder::new()
        .theme(theme_xml().xml().as_bytes())
        .page(PageSpec::new(1, "Themed").sheet(&sheet).shapes(&(themed_box(1, 1.0, 1) + &themed_box(2, 4.0, 2))))
        .build()
}

/// The entry `name` of a package, inflated.
fn entry(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name).unwrap_or_else(|| panic!("no entry {name}"));
    archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()
}

/// The theme functions' answer for the cell `name` of box `id` on page 1.
fn answer(doc: &Document, id: u32, name: &str) -> f64 {
    let shape = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let at = CellAddress::new(SheetRef::Shape(shape), CellAddr::direct(name));
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    match Evaluator::new(doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{name} of shape {id}: {other:?}"),
    }
}

/// On the drawing `s` holds.
fn answers_the_vectors(what: &str, s: &Session) {
    let doc = s.document().unwrap();
    let near = |got: f64, want: f64, tol: f64, name: &str| assert!((got - want).abs() <= tol, "{what}: {name} is {got}, expected {want}");
    near(answer(doc, 1, "ShdwPattern"), 1.0, 0.0, "ShdwPattern");
    near(answer(doc, 1, "ShapeShdwType"), 2.0, 0.0, "ShapeShdwType");
    near(answer(doc, 1, "ShapeShdwScaleFactor"), 0.609793, 5e-7, "ShapeShdwScaleFactor");
    near(answer(doc, 1, "ShapeShdwObliqueAngle"), -0.609471, 5e-7, "ShapeShdwObliqueAngle");
    near(answer(doc, 1, "ShdwForegndTrans"), 0.7, 1e-9, "ShdwForegndTrans");
    near(answer(doc, 1, "FillGradientEnabled"), 1.0, 0.0, "FillGradientEnabled");
    near(answer(doc, 1, "FillGradientDir"), 8.0, 0.0, "FillGradientDir of the rect focus at (1, 1)");
    near(answer(doc, 2, "FillGradientDir"), 5.0, 0.0, "FillGradientDir of the circle focus at (0.5, -0.8)");
}

#[test]
fn a_skewed_shadow_and_a_focused_gradient_survive_vsdx_and_diacraft_round_trips_with_the_theme_part_unchanged() {
    let dir = Dir::new();
    let original = vsdx();
    let mut v = opened(&dir.write("in.vsdx", &original));
    answers_the_vectors("opened", &v);
    let held = &v.document().unwrap().themes;
    assert_eq!(held.len(), 1);
    // The package's name of the theme part, as the reader kept it, is its entry in the zip less the leading slash.
    let theme_part = held.get(0).unwrap().part.trim_start_matches('/').to_owned();
    let original_theme = entry(&original, &theme_part);
    assert_eq!(&*held.get(0).unwrap().bytes, &original_theme[..], "the model holds the part's bytes");

    // An unedited save keeps the theme part byte for byte, and the drawing read again answers the same.
    run(&mut v, "file.save_as", json!({ "path": dir.path("unedited.vsdx") }));
    assert_eq!(entry(&dir.read("unedited.vsdx"), &theme_part), original_theme, "an unedited VSDX save keeps the theme part");
    answers_the_vectors("the unedited VSDX save, reopened", &opened(&dir.path("unedited.vsdx")));

    // `.diacraft` keeps the part's bytes and works the view out again at open: the same drawing, the same answers.
    run(&mut v, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let mut d = opened(&dir.path("a.diacraft"));
    assert!(v.document() == d.document(), "the .diacraft drawing is the VSDX-read one, the theme's skew and focus included");
    answers_the_vectors("the .diacraft save, reopened", &d);

    // Back to VSDX from `.diacraft`: the part is the file's, byte for byte, and answers the same.
    run(&mut d, "file.save_as", json!({ "path": dir.path("back.vsdx") }));
    assert_eq!(entry(&dir.read("back.vsdx"), &theme_part), original_theme, "a VSDX written from the .diacraft model keeps the theme part");
    answers_the_vectors("the VSDX written from .diacraft, reopened", &opened(&dir.path("back.vsdx")));
}

#[test]
fn an_odg_save_carries_the_theme_and_its_themed_cells_and_the_drawing_read_back_answers_the_same() {
    // What an `.odg` holds for these shapes: the theme part and the cells under `THEMEVAL()` ride in DiaCraft's own data, and DiaCraft reading
    // the file again works the oblique shadow and the origins out. (ODF itself has no oblique shadow, and the writer puts a gradient
    // in the markup only from a shape's constant direction and stops, so the markup says these shapes' resolved accent as a solid fill and no
    // shadow: the fallback this test leaves as it is.)
    let dir = Dir::new();
    let mut v = opened(&dir.write("in.vsdx", &vsdx()));
    run(&mut v, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let content = String::from_utf8(entry(&dir.read("out.odg"), "content.xml")).unwrap();
    assert_eq!(content.matches("draw:fill=\"solid\"").count(), 2, "the markup's fill of the two boxes");
    answers_the_vectors("the .odg save, reopened", &opened(&dir.path("out.odg")));
}
