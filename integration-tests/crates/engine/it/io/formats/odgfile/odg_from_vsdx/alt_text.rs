//! A shape that has rows of its own in its `User` section and takes its alternative text from its master is saved: the file says the text on the shape's element, and the shape read again takes it from
//! its master still.

use diacraft_doc::{Document, Owner, Resolver, ShapeRef, SheetRef, alt_text};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::{Trip, page, rect, root_style};
use crate::support::odg_build::content_of;

const TITLE: (&str, &str) = (alt_text::TITLE_ROW, "A pump");
const DESCRIPTION: (&str, &str) = (alt_text::DESCRIPTION_ROW, "It pumps water");

fn user(rows: &[(&str, &str)]) -> String {
    let rows: String =
        rows.iter().map(|(name, text)| format!(r#"<Row N="{name}"><Cell N="Value" V="{text}" U="STR"/><Cell N="Prompt" V=""/></Row>"#)).collect();
    format!(r#"<Section N="User">{rows}</Section>"#)
}

fn sheet(x: f64, y: f64, sections: &str) -> String {
    let cells: String = [("PinX", x), ("PinY", y), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)]
        .into_iter()
        .map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#))
        .collect();
    format!("{cells}{sections}")
}

/// A rectangle, and an instance (the shape 2) with the section `own` of a master with the texts `held`.
fn drawing(held: &[(&str, &str)], own: &str) -> Vec<u8> {
    let outline: String = [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 1.0), ("LineTo", 0.0, 0.0)]
        .into_iter()
        .zip(1..)
        .map(|((kind, x, y), ix)| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#))
        .collect();
    let sections = format!(r#"<Section N="Geometry" IX="0">{outline}</Section>{}"#, user(held));
    let master = format!(r#"<Shape ID="5" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}</Shape>"#, sheet(1.0, 0.5, &sections));
    let instance = format!(r#"<Shape ID="2" Type="Shape" Master="1">{}</Shape>"#, sheet(4.0, 5.0, own));
    VsdxBuilder::new()
        .styles(&root_style(""))
        .master(MasterSpec::new(1, "Pump").shapes(&master))
        .page(page("", &[rect(1, 2.0, 9.0), instance].concat()))
        .build()
}

/// The names of the rows the shape 2 holds itself, and the title and the description it shows.
fn shown(doc: &Document) -> (Vec<String>, String, String) {
    let page = doc.pages.get(0).unwrap();
    let at = page.shapes.iter().position(|shape| shape.id == 2).unwrap();
    let rows = page.shapes.get(at).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "User").flat_map(|s| s.rows.iter());
    let names = rows.filter_map(|row| row.name.as_deref().map(str::to_owned)).collect();
    let resolver = Resolver::new(doc);
    let text = alt_text::read(&resolver, &SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: vec![u32::try_from(at).unwrap()] }));
    (names, text.title.text.to_owned(), text.description.text.to_owned())
}

#[test]
fn a_shape_with_rows_of_its_own_takes_its_alternative_text_from_its_master_still() {
    let cost = ("Cost", "3");
    for (held, own, names) in [
        (vec![TITLE, DESCRIPTION], vec![cost], vec!["Cost"]),
        (vec![TITLE], vec![cost], vec!["Cost"]),
        // The shape's own title says what the master's says: it stays the shape's.
        (vec![TITLE, DESCRIPTION], vec![cost, TITLE], vec!["Cost", TITLE.0]),
    ] {
        let trip = Trip::of(&drawing(&held, &user(&own)));
        let description = held.iter().find(|(name, _)| *name == DESCRIPTION.0).map_or("", |(_, text)| text);
        assert!(content_of(&trip.bytes()).contains("<svg:title>A pump</svg:title>"), "another program shows the title");
        assert_eq!(shown(&trip.after()), (names.into_iter().map(str::to_owned).collect(), "A pump".to_owned(), description.to_owned()));
        trip.same();
    }
}

/// A title that another program changes is the shape's own, and one that DiaCraft gives the shape afterwards is written over the master's.
#[test]
fn another_title_is_the_shapes_own() {
    let trip = Trip::of(&drawing(&[TITLE, DESCRIPTION], &user(&[("Cost", "3")])));
    let content = content_of(&trip.bytes()).replacen("<svg:title>A pump</svg:title>", "<svg:title>A valve</svg:title>", 1);
    let names = vec!["Cost".to_owned(), TITLE.0.to_owned()];
    assert_eq!(shown(&trip.with_part("content.xml", content)), (names.clone(), "A valve".to_owned(), "It pumps water".to_owned()));
    let page = trip.before.pages.get(0).unwrap().id;
    for title in ["A valve", TITLE.1] {
        let after = trip.holds_after("shape.alt_text", json!({ "page": page, "id": 2, "title": title }));
        assert_eq!(shown(&after), (names.clone(), title.to_owned(), "It pumps water".to_owned()), "a title of its own, the master's words too");
    }
}
