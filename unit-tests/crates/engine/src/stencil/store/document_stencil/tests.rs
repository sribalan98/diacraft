use std::sync::Arc;

use diacraft_doc::{Cell, Document, Master, Page, Shape, ShapeList, Style, Value};

use super::*;

pub(super) fn master(id: u32, name: &str) -> Master {
    Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Master::default() }
}

pub(super) fn instance(id: u32, of: u32) -> Shape {
    let mut shape = Shape::new(id);
    shape.master = Some(of);
    shape
}

/// A shape whose cell `cell` is `USE("name")`.
pub(super) fn naming(id: u32, cell: &str, name: &str) -> Shape {
    let mut shape = Shape::new(id);
    Arc::make_mut(&mut shape.sheet).cells.insert(cell.into(), Cell::with_formula(&format!("USE(\"{name}\")"), Value::from_number(254.0)));
    shape
}

pub(super) fn drawing(masters: Vec<Master>, shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    for m in masters {
        doc.add_master(m).unwrap();
    }
    let mut page = Page::new(1, "Page-1");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn no_stencil_of_the_catalogue_takes_the_document_stencils_id() {
    assert!(crate::stencil::find_stencil(ID).is_none());
    assert!(crate::stencil::bundled_rows::find(ID).is_none());
    assert!(crate::stencil::stencils().iter().all(|s| s.id != ID));
    assert!(crate::stencil::bundled_rows::rows().iter().all(|row| row.id != ID));
    // A stencil file is `file-n`, which is never this id.
    assert_ne!(crate::stencil::OpenedStencils::new().next_id(), ID);
}

#[test]
fn the_walk_counts_instances_at_every_depth_once_for_each_shape() {
    let mut group = Shape::new(10);
    group.children = ShapeList::from_vec(vec![Arc::new(instance(11, 1)), Arc::new(instance(12, 2))]);
    let doc = drawing(vec![master(1, "Box"), master(2, "Star")], vec![instance(1, 1), instance(2, 1), group]);
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1), Some(Use { shapes: 3, styles: 0, ..Use::default() }));
    assert_eq!(uses.of(2), Some(Use { shapes: 1, styles: 0, ..Use::default() }));
    assert_eq!(uses.of(3), None);
    assert!(!uses.is_cut());
}

#[test]
fn a_shape_that_names_a_master_in_two_cells_uses_it_once() {
    let mut shape = naming(1, "LinePattern", "Dash");
    Arc::make_mut(&mut shape.sheet).cells.insert("EndArrow".into(), Cell::with_formula("USE(\"Dash\")", Value::from_number(254.0)));
    let doc = drawing(vec![master(1, "Dash")], vec![shape]);
    assert_eq!(Uses::scan(&doc).of(1), Some(Use { shapes: 1, styles: 0, by_universal_name: true, ..Use::default() }));
}

#[test]
fn a_cell_names_a_master_by_its_unique_id_and_a_plain_formula_names_none() {
    let mut dash = master(1, "Dash");
    dash.unique_id = Some(Arc::from("{AAAAAAAA-0000-0000-0000-000000000001}"));
    let mut plain = Shape::new(2);
    Arc::make_mut(&mut plain.sheet).cells.insert("FillPattern".into(), Cell::with_formula("Width*2", Value::from_number(1.0)));
    let doc = drawing(vec![dash, master(2, "Other")], vec![naming(1, "FillPattern", "Dash"), plain, naming(3, "EndArrow", "Missing")]);
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1), Some(Use { shapes: 1, styles: 0, by_universal_name: true, ..Use::default() }));
    assert_eq!(uses.of(2), None);
}

#[test]
fn a_style_and_a_shape_of_a_master_are_users_too() {
    let mut doc = drawing(vec![master(1, "Dash"), master(2, "Box")], vec![]);
    let mut style = Style { id: 3, ..Style::default() };
    Arc::make_mut(&mut style.sheet).cells.insert("LinePattern".into(), Cell::with_formula("USE(\"Dash\")", Value::from_number(254.0)));
    doc.add_style(style).unwrap();
    Arc::make_mut(doc.masters.get_mut(1).unwrap()).shapes = ShapeList::from_vec(vec![Arc::new(naming(5, "EndArrow", "Dash"))]);
    assert_eq!(Uses::scan(&doc).of(1), Some(Use { shapes: 1, styles: 1, by_universal_name: true, ..Use::default() }));
}

#[test]
fn the_listing_leaves_out_hidden_masters_and_keeps_the_drawings_order() {
    let hidden = |id: u32, name: &str| {
        let mut m = master(id, name);
        m.raw = diacraft_doc::RawAttrs::from_pairs([("Hidden", "1")]);
        m
    };
    let doc = drawing(vec![master(1, "Box"), hidden(2, "Ring"), master(3, "Star")], vec![]);
    let listed = listing(&doc);
    let names: Vec<&str> = listed["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Box", "Star"]);
    assert_eq!(listed["masters_total"], 2);
    assert_eq!(listed["id"], ID);
    assert_eq!(listed["document"], true);
}

/// A call reads an instance with no name of its own as a reference to a cell does, so a rename of its master must leave the `NameU` it is read by.
#[test]
fn a_call_that_reads_an_instance_by_its_master_keeps_the_stem_of_that_master() {
    let mut reader = Shape::new(2);
    let call = Cell::with_formula("LEN(Door.1!SHAPETEXT(TheText))", Value::from_number(3.0));
    Arc::make_mut(&mut reader.sheet).cells.insert("Width".into(), call);
    let doc = drawing(vec![master(1, "Door"), master(2, "Gate")], vec![instance(1, 1), reader]);
    let uses = Uses::scan(&doc);
    assert_eq!([1, 2].map(|id| doc.master(id).map(|m| uses.is_read_by_stem(m))), [Some(true), Some(false)]);
}
