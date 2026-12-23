//! A picture of the file that the model takes off its shape, gives another or gives first: the shape is written again as a new one where it stood.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeType};

use super::write_picture::{PNG_HEAD, named, noise, pictures_of, save, shown, three};
use crate::package::flat_write::small_png;
use crate::write::plan::write_core::{Open, open_bytes, part, shape_mut};
use crate::write::shapes::write_groups::{group, member};
use crate::write::shapes::write_new::{connector, glue, push_shape, rectangle};
use crate::write::styles::style_ids::replace_part;

const FRAME: (f64, f64, f64, f64) = (2.0, 8.0, 3.0, 2.0);

/// The shape with no picture: the outline of a box in its place.
fn take_off(shape: &mut Shape) {
    shape.kind = ShapeType::Shape;
    shape.foreign = None;
    let outline = rectangle(shape.id, "", FRAME).sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    Arc::make_mut(&mut shape.sheet).sections.extend(outline);
}

/// The shape that shows `bytes`, with no outline of its own.
fn put_on(shape: &mut Shape, bytes: &[u8]) {
    let from = super::write_picture::picture(shape.id, "", FRAME, bytes);
    shape.kind = from.kind;
    shape.foreign = from.foreign;
    Arc::make_mut(&mut shape.sheet).sections.retain(|s| s.name.as_str() != "Geometry");
}

/// A file with a picture between two boxes, and a connector that ends on it.
fn between() -> Open {
    let mut o = three();
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, super::write_picture::picture(id, "Picture.1", FRAME, &small_png()));
    push_shape(&mut o.doc, rectangle(id + 1, "Last", (12.0, 3.0, 2.0, 2.0)));
    push_shape(&mut o.doc, connector(id + 2, (12.0, 3.0, 8.0, 12.0)));
    glue(&mut o.doc, id + 2, false, id, 1);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
    open_bytes(saved.bytes)
}

fn names(doc: &Document) -> Vec<String> {
    doc.pages.get(0).unwrap().shapes.iter().map(|s| s.name_u.as_deref().unwrap_or("connector").to_owned()).collect()
}

/// Saves the model over the file and reads the file, which holds as many frames with an image as said and has the shape where it was, with its connector on it. A second save changes nothing.
fn saved(o: &Open, frames: usize) -> (Document, Vec<u8>) {
    let written = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(part(&written.bytes, "content.xml").matches("<draw:image").count(), frames);
    let back = open_bytes(written.bytes.clone());
    assert_eq!(names(&back.doc), names(&o.doc), "each shape is where it was");
    assert_eq!(back.doc.pages.get(0).unwrap().connects.len(), o.doc.pages.get(0).unwrap().connects.len(), "each end is on its shape");
    let again = save(&back.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == written.bytes, "a save with no change leaves the file");
    (back.doc, written.bytes)
}

#[test]
fn a_picture_taken_off_a_shape_of_the_file_leaves_the_shape_with_its_outline() {
    let mut o = between();
    let id = named(&o.doc, "Picture.1").id;
    take_off(shape_mut(&mut o.doc, 0, id));
    let (back, _) = saved(&o, 0);
    let shape = named(&back, "Picture.1");
    assert_eq!((shape.id, shape.kind.clone(), shape.foreign.is_none()), (id, ShapeType::Shape, true));
    assert!(back.pages.get(0).unwrap().connects.iter().any(|c| c.to_sheet == id), "the connector ends on it");
}

#[test]
fn a_shape_of_the_file_shows_the_other_picture_it_is_given_and_a_first_one() {
    let other = noise(&PNG_HEAD, 500, 7);
    let mut o = between();
    for name in ["Picture.1", "s1"] {
        let id = named(&o.doc, name).id;
        put_on(shape_mut(&mut o.doc, 0, id), &other);
    }
    let (back, bytes) = saved(&o, 2);
    for name in ["Picture.1", "s1"] {
        assert_eq!(shown(named(&back, name)).map(|(bytes, _)| bytes), Some(other.clone()), "{name}");
    }
    assert_eq!(pictures_of(&bytes).len(), 2, "the picture that is shown no more stays in the package");
}

#[test]
fn a_picture_taken_off_a_member_of_a_group_of_the_file_leaves_the_member() {
    let mut o = three();
    let first = o.index.next_id(0).unwrap();
    let mut held = super::write_picture::picture(first, "Held", (0.0, 0.0, 3.0, 2.0), &small_png());
    held.sheet = member(first, "Held", (3.0, 2.0), (1.5, 1.0)).sheet;
    Arc::make_mut(&mut held.sheet).sections.retain(|s| s.name.as_str() != "Geometry");
    push_shape(&mut o.doc, group(first + 2, (10.0, 12.0, 18.0, 18.0), vec![held, member(first + 1, "Beside", (3.0, 3.0), (6.5, 4.5))]));
    let written = save(&o.doc, &o.bytes, &o.index).unwrap();
    let mut o = open_bytes(written.bytes);
    let (last, outer) = o.doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).enumerate().next_back().unwrap();
    let inner = Arc::make_mut(shape_mut(&mut o.doc, 0, outer).children.get_mut(0).unwrap());
    assert!(shown(inner).is_some(), "the member is a picture");
    take_off(inner);
    let (back, _) = saved(&o, 0);
    let outer = back.pages.get(0).unwrap().shapes.get(last).unwrap();
    let held: Vec<_> = outer.children.iter().map(|s| (s.name_u.as_deref().unwrap_or("").to_owned(), s.kind.clone(), s.foreign.is_none())).collect();
    assert_eq!(held, [("Held".to_owned(), ShapeType::Shape, true), ("Beside".to_owned(), ShapeType::Shape, true)]);
}

/// The words another program wrote in the image are shown by DiaCraft nowhere, so the save that would take them away is refused and says so.
#[test]
fn a_picture_with_words_of_another_program_is_not_taken_off_without_a_word() {
    let o = between();
    let content = part(&o.bytes, "content.xml");
    let open = content.find("<draw:image ").unwrap();
    let end = open + content[open..].find("/>").unwrap();
    let theirs = format!("{}><text:p>their words</text:p></draw:image>{}", &content[..end], &content[end + 2..]);
    let mut o = open_bytes(replace_part(&o.bytes, "content.xml", &theirs));
    let id = named(&o.doc, "Picture.1").id;
    take_off(shape_mut(&mut o.doc, 0, id));
    let error = save(&o.doc, &o.bytes, &o.index).expect_err("their words would be lost");
    assert_eq!(error.class(), "write_unsupported", "{error}");
    assert!(error.to_string().contains("words another program wrote"), "{error}");
}
