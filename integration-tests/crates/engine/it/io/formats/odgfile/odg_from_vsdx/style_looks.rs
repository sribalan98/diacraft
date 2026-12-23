//! **The look that a style sheet gives a shape** (`docs/commands/file.md`): the file holds no link of the shape to the style sheet, so what the sheet says of the fill, the line and the
//! block of the text is the shape's own in the file. A group has no look in the format's markup, and keeps the whole of it in DiaCraft's data.

use diacraft_doc::{CellAddr, Document, RowKey};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};

use super::text_styles::shown;
use super::{Trip, cells, lines, page, rect, root_style};

/// The cells the style sheet of these tests says, each with what it comes to.
const LOOK: [(&str, &str); 17] = [
    ("FillForegnd", "#ffffff"),
    ("FillBkgnd", "#336699"),
    ("FillPattern", "28.0000"),
    ("FillForegndTrans", "0.2500"),
    ("FillBkgndTrans", "0.5000"),
    ("LineWeight", "0.0300"),
    ("LineColor", "#aa0000"),
    ("LinePattern", "2.0000"),
    ("Rounding", "0.1000"),
    ("LineCap", "1.0000"),
    ("LineColorTrans", "0.5000"),
    ("TextBkgnd", "#ffff00"),
    ("TextBkgndTrans", "0.5000"),
    ("VerticalAlign", "0.0000"),
    ("LeftMargin", "0.2500"),
    ("TopMargin", "0.1250"),
    ("DefaultTabStop", "0.7500"),
];

/// The outline of the groups here, as large as they are.
const FRAME: [(f64, f64); 5] = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0), (0.0, 0.0)];

/// The style sheet 1, which says [`LOOK`], and the style sheet 2, which is based on it and says a color.
fn sheets() -> String {
    let said: String = LOOK.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect();
    let sheet = |id: u32, on: u32, said: &str| {
        format!(r#"<StyleSheet ID="{id}" NameU="Made {id}" Name="Made {id}" LineStyle="{on}" FillStyle="{on}" TextStyle="{on}">{said}</StyleSheet>"#)
    };
    root_style("") + &sheet(1, 0, &said) + &sheet(2, 1, r##"<Cell N="FillBkgnd" V="#123456"/>"##)
}

/// `shape` with its three links to the style sheet `id`.
fn on(id: u32, shape: &str) -> String {
    shape.replacen(r#"LineStyle="0" FillStyle="0" TextStyle="0""#, &format!(r#"LineStyle="{id}" FillStyle="{id}" TextStyle="{id}""#), 1)
}

/// `shape` with no text.
fn wordless(shape: &str) -> String {
    shape.replace("<Text>hello</Text>", "")
}

/// A group of 4 by 2 inches on the root style, with the content `inner` before its members.
fn group(id: u32, y: f64, inner: &str, members: &str) -> String {
    let frame = cells(&[
        ("PinX", 4.0, ""),
        ("PinY", y, ""),
        ("Width", 4.0, ""),
        ("Height", 2.0, ""),
        ("LocPinX", 2.0, "Width*0.5"),
        ("LocPinY", 1.0, "Height*0.5"),
    ]);
    format!(r#"<Shape ID="{id}" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{frame}{inner}<Shapes>{members}</Shapes></Shape>"#)
}

/// What each cell of [`LOOK`] comes to for the shape at `path` of the first page, by its name.
fn look(doc: &Document, path: &[u32]) -> Vec<(&'static str, String)> {
    LOOK.iter().map(|(name, _)| (*name, shown(doc, path, &CellAddr::direct(name)).to_ascii_lowercase())).collect()
}

/// [`LOOK`], with another second color of the fill.
fn wanted(second: &str) -> Vec<(&'static str, String)> {
    LOOK.iter().map(|(name, value)| (*name, if *name == "FillBkgnd" { second } else { value }.to_owned())).collect()
}

/// Saves the drawing of `shapes` and `masters` and looks at each path in the drawing, in the file, and in the file saved into itself after the first shape was moved.
fn keeps(masters: Vec<MasterSpec>, shapes: &str, paths: &[(&[u32], &str)]) {
    let mut drawing = VsdxBuilder::new().styles(&sheets()).page(page("", shapes));
    for master in masters {
        drawing = drawing.master(master);
    }
    let trip = Trip::of(&drawing.build());
    assert_eq!(trip.classes(), Vec::<String>::new(), "{}", trip.said["checked"]);
    let after = trip.after();
    let first = after.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let page = after.pages.get(0).unwrap().id;
    let moved = trip.holds_after("shape.move", serde_json::json!({ "page": page, "ids": [first], "dx": 0.5, "dy": 0.25 }));
    for (path, second) in paths {
        for (doc, which) in [(&trip.before, "the drawing"), (&after, "the file"), (&moved, "the file after an edit")] {
            assert_eq!(look(doc, path), wanted(second), "{which} at {path:?}");
        }
    }
    trip.saves_again();
}

/// A shape with words and one with none, on the style sheet and on one based on it; and a member of a group that stands on the root.
#[test]
fn a_shape_keeps_the_look_of_its_style_sheet() {
    let shapes = [
        on(1, &rect(1, 2.0, 9.0)),
        on(1, &wordless(&rect(2, 2.0, 7.0))),
        on(2, &rect(3, 6.0, 9.0)),
        group(4, 4.0, "", &(on(1, &wordless(&rect(5, 1.0, 1.0))) + &on(2, &rect(6, 3.0, 1.0)))),
    ];
    let (one, two) = ("#336699", "#123456");
    keeps(Vec::new(), &shapes.concat(), &[(&[0], one), (&[1], one), (&[2], two), (&[3, 0], one), (&[3, 1], two)]);
}

/// A group that draws a frame and one that draws none, each with words and with none, and one inside another group.
#[test]
fn a_group_keeps_the_look_of_its_style_sheet() {
    let words = "<Text>Pump</Text>";
    let framed = lines(&FRAME);
    let shapes = [
        on(1, &group(1, 9.5, &framed, &rect(2, 2.0, 1.0))),
        on(1, &group(3, 7.0, &format!("{framed}{words}"), &rect(4, 2.0, 1.0))),
        on(2, &group(5, 4.5, "", &rect(6, 2.0, 1.0))),
        on(2, &group(7, 2.0, words, &rect(8, 2.0, 1.0))),
        group(9, 1.0, "", &on(1, &group(10, 1.0, &framed, &rect(11, 2.0, 1.0)))),
    ];
    let (one, two) = ("#336699", "#123456");
    keeps(Vec::new(), &shapes.concat(), &[(&[0], one), (&[1], one), (&[2], two), (&[3], two), (&[4, 0], one)]);
}

/// Instances of masters whose shapes stand on the style sheet: a shape, and a group with a frame and its member.
#[test]
fn an_instance_keeps_the_look_of_its_masters_style_sheet() {
    let masters = vec![
        MasterSpec::new(1, "Alone").shapes(&on(1, &rect(5, 1.0, 0.5))),
        MasterSpec::new(2, "Framed").shapes(&on(1, &group(6, 1.0, &lines(&FRAME), &on(2, &wordless(&rect(7, 2.0, 1.0)))))),
    ];
    let shapes = concat!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="8"/></Shape>"#,
        r#"<Shape ID="2" Type="Group" Master="2"><Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Shapes><Shape ID="3" Type="Shape" MasterShape="7"/></Shapes></Shape>"#
    );
    let (one, two) = ("#336699", "#123456");
    keeps(masters, shapes, &[(&[0], one), (&[1], one), (&[1, 0], two)]);
}

/// What the shape or its master says itself stands over the style sheet: a cell the shape holds, one its master holds, and a fill of none that the shape holds.
#[test]
fn a_cell_of_the_shape_or_its_master_stands_over_the_style_sheet() {
    let of_a_master = on(1, &rect(5, 1.0, 0.5)).replacen(r#"<Cell N="PinX""#, r##"<Cell N="FillBkgnd" V="#00aa00"/><Cell N="PinX""##, 1);
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="8"/></Shape>"#;
    let own =
        on(1, &rect(2, 3.0, 5.0)).replacen(r#"<Cell N="PinX""#, r##"<Cell N="FillBkgnd" V="#0000aa"/><Cell N="TextBkgnd" V="0"/><Cell N="PinX""##, 1);
    let bytes = VsdxBuilder::new()
        .styles(&sheets())
        .master(MasterSpec::new(1, "Alone").shapes(&of_a_master))
        .page(page("", &format!("{instance}{own}")))
        .build();
    let trip = Trip::of(&bytes);
    let after = trip.after();
    for doc in [&trip.before, &after] {
        assert_eq!(shown(doc, &[0], &CellAddr::direct("FillBkgnd")).to_ascii_lowercase(), "#00aa00");
        assert_eq!(shown(doc, &[1], &CellAddr::direct("FillBkgnd")).to_ascii_lowercase(), "#0000aa");
        assert_eq!(shown(doc, &[1], &CellAddr::direct("TextBkgnd")), "0.0000");
        assert_eq!(shown(doc, &[0], &CellAddr::direct("TextBkgnd")).to_ascii_lowercase(), "#ffff00");
    }
    trip.same();
}

/// The gradient of a style sheet, with its angle and both its stops, on a shape and on a group with a frame. A gradient that nothing turns on gives a shape no stops.
#[test]
fn a_shape_keeps_the_gradient_of_its_style_sheet() {
    let stop = |ix: u32, color: &str, at: f64| {
        format!(
            r#"<Row IX="{ix}"><Cell N="GradientStopColor" V="{color}"/><Cell N="GradientStopColorTrans" V="0"/><Cell N="GradientStopPosition" V="{at}"/></Row>"#
        )
    };
    let stops = format!(r#"<Section N="FillGradient">{}{}</Section>"#, stop(0, "#ff0000", 0.0), stop(1, "#0000ff", 1.0));
    let sheet = |id: u32, enabled: u32| {
        let said = cells(&[
            ("FillPattern", 1.0, ""),
            ("FillGradientEnabled", f64::from(enabled), ""),
            ("FillGradientDir", 0.0, ""),
            ("FillGradientAngle", 0.5, ""),
        ]);
        format!(r#"<StyleSheet ID="{id}" NameU="Made {id}" Name="Made {id}" LineStyle="0" FillStyle="0" TextStyle="0">{said}{stops}</StyleSheet>"#)
    };
    let shapes = [on(1, &rect(1, 2.0, 9.0)), on(1, &group(2, 6.0, &lines(&FRAME), &rect(3, 2.0, 1.0))), on(2, &rect(4, 2.0, 3.0))];
    let styles = root_style("") + &sheet(1, 1) + &sheet(2, 0);
    let trip = Trip::of(&VsdxBuilder::new().styles(&styles).page(page("", &shapes.concat())).build());
    let of = |doc: &Document, path: &[u32]| {
        let stop = |ix: u32, name: &str| shown(doc, path, &CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), name)).to_ascii_lowercase();
        let row = |ix: u32| [stop(ix, "GradientStopColor"), stop(ix, "GradientStopPosition")];
        (shown(doc, path, &CellAddr::direct("FillGradientEnabled")), shown(doc, path, &CellAddr::direct("FillGradientAngle")), row(0), row(1))
    };
    let gradient = ("1.0000".to_owned(), "0.5000".to_owned(), ["#ff0000", "0.0000"].map(str::to_owned), ["#0000ff", "1.0000"].map(str::to_owned));
    let after = trip.after();
    for path in [&[0][..], &[1]] {
        assert_eq!(of(&trip.before, path), gradient, "the drawing at {path:?}");
        assert_eq!(of(&after, path), gradient, "the file at {path:?}");
    }
    assert!(!after.pages.get(0).unwrap().shapes.get(2).unwrap().sheet.sections.iter().any(|section| section.name.as_str() == "FillGradient"));
    trip.saves_again();
}

/// A formula of a style sheet that comes to no value is the shape's own in the file, as it is. One that asks the theme has no place in the copy, which holds the value the theme gives it: with none, the
/// cell is told.
#[test]
fn a_formula_of_a_style_sheet_that_comes_to_no_value_is_kept_or_told() {
    let trip = |formula: &str| {
        let sheet = format!(
            r#"<StyleSheet ID="1" NameU="Made" Name="Made" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="FillBkgnd" F="{formula}"/></StyleSheet>"#
        );
        Trip::of(&VsdxBuilder::new().styles(&(root_style("") + &sheet)).page(page("", &on(1, &rect(1, 3.0, 5.0)))).build())
    };
    let told = "a setting of the fill or the line that a style sheet gives by a formula that comes to no value";
    let kept = trip("NOSUCHFUNCTION(1)");
    let warnings = kept.said["warnings"].to_string();
    assert!(!warnings.contains(told), "{warnings}");
    let after = kept.after();
    let cell = after.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cell("FillBkgnd").cloned();
    assert_eq!(cell.as_ref().and_then(|cell| cell.formula.text()), Some("NOSUCHFUNCTION(1)"), "{cell:?}");
    let warnings = trip("THEMEGUARD(NOSUCHFUNCTION(1))").said["warnings"].to_string();
    assert!(warnings.contains(told), "{warnings}");
}

/// **The stops of a gradient of a style sheet are put in one pass**: those of a group are its own, each once, and a gradient of more than a save writes is refused in words.
#[test]
fn a_gradient_of_a_style_sheet_has_at_most_the_rows_a_save_writes() {
    let drawing = |stops: u32| {
        let stop = |ix: u32| {
            let place = f64::from(ix) / f64::from(stops);
            format!(
                r##"<Row IX="{ix}"><Cell N="GradientStopColor" V="#ff0000"/><Cell N="GradientStopColorTrans" V="0"/><Cell N="GradientStopPosition" V="{place}"/></Row>"##
            )
        };
        let rows: String = (0..stops).map(stop).collect();
        let said = format!(r#"<Cell N="FillPattern" V="1"/><Cell N="FillGradientEnabled" V="1"/><Section N="FillGradient">{rows}</Section>"#);
        let sheet = format!(r#"<StyleSheet ID="1" NameU="Made 1" Name="Made 1" LineStyle="0" FillStyle="0" TextStyle="0">{said}</StyleSheet>"#);
        let shapes = on(1, &group(9, 5.0, &lines(&FRAME), &rect(3, 1.0, 1.0)));
        VsdxBuilder::new().styles(&(root_style("") + &sheet)).page(page("", &shapes)).build()
    };
    let trip = Trip::of(&drawing(2_000));
    let after = trip.after();
    let group = after.pages.get(0).unwrap().shapes.get(0).unwrap();
    let held = group.sheet.sections.iter().find(|held| held.name.as_str() == "FillGradient").expect("the gradient");
    assert_eq!(held.rows.iter().map(|row| row.ix).collect::<Vec<_>>(), (0..2_000).map(Some).collect::<Vec<_>>());
    let words = Trip::try_of(&drawing(20_001)).err().expect("too many");
    assert!(words.contains("FillGradient") && words.contains("20000"), "{words}");
}
