//! Shapes, groups and pictures a VSDX file may hold that an `.odg` has no plain element for, one composed drawing each: every one is saved, and the file read again is the drawing.

use diacraft_testkit::package::{DIR, Pkg, VsdxBuilder};
use diacraft_testkit::scenejson_media::png;

use super::{Trip, drawing, page, root_style, shape};

const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

/// The cells of a frame 2 by 1 with its middle at `(x, y)`, each a number with no formula.
fn frame(x: f64, y: f64) -> String {
    [("PinX", x), ("PinY", y), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)]
        .iter()
        .map(|(name, v)| format!(r#"<Cell N="{name}" V="{v}"/>"#))
        .collect()
}

/// The rows of a rectangle 2 by 1 as section `ix`, with the cells `flags` of the section.
fn outline(ix: u32, flags: &str) -> String {
    let rows: String = [(0, 0), (2, 0), (2, 1), (0, 1), (0, 0)]
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            format!(r#"<Row T="{kind}" IX="{}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#, i + 1)
        })
        .collect();
    format!(r#"<Section N="Geometry" IX="{ix}">{flags}{rows}</Section>"#)
}

/// A drawing with a picture part, `inner` the picture shape's data.
fn pictured(attrs: &str, inner: &str) -> Vec<u8> {
    let sheet = format!("{}{inner}", frame(3.0, 5.0));
    let spec = page("", &shape(1, attrs, &sheet)).rel("rId1", IMAGE, "../media/image1.png");
    let media = Pkg::new().default_type("png", "image/png").part_without_override(&format!("{DIR}/media/image1.png"), png());
    VsdxBuilder::new().styles(&root_style("")).page(spec).with(media).build()
}

/// A shape whose frame cell `name` holds a text.
fn words_for(name: &str) -> Vec<u8> {
    let cells = frame(3.0, 5.0).replace(&format!(r#"N="{name}" V=""#), &format!(r#"N="{name}" V="Themed"#));
    drawing(&shape(1, r#"Type="Shape""#, &format!("{cells}{}", outline(0, ""))))
}

fn figures() -> Vec<(&'static str, Vec<u8>)> {
    let own = |inner: &str| drawing(&shape(1, r#"Type="Shape""#, &format!("{}{inner}", frame(3.0, 5.0))));
    let group = |cells: &str, inner: &str| drawing(&shape(1, r#"Type="Group" NameU="G" Name="G""#, &format!("{cells}{inner}")));
    let member = |id: u32| shape(id, r#"Type="Shape""#, &format!("{}{}", frame(1.0, 0.5), outline(0, "")));
    vec![
        ("a shape with no geometry", own("<Text>words</Text>")),
        ("a shape with no cells at all", drawing(&shape(1, r#"Type="Shape""#, ""))),
        ("a shape with no size", drawing(&shape(1, r#"Type="Shape""#, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Text>words</Text>"#))),
        ("a frame cell of no number", own(r#"<Cell N="Angle" V="Themed"/>"#)),
        ("a width of no number", words_for("Width")),
        ("a pin of no number", words_for("PinX")),
        ("a local pin of no number", words_for("LocPinY")),
        ("a frame cell of no value", own(r#"<Cell N="Angle" V=""/>"#)),
        ("two sections", own(&[outline(0, ""), outline(1, r#"<Cell N="NoFill" V="1"/>"#)].concat())),
        ("a hidden section", own(&outline(0, r#"<Cell N="NoShow" V="1"/>"#))),
        (
            "an endless line",
            own(
                r#"<Section N="Geometry" IX="0"><Row T="InfiniteLine" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="1"/><Cell N="B" V="1"/></Row></Section>"#,
            ),
        ),
        (
            "a row of a type nobody lists",
            own(
                r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="WaveTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row></Section>"#,
            ),
        ),
        ("a group", group(&frame(3.0, 5.0), &format!("<Shapes>{}</Shapes>", member(2)))),
        ("a group with no members", group(&frame(3.0, 5.0), "")),
        ("a group with words and no size", {
            let point = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="5"/><Cell N="Width" V="0"/><Cell N="Height" V="0"/>"#;
            group(point, &format!("<Text>words</Text><Shapes>{}</Shapes>", member(2)))
        }),
        ("a group as wide as nothing", {
            let line = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="5"/><Cell N="Width" V="0"/><Cell N="Height" V="2"/><Cell N="LocPinY" V="1"/>"#;
            group(line, &format!("<Text>words</Text>{}<Shapes>{}</Shapes>", outline(0, ""), member(2)))
        }),
        ("a shape of the type of none that holds shapes", {
            drawing(&shape(1, r#"Type="Shape""#, &format!("{}<Shapes>{}</Shapes>", frame(3.0, 5.0), member(2))))
        }),
        ("a member turned and flipped in a turned group", {
            let turned = format!("{}<Cell N=\"Angle\" V=\"0.5\"/><Cell N=\"FlipX\" V=\"1\"/>", frame(3.0, 5.0));
            let inner = shape(
                2,
                r#"Type="Shape""#,
                &format!("{}<Cell N=\"Angle\" V=\"0.3\"/><Cell N=\"FlipY\" V=\"1\"/>{}<Text>in</Text>", frame(1.0, 0.5), outline(0, "")),
            );
            group(&turned, &format!("<Shapes>{inner}</Shapes>"))
        }),
        ("a line that is glued to nothing", {
            let cells = concat!(
                r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0"/>"#,
                r#"<Cell N="BeginX" V="3"/><Cell N="BeginY" V="5"/><Cell N="EndX" V="5"/><Cell N="EndY" V="5"/>"#
            );
            drawing(&shape(1, r#"Type="Shape""#, &format!("{cells}{}", outline(0, r#"<Cell N="NoFill" V="1"/>"#))))
        }),
        ("a line with an end of no number", {
            let cells = r#"<Cell N="BeginX" V="Themed"/><Cell N="BeginY" V="5"/><Cell N="EndX" V="5"/><Cell N="EndY" V="5"/>"#;
            drawing(&shape(1, r#"Type="Shape""#, &format!("{}{cells}", frame(3.0, 5.0))))
        }),
    ]
}

fn pictures() -> Vec<(&'static str, Vec<u8>)> {
    let data = r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#;
    let place = r#"<Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/>"#;
    vec![
        ("a picture", pictured(r#"Type="Foreign""#, &format!("{place}{data}"))),
        ("a picture with words", pictured(r#"Type="Foreign""#, &format!("{place}{data}<Text>words</Text>"))),
        (
            "a picture that is cropped",
            pictured(r#"Type="Foreign""#, &format!("{}{data}", place.replace(r#"N="ImgWidth" V="2""#, r#"N="ImgWidth" V="5""#))),
        ),
        ("a picture with no data", pictured(r#"Type="Foreign""#, place)),
        ("a picture whose data the file has not", pictured(r#"Type="Foreign""#, &format!("{place}{}", data.replace("rId1", "rId9")))),
        ("a line that is a picture", {
            let ends = r#"<Cell N="BeginX" V="2"/><Cell N="BeginY" V="5"/><Cell N="EndX" V="4"/><Cell N="EndY" V="5"/>"#;
            pictured(r#"Type="Foreign""#, &format!("{place}{ends}{data}"))
        }),
        ("a line that is a picture beside its ends", {
            let ends = r#"<Cell N="BeginX" V="1"/><Cell N="BeginY" V="2"/><Cell N="EndX" V="7"/><Cell N="EndY" V="9"/><Cell N="Angle" V="0.5"/>"#;
            pictured(r#"Type="Foreign""#, &format!("{place}{ends}{}{data}", outline(0, "")))
        }),
    ]
}

#[test]
fn every_figure_and_picture_of_a_vsdx_file_is_saved_and_read_back() {
    let all = [figures(), pictures()];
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

/// A picture that is a group has two contents, and the writer has no element for it: it is refused in words, and nothing is lost without one.
#[test]
fn a_picture_that_holds_a_shape_is_refused_in_words() {
    let inner = shape(2, r#"Type="Shape""#, &format!("{}{}", frame(1.0, 0.5), outline(0, "")));
    let data = r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#;
    let words = Trip::try_of(&pictured(r#"Type="Foreign""#, &format!("{data}<Shapes>{inner}</Shapes>"))).err().expect("refused");
    assert!(words.contains("a new picture that is a group"), "{words}");
}
