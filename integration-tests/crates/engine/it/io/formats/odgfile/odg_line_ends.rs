//! The line ends of a drawing saved as a new `.odg`: a line has the ends it had, also where it says it has none and what it follows gives it one.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_testkit::theme::{ThemeXml, line_style};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::assert_new_file_clean;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::Dir;

/// The size of the page, without which no `.odg` is written.
const PAGE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// The outline of a drawn curve: open, from the left end up to the middle and down to the right end.
const OPEN: &str = concat!(
    r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
    r#"<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="4"/><Cell N="Y" V="0"/></Row></Section>"#
);

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// A line that says it has no arrow has none, though the theme of the page gives its lines one.
#[test]
fn a_line_with_no_arrow_keeps_none_against_its_theme_in_an_odg() {
    let arrows = |n: usize| vec![line_style(0, 0, 2, 13, 2, 1); n];
    let theme = ThemeXml { line_styles: arrows(7), connector_line_styles: arrows(4), ..ThemeXml::default() };
    let index = |value: u32| {
        ["ColorSchemeIndex", "ConnectorSchemeIndex", "EffectSchemeIndex", "FontSchemeIndex", "ThemeIndex"]
            .map(|name| format!(r#"<Cell N="{name}" V="{value}"/>"#))
            .concat()
    };
    let themed = format!(
        r#"<StyleSheet ID="1" NameU="Theme" Name="Theme" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="EndArrow" V="Themed" F="THEMEVAL()"/><Cell N="QuickStyleLineMatrix" V="100"/>{}</StyleSheet>"#,
        index(65534)
    );
    let line = |id: u32, y: u32, own: &str| {
        format!(
            concat!(
                r#"<Shape ID="{}" Type="Shape" LineStyle="1" FillStyle="1" TextStyle="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="{}"/><Cell N="Width" V="4"/><Cell N="Height" V="0"/>"#,
                r#"<Cell N="BeginX" V="1"/><Cell N="BeginY" V="{}"/><Cell N="EndX" V="5"/><Cell N="EndY" V="{}"/>{}<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>"#,
                r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="0"/></Row></Section></Shape>"#
            ),
            id, y, y, y, own
        )
    };
    let page = PageSpec::new(1, "One").sheet(&format!("{PAGE}{}", index(40))).shapes(&format!(
        "{}{}",
        line(1, 4, r#"<Cell N="EndArrow" V="0"/>"#),
        line(2, 5, "")
    ));
    let dir = Dir::new();
    dir.write("a.vsdx", &VsdxBuilder::new().theme(theme.xml().as_bytes()).more_styles(&themed).page(page).build());
    let mut s = opened(&dir.path("a.vsdx"));
    let arrow = |s: &mut Session, id: u64| run(s, "shape.formatting", json!({ "ids": [id], "page": 1 }))["shapes"][0]["end_arrow"].clone();
    assert_eq!([arrow(&mut s, 1), arrow(&mut s, 2)], [json!(0), json!(13)], "the first line has no arrow, the second its theme's");
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!([arrow(&mut back, 1), arrow(&mut back, 2)], [json!(0), json!(13)], "the save's warnings: {}", saved["warnings"]);
}

/// A two-dimensional shape of 4 by 1 in with these attributes, that holds these cells and this outline.
fn curve(id: u32, y: u32, attrs: &str, own: &str, outline: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Shape" {attrs}><Cell N="PinX" V="3"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="4"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="2"/><Cell N="LocPinY" V="0.5"/>{own}{outline}</Shape>"#
    )
}

/// The number of an end and its size, as the shape comes to them.
fn end(s: &mut Session, id: u64) -> (Value, Value) {
    let shape = run(s, "shape.formatting", json!({ "ids": [id], "page": 1 }))["shapes"][0].clone();
    (shape["end_arrow"].clone(), shape["end_arrow_size"].clone())
}

/// A drawn curve that says it has no arrow has none, though its master gives it one, and one that says nothing has its master's.
#[test]
fn a_drawn_curve_with_no_arrow_keeps_none_against_its_master_in_an_odg() {
    let master = curve(5, 1, "", r#"<Cell N="LinePattern" V="1"/><Cell N="EndArrow" V="4"/><Cell N="EndArrowSize" V="3"/>"#, OPEN);
    let page = PageSpec::new(1, "One").sheet(PAGE).shapes(&format!(
        "{}{}",
        curve(1, 4, r#"Master="7""#, r#"<Cell N="EndArrow" V="0"/><Cell N="EndArrowSize" V="1"/>"#, ""),
        curve(2, 6, r#"Master="7""#, "", "")
    ));
    let dir = Dir::new();
    dir.write("a.vsdx", &VsdxBuilder::new().master(MasterSpec::new(7, "Curve").shapes(&master)).page(page).build());
    let mut s = opened(&dir.path("a.vsdx"));
    let before = [end(&mut s, 1), end(&mut s, 2)];
    assert_eq!([&before[0].0, &before[1].0], [&json!(0), &json!(4)], "the first curve has no arrow, the second its master's");
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!([end(&mut back, 1), end(&mut back, 2)], before, "the save's warnings: {}", saved["warnings"]);
}

/// The size a drawn curve holds for an end it has no arrow at is kept, so that an arrow chosen later has it.
#[test]
fn a_drawn_curve_keeps_the_size_of_an_end_that_shows_no_arrow_in_an_odg() {
    let own = r#"<Cell N="LinePattern" V="1"/><Cell N="EndArrowSize" V="5"/>"#;
    let dir = Dir::new();
    dir.write("a.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "One").sheet(PAGE).shapes(&curve(1, 4, "", own, OPEN))).build());
    let mut s = opened(&dir.path("a.vsdx"));
    let before = end(&mut s, 1);
    assert_eq!(before.0, json!(0), "no arrow shows");
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!(end(&mut back, 1), before);
    assert_new_file_clean(&saved, "the save");
}
