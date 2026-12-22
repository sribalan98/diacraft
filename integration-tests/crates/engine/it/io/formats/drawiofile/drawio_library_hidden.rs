//! A hidden shape opened from draw.io stays hidden.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, Value};
use diacraft_engine::{EngineError, OpenProblem};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{shapes, text};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, reopen, save};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// A file of one page holding `cells` on its layer.
fn page(cells: &str) -> String {
    format!(
        r#"<mxfile><diagram id="d1" name="One"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>{cells}</root></mxGraphModel></diagram></mxfile>"#
    )
}

#[test]
fn a_hidden_library_shape_stays_hidden_when_opened_and_saved_as_drawio() {
    // A draw.io library shape that DiaCraft draws as one of its masters (S-R50): the instance takes the master's outline, which is shown.
    let hidden = page(concat!(
        r#"<mxCell id="d" value="D" vertex="1" parent="1" visible="0" style="shape=mxgraph.flowchart.decision;fillColor=#00FF00;">"#,
        r#"<mxGeometry x="10" y="20" width="100" height="60" as="geometry"/></mxCell>"#,
    ));
    let (xml, _) = save(&reopen(&hidden));
    assert!(cell(&xml, "s1").contains(r#"visible="0""#), "the shape is still hidden: {xml}");
}

fn shape_named(doc: &Document, name: &str) -> Arc<Shape> {
    shapes(doc).into_iter().find(|shape| text(shape) == name).unwrap_or_else(|| panic!("no shape labelled {name}"))
}

fn number(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

fn no_show(shape: &Shape) -> bool {
    let mut sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let first = sections.next();
    first.is_some()
        && first.into_iter().chain(sections).all(|s| s.cells.get("NoShow").and_then(|c| c.value.as_ref()).and_then(Value::number) == Some(1.0))
}

fn hidden(shape: &Shape) -> bool {
    number(shape, "HideText") == Some(1.0)
}

#[test]
fn a_hidden_groups_members_open_hidden() {
    let cells = concat!(
        r#"<mxCell id="g1" value="" style="group;" vertex="1" connectable="0" parent="1"><mxGeometry x="0" y="0" width="200" height="100" as="geometry"/></mxCell>"#,
        r#"<mxCell id="A1" value="A1" style="rounded=0;fillColor=#FF0000;strokeColor=#000000;" vertex="1" parent="g1"><mxGeometry x="10" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
        r#"<mxCell id="A2" value="A2" style="rounded=0;fillColor=#FF0000;strokeColor=#000000;" vertex="1" parent="g1"><mxGeometry x="100" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
        r#"<mxCell id="g2" value="" style="group;" vertex="1" connectable="0" parent="1" visible="0"><mxGeometry x="0" y="120" width="200" height="100" as="geometry"/></mxCell>"#,
        r#"<mxCell id="B1" value="B1" style="rounded=0;fillColor=#00FF00;strokeColor=#000000;" vertex="1" parent="g2"><mxGeometry x="10" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
        r#"<mxCell id="B2" value="B2" style="rounded=0;fillColor=#00FF00;strokeColor=#000000;" vertex="1" parent="g2"><mxGeometry x="100" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
        r#"<mxCell id="g3" value="" style="group;" vertex="1" connectable="0" parent="1"><mxGeometry x="0" y="240" width="200" height="100" as="geometry"/></mxCell>"#,
        r#"<mxCell id="C1" value="C1" style="rounded=0;fillColor=#0000FF;strokeColor=#000000;" vertex="1" parent="g3"><mxGeometry x="10" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
        r#"<mxCell id="C2" value="C2" style="rounded=0;fillColor=#0000FF;strokeColor=#000000;" vertex="1" parent="g3" visible="0"><mxGeometry x="100" y="10" width="60" height="30" as="geometry"/></mxCell>"#,
    );
    let doc = reopen(&page(cells));
    for name in ["A1", "A2", "C1"] {
        let shape = shape_named(&doc, name);
        assert!(!no_show(&shape), "{name} is shown");
        assert!(!hidden(&shape), "{name} text is shown");
    }
    for name in ["B1", "B2", "C2"] {
        let shape = shape_named(&doc, name);
        assert!(no_show(&shape), "{name} is hidden");
        assert!(hidden(&shape), "{name} text is hidden");
    }
}

#[test]
fn a_hidden_groups_library_member_opens_hidden() {
    let cells = concat!(
        r#"<mxCell id="g" value="" style="group;" vertex="1" connectable="0" parent="1" visible="0"><mxGeometry x="0" y="0" width="200" height="100" as="geometry"/></mxCell>"#,
        r#"<mxCell id="d" value="D" style="shape=mxgraph.flowchart.decision;fillColor=#00FF00;" vertex="1" parent="g"><mxGeometry x="10" y="10" width="100" height="60" as="geometry"/></mxCell>"#,
    );
    let doc = reopen(&page(cells));
    let member = shapes(&doc).into_iter().find(|shape| shape.master.is_some()).expect("an instance of the master");
    assert!(no_show(&member), "the library member is hidden");
    assert!(hidden(&member), "the library member text is hidden");
}

#[test]
fn a_draw_io_library_opened_as_a_stencil_is_refused_in_words() {
    let dir = Dir::new();
    let path = dir.write("shapes.xml", br#"<mxlibrary>[{"xml":"x"}]</mxlibrary>"#);
    let mut s = blank_session();
    let before = run(&mut s, "stencil.list", json!({}));
    let (problem, words) = match s.execute("stencil.open", &json!({ "path": path })) {
        Err(EngineError::CannotOpen { problem, msg, .. }) => (problem, msg),
        other => panic!("expected a refusal to open, got {other:?}"),
    };
    assert_eq!(problem, OpenProblem::NotAPackage, "{words}");
    assert_eq!(words, "this is a library of shapes, which DiaCraft does not open: choose a .diacraft-stencil, .vssx or .vssm file");
    assert_eq!(run(&mut s, "stencil.list", json!({})), before, "a refusal adds no stencil");
    assert_eq!(check_session(&s), Ok(()));
}
