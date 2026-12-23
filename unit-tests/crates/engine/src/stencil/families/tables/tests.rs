//! The margins, `ObjType` and `GlueType` that a dropped master holds, for a master of each family whose finisher writes them. The values
//! are those of each master's spec.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use serde_json::{Value, json};

use crate::Session;

/// A master, a cell and the value its spec states: a margin in points, else the cell's number.
const STATED: [(&str, &str, f64); 27] = [
    ("annotations.callout-curved", "GlueType", 3.0),
    ("banners.rounded-rectangle-banner-1", "TopMargin", 14.17),
    ("icon-sets.directions", "GlueType", 8.0),
    ("icon-sets.directions", "ObjType", 12.0),
    ("calendar.appointment", "TopMargin", 0.0),
    ("calendar.appointment", "LeftMargin", 4.0),
    ("gantt.task-bar", "TopMargin", 0.72),
    ("gantt.task-bar", "ObjType", 12.0),
    ("gantt.horizontal-callout", "GlueType", 3.0),
    ("timeline.block-timeline", "GlueType", 8.0),
    ("brainstorming.topic", "LeftMargin", 0.0),
    ("charting.graph-scale", "LeftMargin", 2.0),
    ("charting.graph-scale", "ObjType", 4.0),
    ("orgchart.team-frame", "ObjType", 4.0),
    ("orgchart.multiple-shapes", "ObjType", 1.0),
    ("statistical-infographic.pie-slice", "LeftMargin", 0.0),
    ("step-infographic.numbered-brick-step", "LeftMargin", 0.0),
    ("step-infographic.isometric-block", "LeftMargin", 0.0),
    ("connectors.control-transfer", "LeftMargin", 0.0),
    ("connectors.1-d-single", "LeftMargin", 0.0),
    ("callouts.side-box-callout", "GlueType", 3.0),
    ("callouts.oval-callout", "GlueType", 3.0),
    ("blocks.1d-double", "GlueType", 3.0),
    ("blocks-perspective.vanishing-point", "GlueType", 8.0),
    ("blocks-perspective.vanishing-point", "LeftMargin", 0.0),
    ("wireframe-web-containers.container", "GlueType", 8.0),
    ("ui-cursors.select", "ObjType", 8.0),
];

/// The cell of the shape that holds the words of the drop: the shape itself, or the last member of a group that types into a member.
fn held(s: &Session, id: u32, cell: &str) -> Option<f64> {
    let doc = s.document()?;
    let number = |id: u32, name: &str| {
        let at = doc.find_shape(Owner::Page(1), id)?;
        let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
        found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
    };
    if cell.ends_with("Margin") && number(id, "IsTextEditTarget") == Some(0.0) {
        let at = doc.find_shape(Owner::Page(1), id)?;
        let member = doc.shape(&at)?.children.iter().next_back()?.id;
        return number(member, cell);
    }
    number(id, cell)
}

#[test]
fn a_dropped_master_holds_the_margins_object_type_and_glue_type_its_spec_states() {
    let mut differ = Vec::new();
    for (master, cell, stated) in STATED {
        let mut s = Session::new();
        s.execute("file.new", &json!({"units": "metric"})).unwrap();
        let answer: Value =
            s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 4.0, "y": 5.0})).unwrap_or_else(|e| panic!("{master}: {e}"));
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        let want = if cell.ends_with("Margin") { stated / 72.0 } else { stated };
        let have = held(&s, id, cell);
        // A cell the shape holds nowhere reads its default, 0, for the two layout cells.
        let have = have.or_else(|| (!cell.ends_with("Margin")).then_some(0.0));
        if !have.is_some_and(|h| (h - want).abs() < 1e-6) {
            differ.push(format!("{master} {cell}: stated {want}, held {have:?}"));
        }
    }
    assert!(differ.is_empty(), "{} differences:\n{}", differ.len(), differ.join("\n"));
}
