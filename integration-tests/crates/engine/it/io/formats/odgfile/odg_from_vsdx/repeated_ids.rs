//! Two shapes of a page that have one `ID`: the second gets one of its own when the drawing is saved as an `.odg`, the save says so, and the drawing in the window goes on with the file's.

use diacraft_doc::{Document, Shape};
use serde_json::json;

use super::{Trip, cells, drawing, rect, shape, text};
use crate::run;
use crate::support::native_common::{Dir, pinned};

/// The IDs of the page's shapes, a shape before its members.
fn ids(doc: &Document) -> Vec<u32> {
    fn walk(shape: &Shape, out: &mut Vec<u32>) {
        out.push(shape.id);
        shape.children.iter().for_each(|child| walk(child, out));
    }
    let mut out = Vec::new();
    doc.pages.get(0).unwrap().shapes.iter().for_each(|shape| walk(shape, &mut out));
    out
}

/// A group 4 by 3 with the ID `id` that holds the shapes `members`.
fn group(id: u32, members: &str) -> String {
    let frame = cells(&[
        ("PinX", 3.0, ""),
        ("PinY", 7.0, ""),
        ("Width", 4.0, ""),
        ("Height", 3.0, ""),
        ("LocPinX", 2.0, "Width*0.5"),
        ("LocPinY", 1.5, "Height*0.5"),
    ]);
    shape(id, r#"Type="Group" NameU="Pair" Name="Pair""#, &format!("{frame}<Shapes>{members}</Shapes>"))
}

/// The warnings of the save about the IDs.
fn told(trip: &Trip) -> Vec<String> {
    trip.said["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).filter(|w| w.contains("repeated the ID")).collect()
}

#[test]
fn a_member_with_the_id_of_a_shape_of_the_page_gets_one_of_its_own_and_the_save_says_so() {
    for (shapes, was, now, count) in [
        ([group(9, &rect(1, 2.0, 1.0)), rect(1, 7.0, 3.0)].concat(), vec![9, 1, 1], vec![9, 1, 10], 1),
        ([rect(1, 7.0, 3.0), group(9, &rect(1, 2.0, 1.0))].concat(), vec![1, 9, 1], vec![1, 9, 10], 1),
        ([rect(4, 7.0, 3.0), rect(4, 5.0, 3.0), rect(4, 3.0, 3.0), rect(2, 1.5, 3.0)].concat(), vec![4, 4, 4, 2], vec![4, 5, 6, 2], 2),
    ] {
        let trip = Trip::of(&drawing(&shapes));
        assert_eq!(ids(&trip.before), was);
        let told = told(&trip);
        assert_eq!(told.len(), 1, "{}", trip.said);
        assert!(told[0].starts_with(&format!("{count} shape")), "{told:?}");
        let after = trip.after();
        assert_eq!(ids(&after), now);
        assert_eq!(trip.classes(), Vec::<String>::new());
        trip.saves_again();
    }
}

/// A formula and a text of the second shape stay with it, and what names the ID names the first.
#[test]
fn the_shape_that_gets_a_new_id_keeps_its_cells_and_a_drawing_with_no_repeat_is_left_as_it_is() {
    let second = rect(1, 7.0, 3.0).replace("hello", "second").replace(r#"<Cell N="Height" V="1"/>"#, r#"<Cell N="Height" V="1" F="Width*0.5"/>"#);
    let trip = Trip::of(&drawing(&[rect(1, 2.0, 3.0), second].concat()));
    let after = trip.after();
    let shape = after.pages.get(0).unwrap().shapes.get(1).unwrap().clone();
    assert_eq!((shape.id, text(&after, 2)), (2, "second".to_owned()));
    assert_eq!(shape.sheet.cell("Height").unwrap().formula.text(), Some("Width*0.5"));
    let plain = Trip::of(&drawing(&[rect(1, 2.0, 3.0), rect(2, 7.0, 3.0)].concat()));
    assert_eq!((told(&plain), ids(&plain.after())), (Vec::new(), vec![1, 2]));
    plain.same();
}

/// The session that saved goes on with the drawing of the file: the next edit and save of it are edits of the shapes with the IDs of their own.
#[test]
fn the_session_goes_on_with_the_ids_the_file_has() {
    let dir = Dir::new();
    let mut s = pinned();
    let bytes = drawing(&[rect(1, 2.0, 3.0), rect(1, 7.0, 3.0)].concat());
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &bytes) }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert_eq!(ids(s.document().unwrap()), [1, 2]);
    assert!(!s.is_dirty(), "the drawing is the file's");
    run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.25 }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!((said["edited"].clone(), said["checked"]["classes"].clone()), (json!(true), json!([])), "{said}");
}
