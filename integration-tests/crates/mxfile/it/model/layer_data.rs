//! The data of a layer's wrapper: every attribute but the layer's `id` and `label` is a row of the page's
//! Shape Data, named `drawio_layer_…` and labelled `<layer>: <attribute>`, so that the layer it belongs to is in the row.

use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{only, read_xml, warning};
use crate::model::text_vectors::{named_rows, text};

/// A page `P` of US Letter with `cells` behind the root cell, which is the plain `<mxCell id="0"/>` unless `root` is another.
fn page_of(root: &str, cells: &str) -> Read {
    let root = if root.is_empty() { r#"<mxCell id="0"/>"# } else { root };
    read_xml(&format!(
        r#"<mxfile><diagram id="p" name="P"><mxGraphModel pageWidth="850" pageHeight="1100"><root>{root}{cells}</root></mxGraphModel></diagram></mxfile>"#
    ))
}

/// A layer cell in a wrapper with `attrs`, or a plain one for no attributes and no label.
fn layer(id: &str, attrs: &str) -> String {
    format!(r#"<UserObject {attrs} id="{id}"><mxCell parent="0"/></UserObject>"#)
}

fn box_on(layer: &str, id: &str, attrs: &str) -> String {
    format!(
        r#"<UserObject {attrs} id="{id}"><mxCell vertex="1" parent="{layer}"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></UserObject>"#
    )
}

/// The page sheet's Shape Data as `(row, label, value)`, in order.
fn rows(read: &Read) -> Vec<(String, String, String)> {
    let page = read.doc.pages.get(0).expect("a page");
    named_rows(&page.sheet, "Property")
        .into_iter()
        .map(|(name, cells)| {
            let cell = |of: &str| cells.get(of).map(|c| c.text.clone()).unwrap_or_default();
            (name, cell("Label"), cell("Value"))
        })
        .collect()
}

fn layer_names(read: &Read) -> Vec<String> {
    let page = read.doc.pages.get(0).expect("a page");
    page.sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Layer")
        .flat_map(|section| &section.rows)
        .map(|row| row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default())
        .collect()
}

fn row(name: &str, label: &str, value: &str) -> (String, String, String) {
    (name.to_owned(), label.to_owned(), value.to_owned())
}

/// The page: two layers, the second a wrapper with data, and on it a shape that asks for `Owner` by a placeholder.
fn v73() -> Read {
    let cells = [
        r#"<mxCell id="1" parent="0"/>"#.to_owned(),
        layer("L2", r#"label="Notes" Owner="Ann" tags="draft" link="https://example.com""#),
        box_on("L2", "S1", r#"label="By %Owner%" placeholders="1""#),
    ]
    .concat();
    page_of("", &cells)
}

#[test]
fn v73_a_layer_wrappers_data_and_tags_are_page_rows_tagged_with_the_layers_name() {
    let read = v73();
    assert_eq!(layer_names(&read), ["Layer 1", "Notes"]);
    assert_eq!(
        rows(&read),
        [
            row("drawio_layer_Owner", "Notes: Owner", "Ann"),
            row("drawio_layer_link", "Notes: link", "https://example.com"),
            row("drawio_layer_tags", "Notes: tags", "draft"),
        ]
    );
    assert_eq!(text(&only(&read)), "By Ann", "the placeholder is still looked up in the layer, as fixed text");
    for class in ["drawio_link_dropped", "drawio_page_data_dropped"] {
        assert_eq!(warning(&read, class), (0, Vec::new()), "nothing is lost");
    }
}

#[test]
fn two_layers_with_one_property_name_keep_both_values_and_leave_the_pages_own_row_alone() {
    let cells = [layer("1", r#"label="Base" Owner="Bo""#), layer("L2", r#"label="Notes" Owner="Ann""#)].concat();
    let read = page_of(r#"<UserObject label="" Owner="Root" id="0"><mxCell/></UserObject>"#, &cells);
    assert_eq!(
        rows(&read),
        [row("Owner", "Owner", "Root"), row("drawio_layer_Owner", "Base: Owner", "Bo"), row("drawio_layer_Owner_2", "Notes: Owner", "Ann"),]
    );
}

#[test]
fn a_tooltip_a_window_target_and_placeholders_are_rows_too() {
    let cells = [
        r#"<mxCell id="1" parent="0"/>"#.to_owned(),
        layer("L2", r#"label="Notes" tooltip="Tip" link="mailto:a@example.com" linkTarget="_blank" placeholders="1""#),
    ]
    .concat();
    let read = page_of("", &cells);
    assert_eq!(
        rows(&read),
        [
            row("drawio_layer_tooltip", "Notes: tooltip", "Tip"),
            row("drawio_layer_link", "Notes: link", "mailto:a@example.com"),
            row("drawio_layer_linkTarget", "Notes: linkTarget", "_blank"),
            row("drawio_layer_placeholders", "Notes: placeholders", "1"),
        ]
    );
}

#[test]
fn a_layers_link_that_is_no_web_address_is_dropped_and_said_so_and_takes_its_window_target_with_it() {
    let cells =
        [r#"<mxCell id="1" parent="0"/>"#.to_owned(), layer("L2", r#"label="Notes" link="javascript:alert(1)" linkTarget="_blank""#)].concat();
    let read = page_of("", &cells);
    assert!(rows(&read).is_empty(), "{:?}", rows(&read));
    assert_eq!(warning(&read, "drawio_link_dropped").0, 1);
}

#[test]
fn a_page_of_one_layer_that_holds_data_has_that_layers_row_and_its_rows() {
    let read = page_of("", &[layer("1", r#"label="Only" Owner="Ann""#), box_on("1", "S1", r#"label="A""#)].concat());
    assert_eq!(layer_names(&read), ["Only"]);
    assert_eq!(rows(&read), [row("drawio_layer_Owner", "Only: Owner", "Ann")]);
    let shape = only(&read);
    let member = shape.sheet.cells.get("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(member.as_deref(), Some("0"), "the shape names the layer's row");
}

#[test]
fn layers_that_hold_no_data_give_no_rows_and_one_alone_gives_no_layer_table() {
    let one = page_of("", &[layer("1", r#"label="Only""#), box_on("1", "S1", r#"label="A""#)].concat());
    assert!(layer_names(&one).is_empty() && rows(&one).is_empty());
    let two = page_of("", &[r#"<mxCell id="1" parent="0"/>"#.to_owned(), layer("L2", r#"label="Notes""#)].concat());
    assert_eq!(layer_names(&two), ["Layer 1", "Notes"]);
    assert!(rows(&two).is_empty(), "{:?}", rows(&two));
}

#[test]
fn a_layer_whose_name_was_taken_is_tagged_with_the_name_it_got() {
    let cells = [layer("1", r#"label="Notes" Owner="Bo""#), layer("L2", r#"label="Notes" Owner="Ann""#)].concat();
    let read = page_of("", &cells);
    let names = layer_names(&read);
    assert_eq!(names.len(), 2);
    assert_ne!(names[0], names[1], "{names:?}");
    let labels: Vec<String> = rows(&read).into_iter().map(|(_, label, _)| label).collect();
    assert_eq!(labels, [format!("{}: Owner", names[0]), format!("{}: Owner", names[1])]);
}
