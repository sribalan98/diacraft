//! The name a group was given, in its entry of DiaCraft's document file (item 5): the reader gives it to the group in the place of its `draw:name`.

use diacraft_odg::{GivenName, OriginalPackage, WriteOptions, write_with};

use crate::ext::docfile_cost::file_of;
use crate::support::drawing::{Drawing, shape};

/// A group called `name` of a rectangle at `x` centimetres and of what `more` holds.
fn group(name: &str, x: u32, more: &str) -> String {
    format!(
        r#"<draw:g draw:name="{name}"><draw:rect svg:x="{x}cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p/></draw:rect>{more}</draw:g>"#
    )
}

fn entry(attrs: &str) -> String {
    format!(r#"<diacraft:group page="page1" {attrs}/>"#)
}

fn drawing(shapes: &str, entries: &str) -> Drawing {
    let mut drawing = Drawing::a4().page(shapes);
    drawing.files.push(("DiaCraft/document.xml".to_owned(), file_of(entries).as_bytes().to_vec()));
    drawing
}

fn names(shape: &diacraft_doc::Shape) -> [Option<&str>; 2] {
    [shape.name.as_deref(), shape.name_u.as_deref()]
}

#[test]
fn a_group_whose_entry_says_the_name_it_was_given_has_it_and_the_index_says_both() {
    let inner = group("Engine_5", 9, "");
    let shapes = group("Engine", 1, "") + &group("Ship", 5, &inner);
    let (doc, report) = drawing(&shapes, &entry(r#"name="Engine_5" given="Engine" id="5""#)).read();
    assert_eq!(names(shape(&doc, 0, 0)), [Some("Engine"); 2]);
    let ship = shape(&doc, 0, 1);
    assert_eq!(names(ship), [Some("Ship"); 2]);
    let inner = ship.children.iter().find(|member| !member.children.is_empty()).unwrap();
    assert_eq!((inner.id, names(inner)), (5, [Some("Engine"); 2]));
    let given: Vec<(u32, GivenName)> = report.index.page(0).unwrap().given().iter().map(|(id, names)| (*id, names.clone())).collect();
    assert_eq!(given, [(5, GivenName { drawn: "Engine_5".into(), given: "Engine".into() })]);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
}

#[test]
fn no_name_given_and_one_in_an_entry_found_by_its_place_are_not_read() {
    let shapes = group("Engine_5", 1, "") + &group("Pump", 5, "") + &group("Pump", 9, "");
    let entries = entry(r#"name="Engine_5" given="" id="7""#) + &entry(r#"name="Pump" given="Fan" nth="2" id="8""#);
    let (doc, report) = drawing(&shapes, &entries).read();
    let found: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| (shape.id, shape.name_u.as_deref().unwrap().to_owned())).collect();
    assert_eq!(found, [(7, "Engine_5".to_owned()), (2, "Pump".to_owned()), (8, "Pump".to_owned())]);
    assert!(report.index.page(0).unwrap().given().is_empty());
}

#[test]
fn a_file_whose_groups_were_given_other_names_is_saved_with_no_edit_as_it_is() {
    let shapes = group("Engine", 1, "") + &group("Engine_5", 5, "");
    let made = drawing(&shapes, &entry(r#"name="Engine_5" given="Engine""#));
    let bytes = made.bytes();
    let (doc, report) = made.read();
    let written = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default()).unwrap();
    assert!(!written.edited, "{:?}", written.notes);
    assert_eq!(written.bytes, bytes);
}
