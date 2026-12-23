//! The phases of [`super::setup_for`]: the rule sets, shapes, pages and schedule items each command needs before it runs.

use serde_json::{Value, json};

use super::{org_chart_setup, structure_setup, sweep_svg, third_shape_for};

/// The commands that act on a rule set or one of its issues.
pub(super) fn diagram_check_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    // A rule set to switch: the DiaCraft Rule Set, imported, is rule set 1.
    if id == "process.rule_set_enable" {
        return Some(vec![("process.import_rules", json!({"from": "diacraft"}))]);
    }
    // An issue to act on: a connector with one end in the air, which the DiaCraft Rule Set's check finds (issue 1), ignored first where the command is a stop.
    if matches!(
        id,
        "process.ignore_issue" | "process.ignore_rule" | "process.stop_ignoring_issue" | "process.stop_ignoring_rule" | "process.issue_shapes"
    ) {
        let mut steps = vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"x": 6, "y": 6}})),
            ("process.check_diagram", json!({})),
        ];
        match id {
            "process.stop_ignoring_issue" => steps.push(("process.ignore_issue", json!({"issue": 1}))),
            "process.stop_ignoring_rule" => steps.push(("process.ignore_rule", json!({"issue": 1}))),
            _ => {}
        }
        return Some(steps);
    }
    None
}

/// The commands that act on a shape's action, default size, master window or control handle.
pub(super) fn shape_action_and_control_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    // A menu item to choose: a shape (shape 1) with a row of its own that flips it.
    if id == "shape.run_action" {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "Actions"})),
            ("sheet.add_row", json!({"id": 1, "section": "Actions", "name": "Flip"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "Actions.Flip.Menu", "formula": "\"Flip\""})),
            ("sheet.set_cell", json!({"id": 1, "cell": "Actions.Flip.Action", "formula": "DOCMD(1057)"})),
        ]);
    }
    // A size to go back to: a shape (shape 1) of the master the sweep declares a default size for ([`declared_default_size`]), with default sizes it does not have.
    if id == "shape.restore_default_size" {
        return Some(vec![
            ("shape.drop", json!({"master": "pentagon", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DefaultWidth"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DefaultWidth.Value", "formula": "3 in"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DefaultHeight"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DefaultHeight.Value", "formula": "2 in"})),
        ]);
    }
    // A master window to list: a shape (shape 1) and with it the master (master 1), open in a window.
    if id == "master.parts" {
        return Some(vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})), ("master.edit", json!({"master": 1}))]);
    }
    // A control handle to drag: a shape (shape 1) with a Controls section of one row, at its corner, free on both axes.
    if id == "shape.move_control" {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "Controls"})),
        ]);
    }
    None
}

/// The commands that act on a plant repeat or Shape Data.
pub(super) fn garden_and_shape_data_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    // A plant to repeat: shape 1 with the marker of a plant and a spacing.
    if id == "garden.repeat" {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DiaCraftPart"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DiaCraftPart", "formula": "\"plant\""})),
            ("shapedata.define", json!({"id": 1, "fields": [{"label": "Spacing", "name": "Spacing", "type": "number", "value": "1 in"}]})),
        ]);
    }
    // A set to rename, define, delete or apply, and a shape (1) it can go to.
    if matches!(id, "shapedata.set_rename" | "shapedata.set_define" | "shapedata.set_delete" | "shapedata.set_apply") {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shapedata.set_add", json!({"name": "Sweep"})),
        ]);
    }
    // A value to enter: a shape with a field (shape 1).
    if id == "shapedata.set" {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shapedata.define", json!({"id": 1, "fields": [{"label": "Setup", "name": "Setup", "type": "number"}]})),
        ]);
    }
    None
}

/// The commands that act on a page's layout, an org chart or a Schedule shape.
pub(super) fn page_and_schedule_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    if let Some(setup) = structure_setup(id) {
        return Some(setup);
    }
    // A page two sheets across with a shape that lies across the break between them (a sheet is 10.5 to 11 inches wide, so 10 to 11.5 is across either): the shape 1.
    if id == "shape.move_off_page_breaks" {
        return Some(vec![
            ("page.size", json!({"width": 20, "height": 7.5})),
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 10.75, "y": 4})),
        ]);
    }
    if id.starts_with("orgchart.") {
        return Some(org_chart_setup(id));
    }
    // A shape of the Schedule stencils to build again: a month calendar, a Gantt Chart frame with its chart, a timeline (shape 1).
    match id {
        "calendar.configure" => return Some(vec![("shape.drop", json!({"master": "calendar.month", "page": 1, "x": 5, "y": 4}))]),
        "gantt.chart" | "gantt.task" => return Some(vec![("shape.drop", json!({"master": "gantt.gantt-chart-frame", "page": 1, "x": 3, "y": 6}))]),
        "timeline.configure" => return Some(vec![("shape.drop", json!({"master": "timeline.block-timeline", "page": 1, "x": 5, "y": 4}))]),
        // Update Alignment Box needs a shape that draws past its box.
        "shape.update_alignment_box" => {
            return Some(vec![
                ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
                ("sheet.set_cells", json!({"id": 1, "writes": [{"cell": "Geometry1.X2", "formula": "Width*1.5"}]})),
            ]);
        }
        _ => {}
    }
    None
}

/// The shapes and connector the sweep wants before a shape or text command.
pub(super) fn shape_base_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    if !(id.starts_with("shape.")
        || id == "page.relayout"
        || id.starts_with("callout.")
        || id.starts_with("connector.")
        || id.starts_with("hyperlink.")
        || id.starts_with("shapedata.")
        || id.starts_with("text.")
        || matches!(id, "edit.cut" | "edit.paste" | "edit.replace"))
    {
        return None;
    }
    // The shape operations need shapes that overlap: a second rectangle across the first (the others have an ellipse far from it).
    let overlapping = matches!(
        id,
        "shape.union"
            | "shape.combine"
            | "shape.fragment"
            | "shape.intersect"
            | "shape.subtract"
            | "shape.join"
            | "shape.trim"
            | "shape.offset"
            | "shape.fit_curve"
    );
    let second = if overlapping {
        json!({"master": "rectangle", "page": 1, "x": 2.5, "y": 2.3})
    } else {
        json!({"master": "ellipse", "page": 1, "x": 6, "y": 4})
    };
    let mut setup = vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})), ("shape.drop", second)];
    if id == "shape.transfer_page" {
        setup.push(("page.add", json!({"name":"Destination"})));
    }
    if id != "connector.add" {
        setup.push(("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})));
    }
    Some(setup)
}

/// The clipboard, group, picture and alignment setup that follows the base shapes.
pub(super) fn extend_shape_setup(id: &str, setup: &mut Vec<(&'static str, Value)>) {
    // Something to paste: shapes 1 and 2 and the connector between them, on the clipboard. Something to ungroup: group 4 of shapes 1 and 2.
    if id == "edit.paste" {
        setup.push(("edit.copy", json!({"ids": [1, 2, 3]})));
    }
    setup.extend(third_shape_for(id));
    if matches!(id, "shape.ungroup" | "shape.add_to_group" | "shape.remove_from_group") {
        setup.push(("shape.group", json!({"ids": [1, 2]})));
    }
    // Something to convert: an SVG picture (shape 4).
    if id == "shape.convert_to_group" {
        setup.push(("insert.picture", json!({"path": sweep_svg()})));
    }
    // A shape a little off the one its connector comes from, and near it.
    if id.starts_with("shape.autoalign") {
        setup.push(("shape.move", json!({"ids": [2], "dx": -2, "dy": -1.6})));
    }
}

/// The line and Edit Points paths a path command needs.
pub(super) fn extend_path_setup(id: &str, setup: &mut Vec<(&'static str, Value)>) {
    // A path to go on from and to close: a line (shape 4, after the two shapes and the connector).
    if matches!(
        id,
        "shape.close"
            | "shape.draw"
            | "shape.vertex_move"
            | "shape.vertex_add"
            | "shape.vertex_delete"
            | "shape.segment_bend"
            | "shape.arc_eccentricity"
            | "shape.vertices"
    ) {
        setup.push(("shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 8], [5, 7]]})));
        setup.push(("shape.draw", json!({"page": 1, "tool": "line", "points": [[5, 7], [6, 9]], "continue": 4})));
    }
    // Edit Points: an elliptical arc to set the eccentricity of (row 2 of shape 4, bent from its line).
    if id == "shape.arc_eccentricity" {
        setup.push(("shape.segment_bend", json!({"id": 4, "section": 0, "row": 2, "x": 3, "y": 9})));
    }
}

/// The connector, theme and text setup that follows the base shapes.
pub(super) fn extend_text_and_connector_setup(id: &str, setup: &mut Vec<(&'static str, Value)>) {
    // Something to type into: a connector with its end free (the one between them has both ends glued).
    if matches!(id, "shape.set_end" | "shape.set_length") {
        setup.push(("connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 9, "y": 1}})));
    }
    // A Quick Style is taken from the page's theme: the page has one.
    // So is the theme that Remove Theme takes off the shapes.
    if matches!(id, "shape.quick_style" | "shape.remove_theme") {
        setup.insert(0, ("theme.apply", json!({"theme": "tidepool"})));
    }
    // Something to replace: a word in the text of shape 1.
    if id == "edit.replace" {
        setup.push(("shape.set_text", json!({"id": 1, "text": "Hello"})));
    }
    // Something to reset: a path moved by hand.
    if id == "connector.reset" {
        setup.push(("connector.edit_path", json!({"id": 3, "leg": 1, "to": 3.5})));
    }
}
