use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Passthrough, Placed, RawAttrs, RawElement, RawNode, Row, Section, Shape, ShapeList, Sheet, Value};

use super::super::{master_row_el, page_row_el, shape_el, shapes_el, style_el, tally};
use super::PartRoom;
use crate::limits::Limits;
use crate::write::WriteError;
use diacraft_opc::xml::Node;

/// A shape of `rows` rows of a path.
fn shape_of(rows: usize) -> Shape {
    let mut section = Section::new("Geometry", Some(0));
    for r in 0..rows {
        let mut row = Row { ix: Some(u32::try_from(r + 1).unwrap()), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    let mut shape = Shape::new(1);
    shape.sheet = Arc::new(sheet);
    shape
}

#[test]
fn a_shape_is_made_while_the_part_has_room_and_the_shape_that_passes_the_items_of_a_part_is_refused_in_words() {
    let limits = Limits::default();
    let one = shape_of(100);
    let (items, _) = tally(&[Node::El(shape_el(&one, 0).expect("no part is being made: nothing is counted"))]);
    // A part that has room for exactly one such shape (and the element of the list): the first is made, the second is refused, and not made.
    let _room = PartRoom::enter(limits.opc.xml.max_nodes - items - 1, 0);
    let list = ShapeList::from_vec(vec![Arc::new(shape_of(100))]);
    assert!(shapes_el(&list, 0).is_ok(), "a part with room for one");
    let two = ShapeList::from_vec((0..2).map(|_| Arc::new(shape_of(100))).collect());
    let refused = shapes_el(&two, 0).expect_err("the second shape passes the items of the part");
    assert!(matches!(refused, WriteError::Limit(what) if what.contains("items in one page or master part")), "{refused}");
    assert_eq!(refused.class(), "write_limit");
}

#[test]
fn the_bytes_of_a_part_are_held_to_what_a_read_takes_and_a_part_made_inside_another_leaves_the_room_of_the_first_as_it_was() {
    let limits = Limits::default();
    let outer = PartRoom::enter(0, limits.max_xml_bytes - 10);
    assert!(matches!(shape_el(&shape_of(10), 0), Err(WriteError::Limit(what)) if what.contains("bytes in one page or master part")));
    {
        // Another part, with all of its room: it makes the shape, and when it ends the first part's room is back.
        let _inner = PartRoom::enter(0, 0);
        assert!(shape_el(&shape_of(10), 0).is_ok());
    }
    assert!(shape_el(&shape_of(10), 0).is_err(), "the room of the part that is being made is the first's again");
    drop(outer);
    assert!(shape_el(&shape_of(10), 0).is_ok(), "no part is being made: nothing is counted");
}

/// Kept content: a tree of `children` unknown elements of two attributes each (3 items each), as a file's unknown XML is kept.
fn kept(children: usize) -> Passthrough {
    let leaf = |i: usize| {
        RawNode::Element(RawElement {
            name: Arc::from("x:c"),
            attrs: RawAttrs::from_pairs([("a", "1"), ("b", format!("{i}").as_str())]),
            children: Vec::new(),
        })
    };
    let tree = RawNode::Element(RawElement {
        name: Arc::from("x:k"),
        attrs: RawAttrs::from_pairs([("xmlns:x", "urn:kept")]),
        children: (0..children).map(leaf).collect(),
    });
    Passthrough::from_nodes(vec![Placed { after: 0, node: tree }])
}

#[test]
fn the_kept_content_of_a_shape_is_charged_before_it_is_made_and_a_part_with_room_for_one_is_refused_at_the_second() {
    let limits = Limits::default();
    let mut shape = Shape::new(1);
    shape.passthrough = kept(20_000);
    // What the kept tree is: 1 + 1 attribute, and 20,000 children of 3 items. A part that has room for one shape of it and a little more takes one, and refuses the second.
    let _room = PartRoom::enter(limits.opc.xml.max_nodes - 60_050, 0);
    let one = ShapeList::from_vec(vec![Arc::new(shape.clone())]);
    assert!(shapes_el(&one, 0).is_ok(), "a part with room for one");
    let two = ShapeList::from_vec((0..2).map(|_| Arc::new(shape.clone())).collect());
    let refused = shapes_el(&two, 0).expect_err("the kept content of the second shape passes the items of the part");
    assert!(matches!(refused, WriteError::Limit(what) if what.contains("items in one page or master part")), "{refused}");
    // The same for what a shape keeps on its sheet, and for the rows of the pages and masters indexes, a style and a picture.
    let mut on_sheet = Shape::new(2);
    Arc::make_mut(&mut on_sheet.sheet).passthrough = kept(40_000);
    assert!(shape_el(&on_sheet, 0).is_err(), "kept content of the sheet of a shape");
}

#[test]
fn the_kept_content_of_a_page_row_a_master_row_a_style_and_a_picture_is_charged_too() {
    let limits = Limits::default();
    let _room = PartRoom::enter(limits.opc.xml.max_nodes - 100, 0);
    let mut page = diacraft_doc::Page::new(1, "P");
    page.passthrough = kept(1_000);
    assert!(matches!(page_row_el(&page, None), Err(WriteError::Limit(_))), "a page row");
    let master = diacraft_doc::Master { passthrough: kept(1_000), ..diacraft_doc::Master::default() };
    assert!(matches!(master_row_el(&master, None), Err(WriteError::Limit(_))), "a master row");
    let style = diacraft_doc::Style { passthrough: kept(1_000), ..diacraft_doc::Style::default() };
    assert!(matches!(style_el(&style), Err(WriteError::Limit(_))), "a style");
    let mut picture = Shape::new(3);
    picture.foreign = Some(Arc::new(diacraft_doc::ForeignData { passthrough: kept(1_000), ..diacraft_doc::ForeignData::default() }));
    assert!(matches!(shape_el(&picture, 0), Err(WriteError::Limit(_))), "the picture of a shape");
}

#[test]
fn a_shape_with_kept_content_is_made_the_same_when_a_part_is_being_made_and_when_none_is() {
    let mut shape = shape_of(3);
    shape.passthrough = kept(5);
    let free = shape_el(&shape, 0).expect("no part is being made");
    let _room = PartRoom::enter(0, 0);
    assert_eq!(shape_el(&shape, 0).expect("room enough"), free, "what the writer makes does not depend on the room it is held to");
}

#[test]
fn what_a_group_of_shapes_costs_is_counted_once_for_each_shape_and_not_again_for_each_level() {
    let mut group = Shape::new(1);
    let mut members = Vec::new();
    for _ in 0..50 {
        members.push(Arc::new(shape_of(2)));
    }
    group.children = ShapeList::from_vec(members);
    let made = shape_el(&group, 0).expect("no part");
    let (whole, _) = tally(&[Node::El(made)]);
    // A part with room for exactly what the group is made of takes it, and one item less does not.
    let limits = Limits::default();
    let room = limits.opc.xml.max_nodes;
    let own = {
        let _room = PartRoom::enter(room - whole - 8, 0);
        shape_el(&group, 0).is_ok()
    };
    assert!(own, "the group's own items and its members', counted once each, are within a room of the whole and a few over");
    let none = {
        let _room = PartRoom::enter(room - whole / 2, 0);
        shape_el(&group, 0).is_err()
    };
    assert!(none, "half of what the group is made of is not room for it");
}
