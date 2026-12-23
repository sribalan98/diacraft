use diacraft_doc::{CellAddr, Lookup, RowKey};

use super::{Paper, drawing};
use crate::stencil::{Units, find_master, master_shape};

/// The masters [`drawing`] holds.
const MASTERS: [&str; 33] = [
    "annotations.callout-curved",
    "annotations.callout-bent",
    "annotations.callout-straight",
    "charting.1-d-word-balloon",
    "charting.horizontal-callout",
    "charting.annotation",
    "gantt.horizontal-callout",
    "gantt.right-angle-horizontal",
    "pert.horizontal-callout",
    "pert.right-angle-horizontal",
    "process-steps.simple-horizontal-caption",
    "process-steps.simple-vertical-caption",
    "annotations.box-callout",
    "annotations.oval-callout",
    "annotations.reference-callout-2",
    "me-gdt.callout",
    "me-gdt.box-callout",
    "me-gdt.all-around-callout",
    "dimensioning-engineering.aligned-uneven",
    "dimensioning-engineering.aligned-out-uneven",
    "drawing-tools.horizontal-measure",
    "drawing-tools.vertical-measure",
    "uml-sequence.self-message",
    "ee-telecom.marking-stage",
    "ee-telecom.switching-stage",
    "me-fluid-power-valve-assembly.junction-dot",
    "hvac-equipment.fan-blades",
    "transportation-shapes.junction-number",
    "ee-transmission-paths-classic.3-line-bus-elbow",
    "gantt.link-lines",
    "hvac-controls.power-connection",
    "idef0.arrow-label",
    "walls-shell-structure.grid-line",
];

/// A rule moves only what the family put on the master. A row name written wrong would make a second, bare handle, and a figure hidden by a cell the master does not hold would not draw.
#[test]
fn a_rule_moves_only_the_rows_the_family_made() {
    let mut bare = Vec::new();
    for id in MASTERS {
        let (Some(spec), Some(made)) = (find_master(id), drawing(id, Paper(1.0))) else {
            bare.push(format!("{id}: no master or no rule"));
            continue;
        };
        let shape = master_shape(spec, Units::Metric);
        let holds = |addr: CellAddr| matches!(shape.sheet.lookup(&addr), Lookup::Found(_));
        for (row, _) in &made.handles {
            // `XCon` says how a handle moves; the rule writes its place only.
            if !holds(CellAddr::in_row("Control", None, RowKey::name(row), "XCon")) {
                bare.push(format!("{id}: no handle {row}"));
            }
        }
        for ix in 0..u32::try_from(made.points.len()).unwrap_or(0) {
            if !holds(CellAddr::in_row("Connection", None, RowKey::Ix(ix), "DirX")) {
                bare.push(format!("{id}: no connection point {ix}"));
            }
        }
        for (user, id_of) in [("ShowBox", "annotations.callout-"), ("Squiggle", "idef0.")] {
            if id.starts_with(id_of) && !holds(CellAddr::in_row("User", None, RowKey::name(user), "Value")) {
                bare.push(format!("{id}: no User.{user}"));
            }
        }
    }
    assert!(bare.is_empty(), "{} bare rows:\n{}", bare.len(), bare.join("\n"));
}
