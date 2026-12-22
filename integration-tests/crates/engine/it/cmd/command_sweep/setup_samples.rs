//! The samples and setups of the every-command sweeps: the undoable commands and what each command needs on a document first.

use diacraft_engine::Session;
use diacraft_engine::draw::actions::{Behaviour, RowBehaviour, testing};
use serde_json::{Value, json};

use super::setup_for;
use crate::run;
use crate::session_with_history;

/// A picture file for the sweep of `insert.picture`: a PNG of 8 by 8 pixels, written once to a name of this process's own.
fn sweep_picture() -> String {
    let path = std::env::temp_dir().join(format!("diacraft-engine-sweep-{}.png", std::process::id()));
    std::fs::write(&path, crate::draw::pictures::pictures::real_png(8, 8)).unwrap();
    path.to_str().unwrap().to_owned()
}

/// An SVG file for the sweep of `shape.convert_to_group`, written once to a name of this process's own.
pub(super) fn sweep_svg() -> String {
    let path = std::env::temp_dir().join(format!("diacraft-engine-sweep-{}.svg", std::process::id()));
    std::fs::write(&path, diacraft_testkit::picture::SVG_SHAPES).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Commands that change the document through history, each with params that must succeed and change
/// something.
#[expect(clippy::too_many_lines, reason = "table of test cases: one row per undoable command")]
pub(crate) fn undoable_samples() -> Vec<(&'static str, Value)> {
    vec![
        ("spelling.change", json!({"id": 1, "start": 0, "end": 3, "word": "teh", "to": "the"})),
        ("spelling.change_all", json!({"word": "teh", "to": "the"})),
        ("spelling.delete", json!({"id": 1, "start": 4, "end": 7, "word": "teh"})),
        ("spelling.delete_all", json!({"word": "teh"})),
        ("page.add", json!({})),
        ("page.add", json!({"name": "Extra"})),
        ("page.rename", json!({"id": 1, "name": "Renamed"})),
        ("page.add", json!({"name": "Copy", "like": 1})),
        ("page.add", json!({"background": true})),
        ("page.duplicate", json!({"id": 2})),
        ("page.type", json!({"type": "background", "page": 2})),
        ("page.background", json!({"background": 3, "page": 1})),
        ("page.design_background", json!({"design": "brackish-lintel"})),
        ("page.design_background_color", json!({"color": "#336699"})),
        ("page.design_border", json!({"design": "harbor-docket"})),
        ("page.design_title", json!({"text": "Sample"})),
        ("document.sketch", json!({"on": true})),
        ("data_graphic.apply", json!({"design": "reef-beads", "ids": [1]})),
        // A data set imported, then changed (`setup_for` imports it first).
        ("data.import", data_file()),
        ("data.set", json!({"set": 1, "rename": "Costs"})),
        ("data.columns", json!({"set": 1, "column": "Name", "visible": false})),
        ("data.configure_refresh", json!({"set": 1, "interval": 5})),
        // A block of two plants from shape 1, which is made a plant with a spacing (`setup_for`).
        ("garden.repeat", json!({"id": 1, "rows": 1, "columns": 2})),
        // A run that places its table on the page: shape 1 is of the instrument class (`report_setup`).
        ("report.run", json!({"report": "instrument-list", "place": true})),
        // The Inventory's table: it counts every shape of the page, shape 1 among them.
        ("report.run", json!({"report": "inventory", "place": true})),
        ("data_graphic.remove", json!({"ids": [1]})),
        ("data_graphic.after_link", json!({"on": false})),
        ("data_graphic.legend", json!({"direction": "horizontal"})),
        ("data_graphic.define", json!({"name": "Sweep", "items": [{"type": "text", "field": "{Status}"}]})),
        ("data_graphic.edit", json!({"name": "Sweep", "hides_text": true})),
        ("data_graphic.item", json!({"name": "Sweep", "item": {"type": "data_bar", "field": "{Progress}"}})),
        ("data_graphic.item_move", json!({"name": "Sweep", "index": 2, "to": 1})),
        ("data_graphic.item_delete", json!({"name": "Sweep", "index": 1})),
        ("data_graphic.rename", json!({"name": "Sweep", "to": "Renamed"})),
        ("data_graphic.duplicate", json!({"name": "Sweep"})),
        ("data_graphic.delete", json!({"name": "Sweep"})),
        ("data_graphic.field", json!({"field": "Progress", "on": true, "ids": [1]})),
        ("data_graphic.position", json!({"field": "Progress", "horizontal": "far_left", "ids": [1]})),
        ("file.set_print_header_footer", json!({"header_left": "Sweep &p"})),
        ("page.size", json!({"preset": "a4"})),
        ("page.orientation", json!({"orientation": "portrait"})),
        ("page.scale", json!({"preset": "arch_1_4"})),
        ("page.units", json!({"units": "MM"})),
        ("page.paper", json!({"kind": 5})),
        ("page.auto_size", json!({"on": true})),
        ("page.fit_to_drawing", json!({})),
        (
            "page.set_routing",
            json!({"style": "flowchart", "direction": "left_to_right", "separate": "all", "connector_to_shape": {"x": 0.3, "y": 0.35}}),
        ),
        (
            "page.ruler_grid",
            json!({"grid_x": "fixed", "min_spacing_x": 0.5, "subdivisions_y": "coarse", "ruler_zero_x": 1.5, "grid_origin_y": -0.25}),
        ),
        ("page.delete", json!({"id": 2})),
        ("page.move", json!({"id": 2, "to": 0})),
        (
            "command.batch",
            json!({"commands": [
                {"command": "page.add", "params": {"name": "Third"}},
                {"command": "page.add"},
                {"command": "page.rename", "params": {"id": 1, "name": "First"}},
                {"command": "document.inspect"},
            ], "label": "Three edits"}),
        ),
        ("shape.drop", json!({"master": "hexagon", "page": 1, "x": 4, "y": 4})),
        ("shape.move", json!({"ids": [1], "dx": 1, "dy": 1})),
        ("shape.resize", json!({"id": 1, "x": 1, "y": 1, "width": 3, "height": 2})),
        ("shape.delete", json!({"ids": [2]})),
        ("shape.set_screen_tip", json!({"id": 1, "text": "A small tip"})),
        ("shape.set_text", json!({"id": 1, "text": "Hello"})),
        ("edit.replace", json!({"what": "Hello", "with": "Jello", "scope": "all"})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 9, "y": 1}})),
        ("connector.reverse_ends", json!({"ids": [3]})),
        ("connector.autoconnect", json!({"from": 1, "direction": "right"})),
        ("connector.autoconnect", json!({"from": 2, "direction": "down", "master": "hexagon"})),
        ("connector.style", json!({"style": "curved", "ids": [3]})),
        ("connector.edit_path", json!({"id": 3, "leg": 1, "to": 3.5})),
        ("connector.reroute", json!({"ids": [3], "mode": "never"})),
        ("connector.reset", json!({"ids": [3]})),
        ("connector.line_jumps", json!({"code": 2})),
        ("layer.add", json!({"name": "Sweep"})),
        ("layer.set", json!({"layer": 0, "visible": false})),
        ("layer.assign", json!({"ids": [1], "layers": [0]})),
        ("layer.delete", json!({"layer": 0})),
        ("container.add", json!({"x": 4, "y": 4})),
        ("container.style", json!({"ids": [1], "style": "tint"})),
        ("container.heading", json!({"ids": [1], "rotate": true})),
        ("container.margin", json!({"ids": [1], "margin": "wide"})),
        ("container.fit", json!({"ids": [1]})),
        ("container.auto_resize", json!({"ids": [1], "mode": "fit"})),
        ("container.lock", json!({"ids": [1]})),
        ("container.disband", json!({"ids": [1]})),
        ("container.add_member", json!({"ids": [1]})),
        ("list.insert", json!({"list": 1, "ids": [9]})),
        ("list.reorder", json!({"list": 1, "ids": [10], "at": 1})),
        ("container.attach_edge", json!({"id": 2, "container": 1, "edge": "left"})),
        ("swimlane.create", json!({"x": 1, "y": 8, "lanes": 2, "phases": 2})),
        ("swimlane.insert", json!({"lane": 3})),
        ("swimlane.insert_phase", json!({"phase": 6})),
        ("swimlane.move", json!({"lane": 4, "to": 0})),
        ("swimlane.resize", json!({"id": 3, "size": 2.0})),
        ("swimlane.orientation", json!({"orientation": "vertical"})),
        ("swimlane.direction", json!({"direction": "right_to_left"})),
        ("swimlane.rotate_label", json!({"ids": [3]})),
        ("swimlane.style", json!({"style": "fill-1"})),
        ("insert.picture", json!({"path": sweep_picture()})),
        ("hyperlink.set", json!({"id": 1, "links": [{"address": "https://sweep.example/", "description": "Sweep"}]})),
        ("hyperlink.add", json!({"ids": [1, 2], "links": [{"address": "https://sweep.example/add", "description": "Sweep"}]})),
        ("comment.add", json!({"text": "Sweep"})),
        ("comment.reply", json!({"comment": 1, "text": "Sweep reply"})),
        ("comment.edit", json!({"comment": 1, "text": "Sweep, edited"})),
        ("comment.delete", json!({"comment": 1})),
        ("shapedata.define", json!({"id": 1, "fields": [{"label": "Sweep", "type": "number", "value": "3"}]})),
        ("shapedata.set", json!({"id": 1, "row": "Setup", "value": "4"})),
        // Shape data sets: all but the first are given the set `Sweep` (`setup_for`).
        ("shapedata.set_add", json!({"name": "Sweep"})),
        ("shapedata.set_rename", json!({"name": "Sweep", "to": "Swept"})),
        ("shapedata.set_define", json!({"name": "Sweep", "fields": [{"label": "Cost", "type": "number", "value": "3"}]})),
        ("shapedata.set_delete", json!({"name": "Sweep"})),
        ("shapedata.set_apply", json!({"sets": ["Sweep"], "ids": [1]})),
        ("shape.alt_text", json!({"id": 1, "title": "Sweep", "description": "A sweep shape"})),
        // Diagram validation: the ones that act on an issue are given the one a loose connector raises (`setup_for`).
        ("process.check_diagram", json!({})),
        ("process.import_rules", json!({"from": "flowchart"})),
        ("process.rule_set_enable", json!({"rule_set": 1, "enabled": false})),
        ("process.show_ignored", json!({"on": true})),
        ("process.ignore_issue", json!({"issue": 1})),
        ("process.stop_ignoring_issue", json!({"issue": 1})),
        ("process.ignore_rule", json!({"issue": 1})),
        ("process.stop_ignoring_rule", json!({"issue": 1})),
        ("page.alt_text", json!({"title": "Sweep"})),
        ("master.alt_text", json!({"id": 1, "title": "Sweep"})),
        ("master.rename", json!({"master": 1, "name": "Sweep"})),
        ("shape.rename", json!({"id": 1, "name": "Sweep"})),
        ("style.rename", json!({"id": 100, "name": "Sweep"})),
        ("master.properties", json!({"master": 1, "prompt": "Sweep"})),
        ("master.delete", json!({"masters": [1]})),
        ("master.new", json!({"name": "Sweep"})),
        ("master.from_shapes", json!({"page": 1, "shapes": [1]})),
        ("master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"]})),
        ("master.cut", json!({"masters": [1]})),
        ("master.paste", json!({})),
        ("master.move", json!({"masters": [2], "to": 0})),
        ("sheet.set_cell", json!({"id": 1, "cell": "Width", "formula": "3"})),
        ("sheet.set_cells", json!({"writes": [{"id": 1, "cell": "Width", "formula": "2.5"}, {"page": 1, "cell": "PageHeight", "formula": "9"}]})),
        ("sheet.add_row", json!({"id": 1, "section": "Scratch"})),
        ("sheet.delete_row", json!({"id": 1, "section": "Scratch", "row": 1})),
        ("sheet.add_section", json!({"id": 1, "section": "Prop"})),
        ("sheet.delete_section", json!({"id": 1, "section": "Scratch"})),
        ("shape.run_action", json!({"id": 1, "row": "Flip"})),
        ("shape.restore_default_size", json!({"id": 1})),
        ("shape.move_control", json!({"id": 1, "row": 0, "dx": 0.25, "dy": 0.1})),
        ("callout.insert", json!({"ids": [1], "style": "speech_box"})),
        ("callout.attach", json!({"id": 3, "target": 1})),
        ("callout.detach", json!({"id": 3, "x": 7, "y": 7})),
        ("callout.fields", json!({"id": 2, "separator": " - "})),
        ("text.insert_field", json!({"id": 1, "category": "page", "field": "page_number"})),
        ("text.insert", json!({"id": 1, "text": "x"})),
        ("shape.rotate", json!({"ids": [1], "by": 30})),
        ("shape.flip", json!({"ids": [1, 2], "axis": "horizontal"})),
        ("shape.order", json!({"ids": [1], "to": "front"})),
        ("shape.align", json!({"ids": [1, 2], "how": "left"})),
        ("shape.distribute", json!({"ids": [1, 2, 4], "how": "left"})),
        ("shape.distribute", json!({"ids": [1, 2, 4], "how": "middle", "guides": true})),
        (
            "shape.array",
            json!({"ids": [1], "rows": 2, "row_spacing": 1, "columns": 2, "column_spacing": 1, "between": "edges", "match_rotation": false}),
        ),
        ("shape.move_by", json!({"ids": [1], "dx": 1, "dy": 1})),
        ("shape.move_by", json!({"ids": [1, 2], "distance": 1, "angle": 45, "duplicate": true})),
        ("shape.format", json!({"ids": [1, 3], "fill": "#336699", "line": "#CC0000", "weight": 1.5, "end_arrow": 13})),
        (
            "shape.gradient",
            json!({"ids": [1, 3], "angle": 45, "stops": [{"position": 0, "color": "#336699"}, {"position": 1, "color": "#CC0000", "transparency": 20}]}),
        ),
        ("shape.shadow", json!({"ids": [1, 3], "preset": "bottom_right"})),
        ("shape.sketch", json!({"ids": [1, 3], "on": true})),
        ("shape.reflection", json!({"ids": [1, 3], "size": 40, "distance": 3})),
        ("shape.glow", json!({"ids": [1, 3], "size": 8, "colour": "#336699"})),
        ("shape.soft_edges", json!({"ids": [1], "size": 4})),
        ("shape.bevel", json!({"ids": [3], "top": "round", "top_width": 6, "top_height": 6})),
        ("shape.rotation_3d", json!({"ids": [1], "x": 20, "perspective": 30})),
        ("shape.quick_style", json!({"ids": [1, 2], "row": 2, "column": 3})),
        ("text.format", json!({"ids": [1], "bold": true, "size": 11, "color": "#202020", "align": "left"})),
        ("document.next_format", json!({"bold": true, "fill": "#FF0000", "size": 18})),
        ("document.language", json!({"language": "fr-FR"})),
        ("document.set_properties", json!({"title":"Sweep document metadata","author":"Sweep"})),
        ("edit.cut", json!({"ids": [2]})),
        ("edit.paste", json!({})),
        ("edit.paste_hyperlink", json!({"address": "https://sweep.example/a"})),
        ("shape.duplicate", json!({"ids": [1, 2, 3]})),
        ("shape.transfer_page", json!({"ids": [1, 2, 3], "page": 1, "to": 2})),
        ("shape.group", json!({"ids": [1, 2]})),
        ("shape.ungroup", json!({"ids": [4]})),
        ("shape.convert_to_group", json!({"ids": [4]})),
        ("shape.add_to_group", json!({"group": 4, "ids": [3]})),
        ("shape.remove_from_group", json!({"ids": [1]})),
        ("shape.change", json!({"ids": [1], "master": "ellipse"})),
        ("shape.union", json!({"ids": [1, 2]})),
        ("shape.combine", json!({"ids": [1, 2]})),
        ("shape.fragment", json!({"ids": [1, 2]})),
        ("shape.intersect", json!({"ids": [1, 2]})),
        ("shape.subtract", json!({"ids": [1, 2]})),
        ("shape.join", json!({"ids": [1, 2]})),
        ("shape.trim", json!({"ids": [1, 2]})),
        ("shape.offset", json!({"ids": [1, 2], "distance": 0.25})),
        ("shape.fit_curve", json!({"ids": [1, 2], "tolerance": 0.5})),
        ("shape.update_alignment_box", json!({"ids": [1]})),
        ("text.box", json!({"page": 1, "x": 4, "y": 4, "text": "Hi"})),
        ("shape.draw", json!({"page": 1, "tool": "pencil", "points": [[8, 1], [9, 1.5], [9.5, 3]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[8, 5], [10, 6]], "shift": true})),
        ("shape.draw", json!({"page": 1, "tool": "line", "points": [[6, 9], [8, 9]], "continue": 4})),
        ("shape.close", json!({"id": 4})),
        ("shape.vertex_move", json!({"id": 4, "section": 0, "row": 2, "x": 5.5, "y": 6.5})),
        ("shape.vertex_add", json!({"id": 4, "x": 3, "y": 7.5})),
        ("shape.vertex_delete", json!({"id": 4, "section": 0, "row": 3})),
        ("shape.segment_bend", json!({"id": 4, "section": 0, "row": 2, "x": 3, "y": 9})),
        ("shape.arc_eccentricity", json!({"id": 4, "section": 0, "row": 2, "angle": 20, "ratio": 2})),
        ("text.block_move", json!({"id": 1, "dx": 0.5, "dy": 0.25})),
        ("text.block_resize", json!({"id": 1, "x": 1, "y": 1, "width": 2, "height": 1})),
        ("text.block_rotate", json!({"id": 1, "by": 30})),
        ("theme.apply", json!({"theme": "tidepool", "variant": 1, "scope": "all"})),
        ("theme.variant", json!({"colors": 2})),
        ("theme.color_set", json!({"set": "brine_ledger", "scope": "all"})),
        ("theme.effects", json!({"scheme": "cinderglow"})),
        ("theme.connectors", json!({"scheme": "inkstone"})),
        ("theme.embellishment", json!({"level": "high"})),
        ("theme.colors_new", json!({"name": "Harbour", "colors": sweep_colours()})),
        ("theme.colors_edit", json!({"name": "Harbour", "colors": {"accent1": "#AABBCC"}})),
        ("theme.colors_duplicate", json!({"name": "Harbour"})),
        ("theme.colors_delete", json!({"name": "Harbour"})),
        ("shape.place", json!({"ids": [1, 2], "x": 6.5})),
        ("shape.pin", json!({"ids": [1, 2], "at": "top-left"})),
        ("shape.size", json!({"ids": [1, 2], "width": 3, "height": 2})),
        ("shape.set_end", json!({"id": 3, "end": "end", "x": 9, "y": 3})),
        ("shape.set_length", json!({"id": 3, "length": 2.5})),
        ("shape.set_behavior", json!({"ids": [1], "placement": "none", "route_through_x": true})),
        ("shape.protect", json!({"ids": [1, 2], "locks": {"width": true, "move_x": true, "LockDelete": true}})),
        ("shape.allow_themes", json!({"ids": [1, 2], "allow": false})),
        ("shape.remove_theme", json!({"ids": [1, 2]})),
        ("page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 0.9})),
        ("orgchart.import", {
            let path = std::env::temp_dir().join(format!("diacraft-engine-employees-{}.csv", std::process::id()));
            std::fs::write(&path, "ID,Manager,Name\n1,,Mina\n2,1,Lou").unwrap();
            json!({"path":path,"mapping":{"identifier":0,"reports_to":1,"name":2}})
        }),
        ("orgchart.layout", json!({"layout": "left_to_right"})),
        ("orgchart.relayout", json!({})),
        ("orgchart.arrange", json!({"id": 1, "arrangement": "vertical_right"})),
        ("orgchart.link", json!({"id": 10, "manager": 5})),
        ("orgchart.picture_set", json!({"id": 5, "path": sweep_picture()})),
        ("orgchart.picture_delete", json!({"id": 5})),
        ("orgchart.picture_hide", json!({"id": 5})),
        ("orgchart.change_style", json!({"style": "tide-ledger"})),
        // The one-step form: with `layout` (the default) the change is two steps, "Apply Style" then "Layout", which `org_families.rs` checks.
        ("orgchart.change_family", json!({"family": "compact", "layout": false})),
        ("shape.autospace", json!({"horizontal": 7.5, "vertical": 7.5})),
        // The second shape is put nearly level with the first (`setup_for`).
        ("shape.autoalign", json!({})),
        ("shape.autoalign_space", json!({"horizontal": 7.5, "vertical": 7.5})),
        ("shape.rotate_diagram", json!({"how": "rotate_right"})),
        ("page.spacing", json!({"horizontal": 0.8, "vertical": 0.6})),
        ("page.avoid_page_breaks", json!({"on": true})),
        ("shape.move_off_page_breaks", json!({})),
        ("guide.add", json!({"page": 1, "orientation": "vertical", "at": 3})),
        ("guide.move", json!({"id": 1, "at": 4})),
        ("guide.delete", json!({"id": 1})),
        ("connector.autoconnect", json!({"from": 1, "direction": "up", "existing": true})),
        ("connector.autoconnect", json!({"from": 1, "direction": "up", "to": 2, "to_point": 1})),
        // Both shapes get points in the middle of their portions, and the connector glued to them stays glued.
        ("shape.connection_points", json!({"ids": [1, 2], "action": "double"})),
        // A month calendar, a Gantt chart and a timeline built again (shape 1, `setup_for`).
        ("calendar.configure", json!({"id": 1, "month": 2, "year": 2028, "first_weekday": "sunday"})),
        ("gantt.chart", json!({"id": 1, "tasks": 3, "start": "2028-02-01", "finish": "2028-02-15"})),
        ("gantt.task", json!({"action": "new", "ids": [1]})),
        ("timeline.configure", json!({"id": 1, "start": "2027-01-01", "finish": "2027-07-01", "scale": "months"})),
    ]
}

/// An org chart: an Executive (shape 1), a Manager dropped on it and so linked (shape 5, connector 9), another Manager apart (shape 10), and the first pulled out of line so that a layout
/// has something to move; the picture commands that take a picture away or hide it start from one on shape 5. Each position is a group of the band, the name member the band holds and
/// the frame, which take the three `ID`s after its own.
pub(super) fn org_chart_setup(id: &str) -> Vec<(&'static str, Value)> {
    let mut setup = vec![
        ("shape.drop", json!({"master": "orgchart.executive", "page": 1, "x": 4, "y": 8})),
        ("shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 4, "y": 8})),
        ("shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 9, "y": 3})),
        ("shape.move", json!({"ids": [5], "dx": 3.0, "dy": -2.0})),
    ];
    if matches!(id, "orgchart.picture_delete" | "orgchart.picture_hide") {
        setup.push(("orgchart.picture_set", json!({"id": 5, "path": sweep_picture()})));
    }
    setup
}

/// The commands that must have run before a sample: the editing commands need shapes. Two shapes (1 and 2) and a connector between them (3).
/// What the ShapeSheet's commands start from: a cell to write, a section to add: the shape alone (shape 1); a row to add or delete, a section to delete: the
/// shape with a Scratch section of one row. A data graphic's commands start from theirs ([`data_graphic_setup`]); `None` for any other command.
fn sheet_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    let shape = ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}));
    match id {
        // Alt text to set: a shape (shape 1), and with it the master it is dropped from (master 1).
        "sheet.set_cell" | "sheet.set_cells" | "sheet.add_section" | "shape.alt_text" | "master.alt_text" | "master.rename" | "master.properties" => {
            Some(vec![shape])
        }
        // A master no shape uses: the master (master 1) of a shape that is then deleted.
        "master.delete" | "master.cut" => Some(vec![shape, ("shape.delete", json!({"ids": [1]}))]),
        // Masters into stencils: a shape to make a master of (shape 1), a copy of it to paste, and a second master to move past the first.
        "master.from_shapes" => Some(vec![shape]),
        "master.paste" => Some(vec![shape, ("edit.copy", json!({"ids": [1], "page": 1}))]),
        "master.move" => Some(vec![shape, ("shape.drop", json!({"master": "ellipse", "page": 1, "x": 4, "y": 4}))]),
        "sheet.add_row" | "sheet.delete_row" | "sheet.delete_section" => {
            Some(vec![shape, ("sheet.add_section", json!({"id": 1, "section": "Scratch"}))])
        }
        _ => data_graphic_setup(id),
    }
}

/// A data graphic to give or to take off: a shape (shape 1), with a graphic for the removal. `None` for any other command.
fn data_graphic_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    let shape = ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    match id {
        "data_graphic.apply" => Some(vec![shape]),
        // A page that shows a data graphic: shape 1 with a Progress field and a data graphic of a bar on it.
        "data_graphic.legend" => Some(vec![
            shape,
            progress_field(),
            ("data_graphic.define", json!({"name": "Sweep", "items": [{"type": "data_bar", "field": "{Progress}"}]})),
            ("data_graphic.apply", json!({"graphic": "Sweep", "ids": [1]})),
        ]),
        "data_graphic.remove" => Some(vec![shape, ("data_graphic.apply", json!({"design": "reef-beads", "ids": [1]}))]),
        // A definition to change: two items, so that one can move and one can go.
        "data_graphic.edit"
        | "data_graphic.item"
        | "data_graphic.item_move"
        | "data_graphic.item_delete"
        | "data_graphic.rename"
        | "data_graphic.duplicate"
        | "data_graphic.delete" => Some(vec![(
            "data_graphic.define",
            json!({"name": "Sweep", "items": [{"type": "text", "field": "{Status}"}, {"type": "data_bar", "field": "{Progress}"}]}),
        )]),
        // A field to show on shape 1, and one it shows, to move.
        "data_graphic.field" => Some(vec![shape, progress_field()]),
        "data_graphic.position" => Some(vec![shape, progress_field(), ("data_graphic.field", json!({"field": "Progress", "on": true, "ids": [1]}))]),
        // A report to run: shape 1 given the instrument class.
        "report.run" => Some(vec![
            shape,
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "ShapeClass"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.ShapeClass", "formula": "\"Instrument\""})),
        ]),
        _ => None,
    }
}

/// Shape 1 given a number field called Progress.
fn progress_field() -> (&'static str, Value) {
    ("shapedata.define", json!({"id": 1, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}))
}

/// The nine colours of a custom set of theme colours.
fn sweep_colours() -> Value {
    json!({"accent1": "#112233", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
        "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"})
}

/// The setup of a command that works on a page's design or on the list of pages.
fn design_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    match id {
        // A variant is a variant of a theme the page has, and effects and connectors go to a page that has one.
        "theme.variant" | "theme.effects" | "theme.connectors" | "theme.embellishment" | "theme.colors_new" => {
            Some(vec![("theme.apply", json!({"theme": "tidepool"}))])
        }
        // A custom set to change or copy; to delete one, no page takes it.
        "theme.colors_edit" | "theme.colors_duplicate" | "theme.colors_delete" => {
            let mut setup =
                vec![("theme.apply", json!({"theme": "tidepool"})), ("theme.colors_new", json!({"name": "Harbour", "colors": sweep_colours()}))];
            if id == "theme.colors_delete" {
                setup.push(("theme.apply", json!({"theme": "tidepool"})));
            }
            Some(setup)
        }
        // A title to change: the page has a border design.
        "page.design_title" => Some(vec![("page.design_border", json!({"design": "harbor-docket"}))]),
        // A ground to colour: the page has a background design.
        "page.design_background_color" => Some(vec![("page.design_background", json!({"design": "brackish-lintel"}))]),
        // A page is given a background page: the drawing has one (the third page).
        "page.background" => Some(vec![("page.add", json!({"background": true}))]),
        _ => None,
    }
}

/// What a container's, a swimlane's and a callout's commands start from. `None` for any other command.
pub(super) fn structure_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    // A container to work on (the shape 1, empty, in the middle of the page); `container.fit` and `container.attach_edge` need a member of it (the shape 2); `container.add_member`
    // needs a shape lying over a container that holds nothing (the shapes 1 and 2).
    if id == "container.add_member" {
        return Some(vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4})), ("container.add", json!({"x": 4, "y": 4}))]);
    }
    if matches!(id, "container.fit" | "container.attach_edge") {
        let mut setup = vec![("container.add", json!({"x": 4, "y": 4})), ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}))];
        if id == "container.fit" {
            setup.push(("container.auto_resize", json!({"ids": [1], "mode": "none"})));
            setup.push(("shape.move", json!({"ids": [2], "dx": 0.6, "dy": 0.0})));
        }
        return Some(setup);
    }
    // A classifier list: the shape 1, a UML Class (its parts are 2 to 5 and its three items 6 to 8), and two Members (9 and 10) away from it; `list.reorder` runs on the two
    // already put in it.
    if matches!(id, "list.info" | "list.insert" | "list.reorder") {
        let mut setup = vec![
            ("shape.drop", json!({"master": "uml-class.class", "page": 1, "x": 3, "y": 6})),
            ("shape.drop", json!({"master": "uml-class.member", "page": 1, "x": 7, "y": 3})),
            ("shape.drop", json!({"master": "uml-class.member", "page": 1, "x": 7, "y": 2})),
        ];
        if id == "list.reorder" {
            setup.push(("list.insert", json!({"list": 1, "ids": [9, 10]})));
        }
        return Some(setup);
    }
    // A structure of two lanes and two phases to work on: the frame is the shape 1, its list of lanes 2, the lanes 3 and 4, the list of phases 5 and the phases 6 and 7.
    if id.starts_with("swimlane.") && id != "swimlane.create" && id != "swimlane.info" {
        return Some(vec![("swimlane.create", json!({"x": 1, "y": 8, "lanes": 2, "phases": 2}))]);
    }
    if matches!(id, "container.style" | "container.heading" | "container.margin" | "container.auto_resize" | "container.lock" | "container.disband") {
        return Some(vec![("container.add", json!({"x": 4, "y": 4}))]);
    }
    // A callout to tie and untie: the two shapes and a callout tied to nothing (shape 3).
    if matches!(id, "callout.attach" | "callout.detach") {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shape.drop", json!({"master": "ellipse", "page": 1, "x": 6, "y": 4})),
            ("callout.insert", json!({"x": 5, "y": 7})),
        ]);
    }
    None
}

/// `shape.restore_default_size` runs on a shape whose built-in master declares a default size, and no shipped master does yet: the sweep declares it for the pentagon while it runs its samples.
pub(crate) fn declared_default_size() -> testing::Declared {
    static ROWS: [RowBehaviour; 1] = [RowBehaviour { row: "SetDefaultSize", behaviour: Behaviour::RestoreDefaultSize, formula: None }];
    testing::declare("pentagon", &ROWS, None)
}

/// A data callout tied to a shape, for `callout.fields`: the rectangle (shape 1) and the callout (shape 2).
fn callout_fields_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    (id == "callout.fields").then(|| {
        vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shape.drop", json!({"master": "callouts.custom-callout-1", "page": 1, "x": 6, "y": 6})),
            ("callout.attach", json!({"id": 2, "target": 1})),
        ]
    })
}

pub(super) fn early_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    if let Some(setup) = design_setup(id).or_else(|| callout_fields_setup(id)).or_else(|| data_set_setup(id)) {
        return Some(setup);
    }
    // A text for the Spelling command to change: a repeated misspelling in shape 1.
    if id.starts_with("spelling.") {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shape.set_text", json!({"id": 1, "text": "teh teh"})),
        ]);
    }
    // A shape for the page to be fitted to.
    if id == "page.fit_to_drawing" {
        return Some(vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}))]);
    }
    // A guide to move or delete: the first shape of the page.
    if matches!(id, "guide.move" | "guide.delete") {
        return Some(vec![("guide.add", json!({"page": 1, "orientation": "horizontal", "at": 2}))]);
    }
    // A comment to answer, to edit or to take away: one on the page (comment 1).
    if matches!(id, "comment.reply" | "comment.edit" | "comment.delete") {
        return Some(vec![("comment.add", json!({"text": "Setup"}))]);
    }
    // A layer to change, to put a shape on or to remove, and for the assignment a shape (shape 1).
    if matches!(id, "layer.set" | "layer.assign" | "layer.delete") {
        let mut setup = vec![("layer.add", json!({"name": "Setup"}))];
        if id == "layer.assign" {
            setup.push(("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})));
        }
        return Some(setup);
    }
    sheet_setup(id)
}

/// The params of an import that needs no file on the disk: the bytes of `ID,Name` and one row.
fn data_file() -> Value {
    json!({"kind": "csv", "bytes": "SUQsTmFtZQoxLEFubgo="})
}

/// A data set to read or change: one imported from bytes is data set 1.
fn data_set_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    matches!(id, "data.rows" | "data.set" | "data.columns" | "data.configure_refresh" | "data.refresh_status" | "data.conflicts")
        .then(|| vec![("data.import", data_file())])
}

/// Distribute needs three shapes that count, and the connector between the first two is not one: a third shape is 4.
pub(super) fn third_shape_for(id: &str) -> Option<(&'static str, Value)> {
    (id == "shape.distribute").then(|| ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 9, "y": 6})))
}

/// Runs the calls that make what command `id` needs, and puts in what no command makes: a style sheet of a person's own (`style.rename`).
pub(crate) fn set_up(s: &mut Session, id: &str) {
    for (setup_id, setup_params) in setup_for(id) {
        run(s, setup_id, setup_params);
    }
    if id == "style.rename" {
        s.edit("test: a style", |doc| {
            let mine = diacraft_doc::Style { id: 100, name: Some("Mine".into()), name_u: Some("Mine".into()), ..Default::default() };
            doc.styles.push(std::sync::Arc::new(mine));
            Ok(())
        })
        .unwrap();
    }
}

pub(super) fn rich_session() -> Session {
    let mut s = session_with_history();
    run(&mut s, "edit.undo", json!({}));
    s
}
