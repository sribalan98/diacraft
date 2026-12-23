//! A save into the file a save from the model wrote, of a drawing that still holds the frames of an `.odg` beside the ids of the file's relationships: the engine keeps such a drawing when the
//! file it wrote does not read as the drawing does. The engine gives the writer the drawing and the baseline without the entries that the save wrote as embeddings, so these tests do.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Format, SharedVec, Value};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use super::support::{compound, from_odg, object_shape, page_file, shown, whole};

/// `doc` without the parts of the other format that `went` names.
fn without(doc: &Document, went: &[Arc<str>]) -> Document {
    let mut out = doc.clone();
    out.parts =
        SharedVec::from_vec(doc.parts.iter().filter(|p| p.format == Format::Vsdx || !went.iter().any(|name| **name == *p.name)).cloned().collect());
    out
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), resave_unedited: true, ..WriteOptions::default() }
}

fn save_into(drawing: &Document, last: &Written) -> Written {
    let baseline = without(&last.document, &last.natively);
    let original = OriginalBytes { bytes: &last.bytes, baseline: Some(&baseline) };
    write_with(drawing, Some(&original), &options()).unwrap()
}

/// `doc` with the first shape of the first page one inch to the right.
fn moved(doc: &Document) -> Document {
    let mut out = doc.clone();
    let mut page = (**out.pages.get(0).unwrap()).clone();
    let mut shape = (**page.shapes.get(0).unwrap()).clone();
    let pin = Value::from_number(5.0).unwrap();
    shape.counted_sheet().set_cell(&CellAddr::direct("PinX"), Cell::constant(pin)).unwrap();
    page.shapes.set(0, Arc::new(shape)).unwrap();
    out.pages.set(0, Arc::new(page)).unwrap();
    out
}

#[test]
fn an_unedited_save_into_the_file_keeps_an_object_that_the_drawing_holds_as_an_odg_frame() {
    let drawing = from_odg(&page_file(&object_shape(8, 4, "rId1")));
    let first = write_with(&drawing, None, &options()).unwrap();
    assert_eq!(shown(&first.bytes), [whole("Page-1", 8)]);
    let given = without(&drawing, &first.natively);
    let second = save_into(&given, &first);
    assert!(second.bytes == first.bytes, "an unedited save wrote other bytes");
}

#[test]
fn a_save_into_the_file_after_a_move_keeps_an_object_that_the_drawing_holds_as_an_odg_frame() {
    let drawing = from_odg(&page_file(&object_shape(8, 4, "rId1")));
    let first = write_with(&drawing, None, &options()).unwrap();
    let edited = moved(&without(&drawing, &first.natively));
    let second = save_into(&edited, &first);
    assert_eq!(shown(&second.bytes), [whole("Page-1", 8)]);
    let third = save_into(&edited, &second);
    assert!(third.bytes == second.bytes, "an unedited save wrote other bytes");
    assert!(third.document.parts.iter().any(|p| *p.bytes == compound()[..]), "the baseline holds the object that the file holds");
}
