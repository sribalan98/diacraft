//! A picture that a shape takes from its master, saved in the formats of other editors (M-OUT-SHAPE): it is a picture there, as it is on the page.

use std::sync::Arc;

use diacraft_doc::ForeignData;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::io::across::across::png as grey_png;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, save};
use crate::support::opened::Opened;
use crate::{blank_session, run};

/// Inserts a picture of one grey, `shade`, at (`x`, 8), and gives its `ID`.
fn inserted(s: &mut Session, dir: &Dir, shade: u8, x: f64) -> u32 {
    let file = dir.path(&format!("grey-{shade}.png"));
    std::fs::write(&file, grey_png(shade)).expect("the picture is written");
    id_of(&run(s, "insert.picture", json!({"path": file, "x": x, "y": 8.0, "width": 1.0, "height": 1.0})))
}

/// Makes a master `Disc` of the shape `id` and drops it at (6, 8); gives the `ID` of the dropped shape.
fn dropped_from_a_master_of(s: &mut Session, id: u32) -> u32 {
    run(s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [id], "name": "Disc"}));
    id_of(&run(s, "shape.drop", json!({"page": 1, "stencil": "document", "master": "Disc", "x": 6.0, "y": 8.0})))
}

/// The file that `file.save_as` writes for the drawing of `s` under `name`.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    std::fs::read(path).expect("the file is there")
}

/// How many shapes of page 1 of the opened file `bytes`, of the name `name`, hold a picture, the members of its groups among them.
fn pictures_in(name: &str, bytes: &[u8]) -> usize {
    let opened = Opened::file(name, bytes);
    let shapes = &opened.doc().pages.get(0).expect("a page").shapes;
    shapes.walk().filter(|(shape, _)| shape.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some())).count()
}

/// The `image` elements of an `.excalidraw` file and how many files hold their pictures.
fn images_of(bytes: &[u8]) -> (usize, usize) {
    let file: Json = serde_json::from_slice(bytes).expect("JSON");
    let images = file["elements"].as_array().expect("elements").iter().filter(|element| element["type"] == "image").count();
    (images, file["files"].as_object().map_or(0, serde_json::Map::len))
}

#[test]
fn a_picture_taken_from_a_master_is_saved_with_the_drawing() {
    let dir = Dir::new();
    let mut s = blank_session();
    let original = inserted(&mut s, &dir, 0x40, 3.0);
    let copy = dropped_from_a_master_of(&mut s, original);
    assert!(
        doc(&s).pages.get(0).expect("a page").shapes.iter().any(|shape| shape.id == copy && shape.foreign.is_none()),
        "the picture is the master's"
    );

    let drawio = saved(&mut s, &dir, "pictures.drawio");
    let text = String::from_utf8_lossy(&drawio);
    assert_eq!(text.matches("shape=image;").count(), 2, "{text}");
    assert_eq!(pictures_in("pictures.drawio", &drawio), 2);

    let excalidraw = saved(&mut s, &dir, "pictures.excalidraw");
    assert_eq!(images_of(&excalidraw), (2, 1), "two images of one picture");
    assert_eq!(pictures_in("pictures.excalidraw", &excalidraw), 2);
}

#[test]
fn a_picture_inside_a_group_of_a_master_is_saved_with_the_drawing() {
    let dir = Dir::new();
    let mut s = blank_session();
    let picture = inserted(&mut s, &dir, 0x40, 3.0);
    let beside = inserted(&mut s, &dir, 0xC0, 4.5);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [picture, beside]})));
    dropped_from_a_master_of(&mut s, group);

    let drawio = saved(&mut s, &dir, "group.drawio");
    let text = String::from_utf8_lossy(&drawio);
    assert_eq!(text.matches("shape=image;").count(), 4, "{text}");
    let excalidraw = saved(&mut s, &dir, "group.excalidraw");
    assert_eq!(images_of(&excalidraw), (4, 2));
}

#[test]
fn a_picture_of_a_shapes_own_is_saved_and_not_its_masters() {
    let dir = Dir::new();
    let mut s = blank_session();
    let original = inserted(&mut s, &dir, 0x40, 3.0);
    let copy = dropped_from_a_master_of(&mut s, original);
    let other = inserted(&mut s, &dir, 0xC0, 4.5);
    let mut drawing = doc(&s).clone();
    let page = Arc::make_mut(drawing.pages.get_mut(0).expect("a page"));
    let own: Arc<ForeignData> = page.shapes.iter().find(|shape| shape.id == other).and_then(|shape| shape.foreign.clone()).expect("a picture");
    let at = page.shapes.iter().position(|shape| shape.id == copy).expect("the dropped shape");
    Arc::make_mut(page.shapes.get_mut(at).expect("the dropped shape")).foreign = Some(own);

    let (xml, _) = save(&drawing);
    let image = |id: u32| key_of(&xml, &format!("s{id}"), "image").expect("a picture");
    assert_eq!(image(copy), image(other), "its own picture");
    assert_ne!(image(copy), image(original), "not its master's");
}

#[test]
fn a_copy_as_a_diagram_holds_the_picture_a_shape_takes_from_its_master() {
    let dir = Dir::new();
    let mut s = blank_session();
    let original = inserted(&mut s, &dir, 0x40, 3.0);
    let copy = dropped_from_a_master_of(&mut s, original);
    let copied = run(&mut s, "edit.copy_drawio", json!({"ids": [copy]}));
    let xml = copied["xml"].as_str().expect("the model");
    assert!(xml.contains("shape=image;"), "{xml}");
}
