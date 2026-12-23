//! An export of a page with thousands of shapes under a theme: every shape is written in the theme's colours, not only as many as one frame of the window works out.

use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::SvgOptions;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, esc, shape};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A frame may leave work out to keep the window moving; an export is a file somebody keeps, and a box that has lost its theme in it is a wrong picture of the drawing.
#[test]
fn an_export_of_three_thousand_boxes_under_a_theme_writes_every_one_of_them_in_it() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1}));
    let array =
        json!({"ids": [first], "rows": 56, "columns": 56, "row_spacing": 0.1, "column_spacing": 0.1, "between": "centers", "match_rotation": false});
    run(&mut s, "shape.array", array);
    let d = doc(&s);
    assert_eq!(d.page(1).map(|p| p.shapes.len()), Some(56 * 56));
    let made = diacraft_svg::export_page(&mut Renderer::new(), d, 1, &SvgOptions::default()).expect("the SVG");
    let boxes = String::from_utf8_lossy(&made.bytes).matches("fill=\"#").count();
    assert!(boxes >= 56 * 56, "the page shows every box, and the file holds {boxes} filled outlines");
    let lost = made.skipped.iter().find(|skipped| skipped.kind == SkipKind::ThemeUnanswered);
    assert!(lost.is_none(), "cells of the {} boxes that were drawn without the theme: {lost:?}", 56 * 56);
}

/// A save as an `.odg` writes the colours a theme gives as they are, for the format has no theme: a box that has lost its own there has lost it for good.
#[test]
fn an_odg_of_three_thousand_boxes_under_a_theme_holds_the_colours_of_the_theme_in_every_one() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1}));
    let array =
        json!({"ids": [first], "rows": 56, "columns": 56, "row_spacing": 0.1, "column_spacing": 0.1, "between": "centers", "match_rotation": false});
    run(&mut s, "shape.array", array);
    let dir = Dir::new();
    let path = dir.path("boxes.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = blank_session();
    run(&mut back, "file.open", json!({ "path": path }));
    let mut looks: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for shape in doc(&back).pages.iter().flat_map(|page| page.shapes.iter()) {
        let held = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
        *looks.entry(format!("{:?} {:?}", held("FillForegnd"), held("LineColor"))).or_default() += 1;
    }
    assert_eq!(looks.values().copied().collect::<Vec<_>>(), [56 * 56], "one fill and one line for every box: {looks:?}");
}

/// A drawing of one box whose cells of a line take every step a reading has: each evaluates the last of forty cells, each of which evaluates the one before it twice, and the first is `formula`. The
/// cells of the line hold `value`: the theme's marker, or nothing.
fn one_dear_box(formula: &str, value: &str) -> Vec<u8> {
    let row = |i: u32, formula: &str| format!(r#"<Row N="r{i}"><Cell N="Value" V="1" F="{}"/></Row>"#, esc(formula));
    let rows: String = (1..40).map(|i| row(i, &format!("EVALCELL(User.r{0})+EVALCELL(User.r{0})", i - 1))).collect();
    let size = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let line: String =
        ["LineCap", "LineWeight", "LinePattern"].iter().map(|name| format!(r#"<Cell N="{name}"{value} F="EVALCELL(User.r39)"/>"#)).collect();
    let user = format!(r#"<Section N="User">{}{rows}</Section>"#, row(0, formula));
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#);
    VsdxBuilder::new().page(page.shapes(&shape(1, &format!("{size}{line}{user}")))).build()
}

/// A save has no clock, so the steps are all that bounds what a formula of a crafted file costs it. Printed for a person.
#[test]
#[ignore = "real time: some seconds"]
fn timed_an_odg_of_one_box_whose_formulas_take_every_step_there_is() {
    let reads = "LeftMargin+RightMargin+TopMargin+BottomMargin+DefaultTabStop+TextBkgndTrans+LineColorTrans+ShapeShdwOffsetX";
    let copies = "LEN(SUBSTITUTE(REPT(\"a\",100000),\"a\",\"bc\"))*0+1";
    let marker = r#" V="Themed""#;
    let dir = Dir::new();
    let boxes = [("reads", reads, marker), ("copies", copies, marker), ("reads, no value", reads, ""), ("copies, no value", copies, "")];
    for (what, formula, value) in boxes {
        let path = dir.write("dear.vsdx", &one_dear_box(formula, value));
        let mut s = blank_session();
        run(&mut s, "file.open", json!({ "path": path }));
        let started = std::time::Instant::now();
        run(&mut s, "file.save_as", json!({ "path": dir.path("dear.odg") }));
        eprintln!("MEASURED odg of one box, {what}: {} ms", started.elapsed().as_millis());
    }
}
