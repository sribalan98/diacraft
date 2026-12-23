//! The cases of a new connector that cannot be written or that carries tier 2 data.

use std::sync::Arc;

use diacraft_doc::{CellName, Row, Section, Shape};
use diacraft_odg::{WriteError, Written};

use super::{PAGE_HEIGHT_CM, cell, connector, push_shape, text_of};
use crate::write::plan::write_core::{Open, open_bytes, part, real};

pub(super) fn attempt(base: &Open, id: u32, mutate: &dyn Fn(&mut Shape)) -> Result<Written, WriteError> {
    let mut doc = base.doc.clone();
    let mut shape = connector(id, (10.0, PAGE_HEIGHT_CM - 4.0, 5.0, PAGE_HEIGHT_CM - 4.25));
    mutate(&mut shape);
    push_shape(&mut doc, shape);
    real(&doc, &base.bytes, &base.index)
}

pub(super) fn refused(base: &Open, id: u32, mutate: &dyn Fn(&mut Shape), words: &str) {
    match attempt(base, id, mutate) {
        Err(WriteError::Unsupported(what)) => assert!(what.contains(words), "{what}"),
        other => panic!("expected a refusal of {words}: {other:?}"),
    }
}

fn carried(base: &Open, id: u32, mutate: &dyn Fn(&mut Shape), check: &dyn Fn(&Shape)) {
    let saved = attempt(base, id, mutate).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(part(&saved.bytes, "content.xml").contains(" diacraft:version=\"1\""));
    let back = open_bytes(saved.bytes);
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().clone();
    check(&read);
}

/// A connector that holds a shape of its own is a group of the file, and the save says that its ends are DiaCraft's data.
pub(super) fn a_connector_that_holds_a_shape_is_a_group_and_told(base: &Open, id: u32) {
    let saved = attempt(base, id, &|s| s.children.push(Arc::new(Shape::new(99)))).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(saved.notes.contains(&diacraft_odg::SaveNote::LineGroups { page: 0, groups: 1, glued: 0 }), "{:?}", saved.notes);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains("<draw:g ") && !content.contains("<draw:connector "), "{content}");
}

/// A layer, a master, a text and other sections are carried, and read back.
pub(super) fn a_layer_and_a_master_of_a_new_connector_are_carried(base: &Open, id: u32) {
    carried(
        base,
        id,
        &|s| {
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("LayerMember"), cell(None, 0.0, None));
        },
        &|r| assert!(r.sheet.cell("LayerMember").is_some()),
    );
    carried(base, id, &|s| s.master = Some(1), &|r| assert_eq!(r.master, Some(1)));
}

/// A text is the file's own (`text:p` in the `draw:connector`), so it needs no DiaCraft attribute and is read back all the same.
pub(super) fn a_text_and_other_sections_of_a_new_connector_are_carried(base: &Open, id: u32) {
    let words = |s: &mut Shape| {
        s.text = Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from("x"))], ..Default::default() }))
    };
    let saved = attempt(base, id, &words).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(part(&saved.bytes, "content.xml").contains("<text:p>x</text:p>"));
    let back = open_bytes(saved.bytes);
    assert_eq!(back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().text.as_ref().map(|t| t.parts.len()), Some(1));
    carried(
        base,
        id,
        &|s| {
            Arc::make_mut(&mut s.sheet).sections.push(Arc::new(Section::new("Control", None)));
        },
        &|r| assert!(r.sheet.section(&diacraft_doc::SectionKey::new("Control", None)).is_some()),
    );
    carried(
        base,
        id,
        &|s| {
            let mut other = Row { name: Some(Arc::from("Other")), ..Row::default() };
            other.cells.insert(CellName::new("Value"), cell(None, 1.0, None));
            let sheet = Arc::make_mut(&mut s.sheet);
            let user = sheet.sections.iter_mut().find(|x| x.name.as_str() == "User").unwrap();
            Arc::make_mut(user).rows.push(Arc::new(other));
        },
        &|r| {
            let user = r.sheet.section(&diacraft_doc::SectionKey::new("User", None)).unwrap();
            assert!(user.rows.iter().any(|row| row.name.as_deref() == Some("Other")));
        },
    );
}

/// A route kind the standard's three types cannot say (it was refused, "a new connector of a route kind the writer does not write") is written as the default type, and
/// the cells that say it are carried and read back; so is a shape with one of the two route cells (a connector: a line has neither), the other being gone.
pub(super) fn a_route_kind_of_a_new_connector_is_written_as_the_default_type(base: &Open, id: u32) {
    carried(
        base,
        id,
        &|s| {
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("ShapeRouteStyle"), cell(None, 3.0, None));
        },
        &|r| {
            let number = |name: &str| r.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
            assert_eq!((number("ShapeRouteStyle"), number("ConLineRouteExt")), (Some(3.0), Some(1.0)));
        },
    );
    for gone in ["ShapeRouteStyle", "ConLineRouteExt"] {
        carried(
            base,
            id,
            &|s| {
                Arc::make_mut(&mut s.sheet).cells.remove(gone);
            },
            &|r| {
                assert!(r.sheet.cell(gone).is_none(), "{gone} is gone, as the drawing had it");
                let other = if gone == "ShapeRouteStyle" { "ConLineRouteExt" } else { "ShapeRouteStyle" };
                assert!(r.sheet.cell(other).is_some(), "{other} stays");
            },
        );
    }
}

/// Links that are 0 are no links; and the routes that are lines and curves are written as the type they are.
pub(super) fn zero_links_and_lines_and_curves_of_a_new_connector_are_written_as_their_types(base: &Open, id: u32) {
    let saved = attempt(base, id, &|s| {
        let links = &mut Arc::make_mut(&mut s.sheet).links;
        (links.line, links.fill, links.text) = (Some(0), Some(0), Some(0));
    })
    .unwrap();
    assert!(text_of(&part(&saved.bytes, "content.xml"), "connector").contains("<draw:connector "));
    for (route, ext, written) in [(2.0, 1.0, "line"), (1.0, 2.0, "curve")] {
        let saved = attempt(base, id, &|s| {
            let cells = &mut Arc::make_mut(&mut s.sheet).cells;
            cells.insert(CellName::new("ShapeRouteStyle"), cell(None, route, None));
            cells.insert(CellName::new("ConLineRouteExt"), cell(None, ext, None));
        })
        .unwrap();
        let connector = text_of(&part(&saved.bytes, "content.xml"), "connector");
        assert!(connector.contains(&format!(" draw:type=\"{written}\"")), "{connector}");
    }
}
