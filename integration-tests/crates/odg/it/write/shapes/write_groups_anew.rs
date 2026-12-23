//! A group of the file whose members are all new is written anew where it stood, and what of the file names it follows it: a connector of the file glued to
//! it keeps its glue.

use std::sync::Arc;

use diacraft_doc::alt_text::{DESCRIPTION_ROW, SECTION, TITLE_ROW, standard_row};
use diacraft_doc::{NewComment, Section, Shape, ShapeList, ShapeType};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part, real};
use crate::write::shapes::write_groups::{group, member, num};
use crate::write::shapes::write_groups_face::faced;
use crate::write::shapes::write_new::{connector, glue_part, push_shape};

/// The `draw:id` of the one `draw:g` of the content.
fn group_id_in(content: &str) -> String {
    let at = content.find("<draw:g ").unwrap_or_else(|| panic!("no group: {content}"));
    let tag = &content[at..at + content[at..].find('>').unwrap()];
    tag.split(" draw:id=\"").nth(1).and_then(|v| v.split('"').next()).unwrap_or_else(|| panic!("the group has no draw:id: {tag}")).to_owned()
}

/// A connector of the file glued to a group whose members are made again is glued to the group written in its place: its `draw:start-shape` names the new element, and the file read
/// again has it glued, at the same point.
#[test]
fn a_connector_of_the_file_glued_to_a_group_written_anew_keeps_its_glue() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    push_shape(&mut o.doc, group(first + 2, (10.0, 12.0, 18.0, 18.0), members));
    let flow = first + 3;
    push_shape(&mut o.doc, connector(flow, (2.0, 22.0, 10.0, 15.0)));
    glue_part(&mut o.doc, flow, true, first + 2, 3);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(saved.bytes.clone());
    let page = back.doc.pages.get(0).unwrap();
    let held = page.shapes.iter().find(|s| s.kind == ShapeType::Group).expect("the group").id;
    assert!(page.connects.iter().any(|c| c.to_sheet == held && c.to_part == Some(3)), "glued in the file: {:?}", page.connects);
    // Every member made again, with new IDs: the writer writes the group anew where it stood.
    let next = back.index.next_id(0).unwrap();
    let mut doc = back.doc.clone();
    let at = doc.pages.get(0).unwrap().shapes.iter().position(|s| s.id == held).unwrap();
    let group_shape: &mut Shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at).unwrap());
    let made: Vec<Arc<Shape>> =
        [member(next, "A", (4.0, 2.0), (2.0, 1.0)), member(next + 1, "B", (3.0, 3.0), (6.5, 4.5))].into_iter().map(Arc::new).collect();
    group_shape.edit_members(|list| *list = ShapeList::from_vec(made));
    let again = real(&doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&again.bytes, "content.xml");
    let id = group_id_in(&content);
    assert!(content.contains(&format!("draw:start-shape=\"{id}\"")), "the connector names the group written anew: {content}");
    assert_eq!(content.matches("draw:start-shape=").count(), 1, "{content}");
    let read = open_bytes(again.bytes.clone());
    let page = read.doc.pages.get(0).unwrap();
    let now = page.shapes.iter().find(|s| s.kind == ShapeType::Group).expect("the group").id;
    assert!(page.connects.iter().any(|c| c.to_sheet == now && c.to_part == Some(3)), "still glued: {:?}", page.connects);
    for name in ["PinX", "PinY", "Width", "Height"] {
        let at = page.shapes.iter().position(|s| s.id == now).unwrap();
        let (made, had) = (num(&read.doc, &[at], name), num(&back.doc, &[at], name));
        assert!((made - had).abs() < 1e-6, "the group's {name}: {made} against {had}");
    }
    assert!((num(&read.doc, &[1], "PinX") - cm(14.0)).abs() < 1e-6, "the group stayed where it was");
    let unchanged = real(&read.doc, &again.bytes, &read.index).unwrap();
    assert!(!unchanged.edited && unchanged.bytes == again.bytes, "what was read is saved as no edit");
}

/// `back`'s group written again with new members (`ID`s from `next`), and the drawing saved into the file it was read from.
fn made_again(back: &Open, held: u32) -> diacraft_odg::Written {
    let next = back.index.next_id(0).unwrap();
    let mut doc = back.doc.clone();
    let at = doc.pages.get(0).unwrap().shapes.iter().position(|s| s.id == held).unwrap();
    let group_shape: &mut Shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at).unwrap());
    let made: Vec<Arc<Shape>> =
        [member(next, "A", (4.0, 2.0), (2.0, 1.0)), member(next + 1, "B", (3.0, 3.0), (6.5, 4.5))].into_iter().map(Arc::new).collect();
    group_shape.edit_members(|list| *list = ShapeList::from_vec(made));
    real(&doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// A comment of the file on a group written anew stays on the group.
#[test]
fn a_comment_of_the_file_on_a_group_written_anew_stays_on_it() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let members = vec![member(first + 1, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 2, "B", (3.0, 3.0), (6.5, 4.5))];
    // A group with a name, whose entry in DiaCraft's document file keeps its `ID`, which the comment names.
    let mut held_group = group(first, (10.0, 12.0, 18.0, 18.0), members);
    held_group.name_u = Some(Arc::from("Key"));
    push_shape(&mut o.doc, held_group);
    let page = o.doc.pages.get(0).unwrap().id;
    let author = o.doc.comments.author_for("Ada", "AD").expect("an author");
    o.doc
        .comments
        .add(NewComment { parent: None, page, shape: Some(first), author, text: Arc::from("on the group"), date: Arc::from("2031-03-07T20:05:09Z") })
        .expect("a comment");
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(saved.bytes.clone());
    let held = back.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.kind == ShapeType::Group).expect("the group").id;
    assert_eq!(back.doc.comments.iter().next().and_then(|c| c.shape), Some(held), "tied in the file");
    let again = made_again(&back, held);
    let read = open_bytes(again.bytes.clone());
    let now = read.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.kind == ShapeType::Group).expect("the group").id;
    assert_eq!(read.doc.comments.iter().next().and_then(|c| c.shape), Some(now), "still on the group");
    assert_eq!(read.doc.comments.len(), 1);
}

/// A group of two members that draws a figure of its own, named `name`, with `ID`s from `first`.
fn faced_named(first: u32, name: &str) -> Shape {
    let mut shape = faced(first, None);
    shape.name = Some(Arc::from(name));
    shape.name_u = Some(Arc::from(name));
    shape
}

/// A drawing with a connector of the file (its one end free) saved and read again, with the connector's `ID`.
fn with_a_free_connector() -> (Open, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, connector(first, (2.0, 22.0, 4.0, 20.0)));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(saved.bytes.clone());
    let flow = back
        .doc
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find(|s| s.name.as_deref().is_some_and(|n| n.starts_with("Connector")))
        .expect("the connector")
        .id;
    (back, flow)
}

/// The shape of the file read again that the connector's `begin` end is glued to, by name.
fn glued_name(bytes: &[u8]) -> Option<String> {
    let read = open_bytes(bytes.to_vec());
    let page = read.doc.pages.get(0).unwrap();
    let to = page.connects.iter().find(|c| c.from_cell.as_deref() == Some("BeginX"))?.to_sheet;
    page.shapes.iter().find(|s| s.id == to).and_then(|s| s.name.as_deref().map(str::to_owned))
}

/// A connector of the file glued to a new group that draws a figure of its own, the second of two such, is glued to that one: the figures the plan numbers after the new shapes shift no shape.
#[test]
fn a_connector_of_the_file_glued_to_a_new_group_with_a_figure_is_glued_to_it_beside_others() {
    for count in [1_u32, 2] {
        let (mut o, flow) = with_a_free_connector();
        let first = o.index.next_id(0).unwrap();
        for k in 0..count {
            push_shape(&mut o.doc, faced_named(first + 3 * k, &format!("Faced{k}")));
        }
        let target = first + 3 * (count - 1) + 2;
        glue_part(&mut o.doc, flow, true, target, 3);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{count}: not saved: {e}"));
        assert_eq!(glued_name(&saved.bytes), Some(format!("Faced{}", count - 1)), "{count} new groups with a figure");
    }
}

/// A group written anew that draws a figure, beside a new group that draws one: the glued end follows the group written anew.
#[test]
fn a_connector_glued_to_a_group_written_anew_beside_a_new_group_with_a_figure_keeps_its_glue() {
    let (mut o, flow) = with_a_free_connector();
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, faced_named(first, "Kept"));
    glue_part(&mut o.doc, flow, true, first + 2, 3);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(glued_name(&saved.bytes), Some("Kept".to_owned()));
    let back = open_bytes(saved.bytes.clone());
    let held = back.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some("Kept")).expect("the group").id;
    let next = back.index.next_id(0).unwrap();
    let mut doc = back.doc.clone();
    push_shape(&mut doc, faced_named(next, "Beside"));
    let at = doc.pages.get(0).unwrap().shapes.iter().position(|s| s.id == held).unwrap();
    let group_shape: &mut Shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at).unwrap());
    let made: Vec<Arc<Shape>> =
        [member(next + 3, "A", (4.0, 2.0), (2.0, 1.0)), member(next + 4, "B", (3.0, 3.0), (6.5, 4.5))].into_iter().map(Arc::new).collect();
    group_shape.edit_members(|list| *list = ShapeList::from_vec(made));
    let again = real(&doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(glued_name(&again.bytes), Some("Kept".to_owned()), "the group written anew, not the one beside it");
}

/// A group made in the session and saved into an opened file says its title and description in its `draw:g`, before its members.
#[test]
fn a_new_group_saved_into_the_file_says_its_title_and_description() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut made = group(first + 2, (10.0, 12.0, 18.0, 18.0), members);
    let mut user = Section::new(SECTION, None);
    user.rows.push(Arc::new(standard_row(TITLE_ROW, "Yard")));
    user.rows.push(Arc::new(standard_row(DESCRIPTION_ROW, "All of it")));
    Arc::make_mut(&mut made.sheet).sections.push(Arc::new(user));
    // Its rows are data the document file keeps by the group's name.
    made.name = Some(Arc::from("Yard"));
    made.name_u = Some(Arc::from("Yard"));
    push_shape(&mut o.doc, made);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let at = content.find("<draw:g ").unwrap_or_else(|| panic!("no group: {content}"));
    let after_tag = &content[at + content[at..].find('>').unwrap() + 1..];
    assert!(after_tag.starts_with("<svg:title>Yard</svg:title><svg:desc>All of it</svg:desc>"), "{content}");
    assert_eq!((content.matches("<svg:title>").count(), content.matches("<svg:desc>").count()), (1, 1), "{content}");
    let back = open_bytes(saved.bytes.clone());
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "a second save is no edit");
}
