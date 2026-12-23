//! The glue of an end to a connector's added row is written to `.drawio` as a fixed end on the target's edge,
//! which draw.io draws where DiaCraft has it, and reads back as glue to a row added there.

use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

#[test]
fn v8_the_glue_is_written_as_a_fixed_end_on_the_targets_edge_and_read_back_as_glue_to_a_row_there() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 6.0);
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let c1 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let c2 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.02}}));
    let dir = Dir::new();
    let path = dir.path("glue.drawio");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let text = String::from_utf8(dir.read("glue.drawio")).unwrap();
    // C1's points span 2.5 in, level: the end is at a tenth of its box along it, on its line.
    assert!(text.contains("entryX=0.1"), "{text}");
    assert!(text.contains("entryY=0;") || text.contains("entryY=0\""), "{text}");
    assert!(text.contains("entryPerimeter=0"), "{text}");
    let mut back = diacraft_engine::Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let d = doc(&back);
    let page = d.pages.get(0).unwrap();
    // One end is glued by point glue to a shape that has begin and end cells: a connector.
    let glued: Vec<_> = page
        .connects
        .iter()
        .filter(|c| c.to_part.is_some_and(|p| p >= 100))
        .filter(|c| page.shapes.iter().find(|s| s.id == c.to_sheet).is_some_and(|t| t.sheet.cell("BeginX").is_some()))
        .collect();
    assert_eq!(
        glued.len(),
        1,
        "the end is glued to a row added on a connector: {:?}",
        page.connects.iter().map(|c| (c.from_sheet, c.to_sheet, c.to_part)).collect::<Vec<_>>()
    );
    let end = (num(d, glued[0].from_sheet, "EndX"), num(d, glued[0].from_sheet, "EndY"));
    // The write and the read are in pixels: a few hundredths of an inch at most.
    assert!((end.0 - 3.0).abs() < 0.03 && (end.1 - 6.0).abs() < 0.03, "{end:?}");
}
