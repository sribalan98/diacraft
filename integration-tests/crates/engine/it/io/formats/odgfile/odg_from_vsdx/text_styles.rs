//! **The text formatting that a style sheet gives a shape** (`docs/commands/file.md`): the file holds no link of the shape to the style sheet, so the shape holds the formatting itself, where
//! another program reads it and DiaCraft does. The shape's own cells win over its master's, and its master's over the style sheet's.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};

use super::{Trip, cells, page, rect, root_style};
use crate::support::odg_build::part_of;

/// A root of 12 points in Arial, and a style sheet of 8 points, bold, blue and right-aligned, on a sheet that says nothing of its own.
fn styles() -> String {
    let root = concat!(
        r##"<Section N="Character"><Row IX="0"><Cell N="Font" V="Arial"/><Cell N="Color" V="#000000"/><Cell N="Style" V="0"/><Cell N="Size" V="0.1666666666666667"/></Row></Section>"##,
        r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="1"/></Row></Section>"#
    );
    let small = concat!(
        r#"<StyleSheet ID="1" NameU="Small" Name="Small" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="TextBkgnd" V="2"/><Section N="Character"><Row IX="0"><Cell N="Font" V="Courier New"/>"#,
        r##"<Cell N="Color" V="#0000ff"/><Cell N="Style" V="1"/><Cell N="Size" V="0.1111111111111111"/></Row></Section><Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section></StyleSheet>"##,
        r#"<StyleSheet ID="2" NameU="On small" Name="On small" LineStyle="0" FillStyle="0" TextStyle="1"/>"#
    );
    root_style(root) + small
}

/// `shape` with its text on the style sheet `id`.
fn on(id: u32, shape: &str) -> String {
    shape.replacen(r#"TextStyle="0""#, &format!(r#"TextStyle="{id}""#), 1)
}

/// `shape` with `row` as its own row of characters.
fn with_row(shape: &str, row: &str) -> String {
    shape.replacen("<Text>", &format!(r#"<Section N="Character"><Row IX="0">{row}</Row></Section><Text>"#), 1)
}

/// What holds for the shape at `path` of the first page at `addr`: a number to four places, or the text.
pub(super) fn shown(doc: &Document, path: &[u32], addr: &CellAddr) -> String {
    let page = doc.pages.get(0).unwrap().id;
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
    let value = Resolver::new(doc).resolve(&at, addr).and_then(|found| found.value.cell?.value.clone());
    value.map_or_else(String::new, |value| value.number().map_or_else(|| value.text().to_owned(), |n| format!("{n:.4}")))
}

/// The font, color, style and size of row 0, the alignment and the background that hold for the shape at `path` of the first page.
fn look(doc: &Document, path: &[u32]) -> [String; 6] {
    let row = |section: &str, name: &str| shown(doc, path, &CellAddr::in_row(section, None, RowKey::Ix(0), name));
    [
        row("Character", "Font"),
        row("Character", "Color"),
        row("Character", "Style"),
        row("Character", "Size"),
        row("Paragraph", "HorzAlign"),
        shown(doc, path, &CellAddr::direct("TextBkgnd")),
    ]
}

fn owned(look: [&str; 6]) -> [String; 6] {
    look.map(str::to_owned)
}

/// Saves the drawing, checks that nothing of the text formatting is told as lost, that the shape at each path looks as `wanted` in the drawing and in the file, and that the file is saved again.
fn keeps(trip: &Trip, wanted: &[(&[u32], [&str; 6])]) {
    let warnings = trip.said["warnings"].to_string();
    assert!(!warnings.contains("text formatting"), "{warnings}");
    assert!(!trip.classes().contains(&"text-formatting".to_owned()), "{}", trip.said["checked"]);
    let after = trip.after();
    for (path, look_of) in wanted {
        assert_eq!(look(&trip.before, path), owned(*look_of), "the drawing at {path:?}");
        assert_eq!(look(&after, path), owned(*look_of), "the file at {path:?}");
    }
    trip.saves_again();
}

/// A shape on the style sheet, on one based on it, with a size of its own, with no text, and on the root.
#[test]
fn the_text_formatting_of_a_style_sheet_is_the_shapes_own_in_the_file() {
    let shapes = [
        on(1, &rect(1, 2.0, 9.0)),
        on(2, &rect(2, 2.0, 7.0)),
        with_row(&on(1, &rect(3, 2.0, 5.0)), r#"<Cell N="Size" V="0.25"/>"#),
        on(1, &rect(4, 2.0, 3.0)).replace("<Text>hello</Text>", ""),
        rect(5, 2.0, 1.0),
    ];
    let trip = Trip::of(&VsdxBuilder::new().styles(&styles()).page(page("", &shapes.concat())).build());
    let small = ["Courier New", "#0000ff", "1.0000", "0.1111", "2.0000", "2.0000"];
    let own_size = ["Courier New", "#0000ff", "1.0000", "0.2500", "2.0000", "2.0000"];
    keeps(&trip, &[(&[0], small), (&[1], small), (&[2], own_size), (&[3], small), (&[4], ["Arial", "#000000", "0.0000", "0.1667", "1.0000", ""])]);
    // Where another program reads it.
    let content = part_of(&trip.bytes(), "content.xml");
    for attribute in [r#"fo:font-size="8pt""#, r##"fo:color="#0000ff""##, r#"fo:font-weight="bold""#, r#"fo:text-align="right""#, "Courier New"] {
        assert!(content.contains(attribute), "{attribute}");
    }
}

/// An instance whose master stands on the style sheet, and a member of a group whose master shape does: the master's own cells win over the style sheet's.
#[test]
fn the_text_formatting_of_a_masters_style_sheet_is_the_shapes_own_in_the_file() {
    let of_a_master = with_row(&on(1, &rect(5, 1.0, 0.5)), r##"<Cell N="Color" V="#ff0000"/>"##);
    let group = |id: u32, attrs: &str, members: &str| {
        format!(
            concat!(
                r#"<Shape ID="{id}" Type="Group"{attrs}><Cell N="PinX" V="4"/><Cell N="PinY" V="8"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
                r#"<Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Shapes>{members}</Shapes></Shape>"#
            ),
            id = id,
            attrs = attrs,
            members = members
        )
    };
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="5"/></Shape>"#;
    let grouped = group(2, r#" Master="2""#, r#"<Shape ID="3" Type="Shape" MasterShape="5"/>"#);
    let bytes = VsdxBuilder::new()
        .styles(&styles())
        .master(MasterSpec::new(1, "Alone").shapes(&of_a_master))
        .master(MasterSpec::new(2, "In a group").shapes(&group(4, "", &of_a_master)))
        .page(page("", &format!("{instance}{grouped}")))
        .build();
    let red = ["Courier New", "#ff0000", "1.0000", "0.1111", "2.0000", "2.0000"];
    keeps(&Trip::of(&bytes), &[(&[0], red), (&[1, 0], red)]);
}

/// A group whose own words stand on the style sheet, one with a size of its own, one whose master has the words and stands on the style sheet, and one inside another group. The place of the words in
/// their block is the style sheet's too, and no member takes any of it.
#[test]
fn the_text_formatting_of_a_style_sheet_is_a_groups_own_in_the_file() {
    let placed = r#"<Cell N="TextBkgnd" V="2"/><Cell N="VerticalAlign" V="0"/><Cell N="LeftMargin" V="0.25"/>"#;
    let sheets = styles().replacen(r#"<Cell N="TextBkgnd" V="2"/>"#, placed, 1);
    let frame = |y: f64| {
        cells(&[
            ("PinX", 4.0, ""),
            ("PinY", y, ""),
            ("Width", 4.0, ""),
            ("Height", 2.0, ""),
            ("LocPinX", 2.0, "Width*0.5"),
            ("LocPinY", 1.0, "Height*0.5"),
        ])
    };
    let group = |id: u32, style: u32, inner: &str, y: f64| {
        format!(r#"<Shape ID="{id}" Type="Group" LineStyle="0" FillStyle="0" TextStyle="{style}">{}{inner}</Shape>"#, frame(y))
    };
    let member = |id: u32| format!("<Shapes>{}</Shapes>", rect(id, 2.0, 1.0));
    let sized = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.25"/></Row></Section>"#;
    let instance = concat!(
        r#"<Shape ID="5" Type="Group" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="3"/>"#,
        r#"<Shapes><Shape ID="6" Type="Shape" MasterShape="8"/></Shapes></Shape>"#
    );
    let inner = group(10, 1, &format!("<Text>Inner</Text>{}", member(11)), 1.0);
    let shapes = [
        group(1, 1, &format!("<Text>Pump</Text>{}", member(2)), 9.0),
        group(3, 2, &format!("{sized}<Text>Tank</Text>{}", member(4)), 6.0),
        instance.to_owned(),
        group(9, 0, &format!("<Shapes>{inner}</Shapes>"), 1.0),
    ];
    let master = group(7, 1, &format!("<Text>Valve</Text>{}", member(8)), 1.0);
    let bytes = VsdxBuilder::new().styles(&sheets).master(MasterSpec::new(1, "With words").shapes(&master)).page(page("", &shapes.concat())).build();
    let trip = Trip::of(&bytes);
    let small = ["Courier New", "#0000ff", "1.0000", "0.1111", "2.0000", "2.0000"];
    let own_size = ["Courier New", "#0000ff", "1.0000", "0.2500", "2.0000", "2.0000"];
    let root = ["Arial", "#000000", "0.0000", "0.1667", "1.0000", ""];
    keeps(&trip, &[(&[0], small), (&[1], own_size), (&[2], small), (&[3, 0], small), (&[0, 0], root)]);
    let after = trip.after();
    for doc in [&trip.before, &after] {
        for path in [&[0][..], &[1], &[2], &[3, 0]] {
            let placed = ["VerticalAlign", "LeftMargin"].map(|name| shown(doc, path, &CellAddr::direct(name)));
            assert_eq!(placed, ["0.0000", "0.2500"], "the words of the group at {path:?}");
        }
    }
}

/// Two lines in two scripts, on a style sheet that states a language: the reader takes the language of a line from the script of its letters, and so may number a look for each. The shape has the one row
/// its text has in the drawing, and both lines keep its size.
#[test]
fn a_line_in_another_script_keeps_the_formatting_of_the_first() {
    let sheets = styles().replace(r#"<Cell N="Font" V="Courier New"/>"#, r#"<Cell N="Font" V="Courier New"/><Cell N="LangID" V="en-US"/>"#);
    let lines = |id: u32, y: f64, words: &str| on(1, &rect(id, 2.0, y)).replace("<Text>hello</Text>", &format!("<Text>{words}</Text>"));
    let shapes = [lines(1, 9.0, "made\n\u{5c71}\u{5ddd}"), lines(2, 7.0, "\u{5e9}\u{5dc}\nmade\n\u{5c71}"), lines(3, 5.0, "made \u{5c71}")];
    let trip = Trip::of(&VsdxBuilder::new().styles(&sheets).page(page("", &shapes.concat())).build());
    let small = ["Courier New", "#0000ff", "1.0000", "0.1111", "2.0000", "2.0000"];
    keeps(&trip, &[(&[0], small), (&[1], small), (&[2], small)]);
    let after = trip.after();
    for (was, now) in trip.before.pages.get(0).unwrap().shapes.iter().zip(after.pages.get(0).unwrap().shapes.iter()) {
        assert_eq!(was.text.as_ref().unwrap().parts, now.text.as_ref().unwrap().parts, "shape {}", was.id);
    }
    trip.same();
}

/// The check finds a mark that names a row the file does not hold.
#[test]
fn a_mark_that_names_no_row_is_found_by_the_check() {
    let trip = Trip::of(&VsdxBuilder::new().styles(&styles()).page(page("", &on(1, &rect(1, 2.0, 9.0)))).build());
    let mut file = trip.after();
    let page = Arc::make_mut(file.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let found =
        |file: &Document| diacraft_engine::check::explain(&trip.before, file).iter().any(|line| line.contains("names the row 1 of Character"));
    Arc::make_mut(shape.text.as_mut().unwrap()).parts.insert(0, TextPart::Cp(1));
    assert!(found(&file));
    assert!(!found(&trip.after()));
}
