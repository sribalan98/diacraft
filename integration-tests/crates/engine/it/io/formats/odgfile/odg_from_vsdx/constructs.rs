//! What the style sheets, the pages, the layers and the contents of a shape may hold in a VSDX file, one composed drawing for each: every one is saved as an `.odg`, and the file read again is the drawing.

use diacraft_doc::Document;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};

use super::{Trip, page, rect, root_style};

/// The cells of a frame 2 by 1 with its middle at `(x, y)`, each a number with no formula.
fn frame(x: f64, y: f64) -> String {
    [("PinX", x), ("PinY", y), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)]
        .iter()
        .map(|(name, v)| format!(r#"<Cell N="{name}" V="{v}"/>"#))
        .collect()
}

/// A shape on the root style with the attributes `attrs` and the content `inner`.
fn shape(id: u32, attrs: &str, inner: &str) -> String {
    format!(r#"<Shape ID="{id}" LineStyle="0" FillStyle="0" TextStyle="0" {attrs}>{inner}</Shape>"#)
}

/// A drawing of the page `spec` on the root style.
fn plain(spec: PageSpec) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(spec).build()
}

/// A drawing of the shapes given.
fn shapes(shapes: &[String]) -> Vec<u8> {
    plain(page("", &shapes.concat()))
}

/// A drawing whose rectangle is on the style sheet `style`, whose ID is 5.
fn styled(style: &str) -> Vec<u8> {
    let on = rect(1, 3.0, 5.0).replace(r#"LineStyle="0" FillStyle="0" TextStyle="0""#, r#"LineStyle="5" FillStyle="5" TextStyle="5""#);
    VsdxBuilder::new().styles(&root_style("")).more_styles(style).page(page("", &on)).build()
}

fn styles() -> Vec<(&'static str, Vec<u8>)> {
    let links = r#"LineStyle="0" FillStyle="0" TextStyle="0""#;
    vec![
        ("a style sheet with NameU alone", styled(&format!(r#"<StyleSheet ID="5" NameU="Thin" {links}/>"#))),
        ("a style sheet with Name alone", styled(&format!(r#"<StyleSheet ID="5" Name="Thin" {links}/>"#))),
        ("a style sheet with no name", styled(&format!(r#"<StyleSheet ID="5" {links}/>"#))),
        ("a style sheet with an empty name", styled(&format!(r#"<StyleSheet ID="5" NameU="" Name="" {links}/>"#))),
        ("two style sheets of one name", {
            let one = |id: u32| format!(r#"<StyleSheet ID="{id}" NameU="Thin" Name="Thin" {links}/>"#);
            styled(&[one(5), one(6)].concat())
        }),
        ("a style sheet of a very long name", styled(&format!(r#"<StyleSheet ID="5" NameU="{0}" Name="{0}" {links}/>"#, "n".repeat(1_500)))),
        ("a style sheet with three links", {
            let base = |id: u32, name: &str| format!(r#"<StyleSheet ID="{id}" NameU="{name}" Name="{name}" {links}/>"#);
            styled(
                &[base(1, "A"), base(2, "B"), r#"<StyleSheet ID="5" NameU="C" Name="C" LineStyle="1" FillStyle="2" TextStyle="0"/>"#.to_owned()]
                    .concat(),
            )
        }),
        ("a style sheet that links one after it", {
            styled(concat!(
                r#"<StyleSheet ID="5" NameU="A" Name="A" LineStyle="6" FillStyle="6" TextStyle="6"/>"#,
                r#"<StyleSheet ID="6" NameU="B" Name="B" LineStyle="0" FillStyle="0" TextStyle="0"/>"#
            ))
        }),
        ("a style sheet that links none the drawing has", {
            styled(r#"<StyleSheet ID="5" NameU="A" Name="A" LineStyle="77" FillStyle="77" TextStyle="77"/>"#)
        }),
        ("a shape on a style sheet the drawing has not", { shapes(&[rect(1, 3.0, 5.0).replace(r#"LineStyle="0""#, r#"LineStyle="77""#)]) }),
    ]
}

fn pages() -> Vec<(&'static str, Vec<u8>)> {
    let size = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let whole = |name: &str, id: u32| PageSpec::new(id, name).sheet(size).shapes(&rect(1, 3.0, 5.0));
    let two = |a: PageSpec, b: PageSpec| VsdxBuilder::new().styles(&root_style("")).page(a).page(b).build();
    vec![
        ("a page with no name", plain(whole("", 1))),
        ("a page on a background", two(whole("Page-1", 1).attrs(r#" BackPage="2""#), whole("Back", 2).attrs(r#" Background="1""#))),
        ("a page with no part", plain(whole("Page-1", 1).without_part())),
        ("a page in millimetres at a scale", {
            let cells = concat!(
                r#"<Cell N="PageWidth" V="8.267716535433071" U="MM"/><Cell N="PageHeight" V="11.69291338582677" U="MM"/>"#,
                r#"<Cell N="PageScale" V="0.03937007874015748" U="MM"/><Cell N="DrawingScale" V="3.937007874015748" U="M"/><Cell N="DrawingSizeType" V="4"/><Cell N="DrawingScaleType" V="4"/>"#
            );
            plain(PageSpec::new(1, "Page-1").sheet(cells).shapes(&rect(1, 3.0, 5.0)))
        }),
    ]
}

fn layers() -> Vec<(&'static str, Vec<u8>)> {
    let layer = |ix: u32, name: &str| {
        format!(
            r#"<Row IX="{ix}">{name}<Cell N="Color" V="255"/><Cell N="Status" V="0"/><Cell N="Visible" V="1"/><Cell N="Print" V="1"/><Cell N="Active" V="0"/><Cell N="Lock" V="0"/></Row>"#
        )
    };
    let named = |name: &str| format!(r#"<Cell N="Name" V="{name}"/><Cell N="NameUniv" V="{name}"/>"#);
    let on = |rows: &[String], member: &str| {
        let section = format!(r#"<Section N="Layer">{}</Section>"#, rows.concat());
        plain(page(&section, &rect(1, 3.0, 5.0).replace("<Text>", &format!(r#"<Cell N="LayerMember" V="{member}"/><Text>"#))))
    };
    vec![
        ("a layer", on(&[layer(0, &named("Walls"))], "0")),
        ("two layers of one name", on(&[layer(0, &named("Walls")), layer(1, &named("Walls"))], "0;1")),
        ("a layer with no name", on(&[layer(0, "")], "0")),
        ("a layer with an empty name", on(&[layer(0, &named(""))], "0")),
        ("a layer named as one of the format's own", on(&[layer(0, &named("layout"))], "0")),
        ("a shape on a layer the page has not", on(&[layer(0, &named("Walls"))], "0;7")),
        ("a layer whose index is not its place", on(&[layer(4, &named("Walls"))], "4")),
    ]
}

fn contents() -> Vec<(&'static str, Vec<u8>)> {
    let with = |inner: &str| shapes(&[rect(1, 3.0, 5.0).replace("<Text>hello</Text>", inner)]);
    let master = || MasterSpec::new(2, "Box").shapes(&rect(5, 1.0, 0.5));
    let instance = |attrs: &str| shape(1, attrs, &frame(3.0, 5.0));
    let on_master = |attrs: &str| VsdxBuilder::new().styles(&root_style("")).master(master()).page(page("", &instance(attrs))).build();
    vec![
        (
            "shape data of one label",
            with(concat!(
                r#"<Section N="Property"><Row N="Cost"><Cell N="Value" V="1"/><Cell N="Label" V="Cost"/><Cell N="Type" V="2"/></Row>"#,
                r#"<Row N="Row_2"><Cell N="Value" V="x" U="STR"/><Cell N="Label" V="Cost"/><Cell N="Type" V="0"/></Row></Section><Text>hello</Text>"#
            )),
        ),
        (
            "user cells and links",
            with(concat!(
                r#"<Section N="User"><Row N="a"><Cell N="Value" V="1" F="1+0"/><Cell N="Prompt" V=""/></Row></Section>"#,
                r#"<Section N="Hyperlink"><Row N="Row_1"><Cell N="Description" V="site"/><Cell N="Address" V="https://example.com/"/><Cell N="SubAddress" V=""/></Row></Section><Text>hello</Text>"#
            )),
        ),
        (
            "runs, fields and tabs",
            with(concat!(
                r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Size" V="0.2"/></Row></Section>"#,
                r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="3" U="STR" F="PAGENAME()"/><Cell N="Format" V="esc(0)" U="STR"/><Cell N="Type" V="4"/></Row></Section>"#,
                "<Text><cp IX=\"0\"/>one<cp IX=\"1\"/>\ttwo <fld IX=\"0\">Page-1</fld>\nthree</Text>"
            )),
        ),
        (
            "a font the drawing does not name",
            with(
                r#"<Section N="Character"><Row IX="0"><Cell N="Font" V="Nobody Sans"/><Cell N="Color" V="Themed"/></Row></Section><Text>hello</Text>"#,
            ),
        ),
        ("an instance of a master", on_master(r#"Type="Shape" Master="2""#)),
        ("an instance of a master the drawing has not", on_master(r#"Type="Shape" Master="9""#)),
        ("a formula with no value", with(r##"<Cell N="FillForegnd" V="0" E="#REF!" F="REF()"/><Text>hello</Text>"##)),
        (
            "a value that inherits its theme",
            with(r#"<Cell N="FillForegnd" V="Themed" F="THEMEVAL()"/><Cell N="QuickStyleFillColor" V="1"/><Text>hello</Text>"#),
        ),
    ]
}

/// **A shape of many outlines** (a map drawn as one shape): each is a section of its own, and none of them is left out. One that has more than half of them from its master has them all, too.
#[test]
fn a_shape_of_a_thousand_outlines_is_saved() {
    let bars = |from: u32, to: u32| -> String {
        let bar = |ix: u32| {
            let y = f64::from(ix % 32) / 32.0;
            let x = f64::from(ix / 32) / 32.0;
            let row = |kind: &str, at: u32, x: f64| format!(r#"<Row T="{kind}" IX="{at}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#);
            format!(r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="1"/>{}{}</Section>"#, row("MoveTo", 1, x), row("LineTo", 2, x + 0.03125))
        };
        (from..to).map(bar).collect()
    };
    let own = shapes(&[shape(1, r#"Type="Shape""#, &[frame(3.0, 5.0), bars(0, 1_000)].concat())]);
    let master = MasterSpec::new(2, "Map").shapes(&shape(5, r#"Type="Shape""#, &[frame(1.0, 0.5), bars(0, 600)].concat()));
    let instance = shape(1, r#"Type="Shape" Master="2""#, &[frame(3.0, 5.0), bars(600, 1_000)].concat());
    let shared = VsdxBuilder::new().styles(&root_style("")).master(master).page(page("", &instance)).build();
    for (what, bytes, held) in [("its own", own, 1_000), ("its master's too", shared, 400)] {
        let trip = Trip::of(&bytes);
        let count =
            |doc: &Document| doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
        assert_eq!(count(&trip.before), held, "{what}: the drawing");
        assert!(count(&trip.after()) >= held, "{what}: the file");
        trip.same();
    }
}

/// Every construct is saved, and the file read again is the drawing: what is refused, and what the check of the save finds, is told of all of them at once.
#[test]
fn every_construct_of_a_vsdx_file_is_saved_and_read_back() {
    let all = [styles(), pages(), layers(), contents()];
    let mut wrong: Vec<String> = Vec::new();
    for (what, bytes) in all.into_iter().flatten() {
        match Trip::try_of(&bytes) {
            Err(words) => wrong.push(format!("{what}: not saved: {words}")),
            Ok(trip) => {
                let classes = trip.classes();
                let found = diacraft_engine::check::explain(&trip.before, &trip.after());
                if !classes.is_empty() || !found.is_empty() {
                    let found: Vec<String> = found.into_iter().take(3).collect();
                    wrong.push(format!("{what}: {classes:?} {found:?} {}", trip.said["warnings"]));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}
