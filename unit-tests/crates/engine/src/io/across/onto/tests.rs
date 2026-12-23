use std::sync::Arc;

use diacraft_doc::{CellName, ForeignData, Media, Page, Passthrough, Placed, RawNode, ShapeList};
use serde_json::{Value as Json, json};

use super::*;

/// A picture frame an `.odg` held, with the four cells of the box missing, and a node among its cells after each of the counts `afters`.
fn frame(afters: &[u32]) -> Shape {
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Foreign;
    shape.ext.make_mut().odf.style_name = Some(Arc::from("gr1"));
    shape.foreign = Some(Arc::new(ForeignData {
        picture: Some(Arc::new(Media { part: Arc::from("Pictures/a.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"png"[..]) })),
        ..ForeignData::default()
    }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, text) in [("Height", "1"), ("PinX", "2"), ("PinY", "2"), ("Width", "3")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
    }
    shape.passthrough = Passthrough::from_nodes(
        afters.iter().map(|after| Placed { after: *after, node: RawNode::Comment(Arc::from(format!("after {after}"))) }).collect(),
    );
    shape
}

/// The four cells of the picture's box go in as the writers of the model put a cell in, so a node among the cells of the frame stays after the cell it followed (the four
/// are written after the frame's own cells, and a node that followed the last of those trails them).
#[test]
fn the_cells_of_a_pictures_box_go_in_ahead_of_the_nodes_that_followed_the_cell_before_them() {
    let boxed = boxed(&frame(&[0, 1, 2, 4])).expect("a frame with a picture and no box is given one");
    let names: Vec<&str> = boxed.sheet.cells.keys().map(CellName::as_str).collect();
    assert_eq!(names, ["Height", "ImgHeight", "ImgOffsetX", "ImgOffsetY", "ImgWidth", "PinX", "PinY", "Width"]);
    let places: Vec<u32> = boxed.passthrough.iter().map(|placed| placed.after).collect();
    assert_eq!(places, [0, 1, 2, 8]);
    // A frame that holds the box already is left as it is.
    assert!(super::boxed(&boxed).is_none());
}

/// The picture of a master, as a shape of the page or as a member of a group, takes the box its master says: it is given no cells that would stop the master's.
#[test]
fn a_picture_that_a_master_gives_keeps_the_box_of_its_master() {
    for (master, member) in [(Some(1), None), (None, Some(6))] {
        let mut shape = frame(&[]);
        (shape.master, shape.master_shape) = (master, member);
        assert!(boxed(&shape).is_none(), "{master:?} {member:?}");
    }
}

/// Two shapes of one `ID` on a page, as a VSDX file may hold them: the connector of DiaCraft's is given the cells that make it routable, and the box beside it is given none.
#[test]
fn of_two_shapes_with_one_id_only_the_connector_is_made_routable() {
    let mut session = crate::Session::new();
    let mut run = |command: &str, params: Json| session.execute(command, &params).unwrap();
    run("file.new", json!({}));
    run("connector.add", json!({ "from": { "x": 1.0, "y": 1.0 }, "to": { "x": 3.0, "y": 2.0 } }));
    run("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[4.0, 1.0], [6.0, 2.0]] }));
    let mut doc = session.document().unwrap().clone();
    let mut page = Page::clone(doc.pages.get(0).unwrap());
    let both = page.shapes.iter().map(|shape| {
        let mut own = Shape::clone(shape);
        own.id = 1;
        Arc::make_mut(&mut own.sheet).remove_cell(&CellAddr::direct("ObjType"));
        Arc::new(own)
    });
    page.shapes = ShapeList::from_vec(both.collect());
    let _ = doc.pages.set(0, Arc::new(page));

    let given = given(&doc, Format::Vsdx, Options::default()).unwrap();
    let shapes = &given.doc.as_ref().unwrap().pages.get(0).unwrap().shapes;
    let told: Vec<(bool, bool)> = shapes.iter().map(|s| (s.sheet.cell("BeginX").is_some(), s.sheet.cell("ObjType").is_some())).collect();
    assert_eq!((given.routable, told), (1, vec![(true, true), (false, false)]));
}
