//! The build number a drawing written as a new file has.

use std::sync::Arc;

use diacraft_doc::{CustomProp, Document, Format, RawAttrs, RawElement, VsdxHeld};
use diacraft_opc::{Limits, Package};
use diacraft_vsdx::{WriteOptions, write_with};

/// The names of the custom properties in the file a drawing is first written as.
fn listed(doc: &Document) -> Vec<String> {
    let bytes = write_with(doc, None, &WriteOptions::default()).unwrap().bytes;
    let package = Package::read(&bytes, &Limits::default()).unwrap();
    let root = diacraft_container::xml::parse(package.part("/docProps/custom.xml").unwrap()).unwrap();
    root.elements().filter_map(|p| p.attr("name").map(str::to_owned)).collect()
}

/// A drawing of no file whose window settings were set, as a drawing made in the app has them.
#[test]
fn a_new_drawing_with_window_settings_and_a_custom_property_of_a_persons_has_a_build_number_too() {
    let mut doc = Document::new_blank();
    let windows = RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: Vec::new() };
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::new(windows)), ..VsdxHeld::default() }));
    let bare = listed(&doc);
    assert!(bare.iter().any(|name| name == "BuildNumberEdited"), "a new drawing with no property of its own: {bare:?}");
    Arc::make_mut(&mut doc.props).custom.push(CustomProp {
        format: Format::Vsdx,
        name: Arc::from("Project"),
        value_type: Arc::from("vt:lpwstr"),
        value: Arc::from("Road"),
        raw: RawAttrs::new(),
    });
    let names = listed(&doc);
    assert!(names.iter().any(|name| name == "Project"), "{names:?}");
    assert!(names.iter().any(|name| name == "BuildNumberEdited"), "the file has no build number: {names:?}");
}
