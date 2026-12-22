//! The every-command sweeps. Each registered command is run in each state of a session with empty,
//! missing and hostile parameters: it must never panic, must leave the session valid, and an error
//! must leave it exactly as it was.
//!
//! The sweeps classify the registry in tables below (what `{}` does, what runs without a document,
//! what undo takes back). A command in none of a table fails its sweep, so a new command has to be
//! looked at, not skipped.

mod params;
mod setup;
mod setup_samples;

use std::collections::HashSet;

use diacraft_engine::{EngineError, Session, command_specs, find_command, param_keys};
use diacraft_testkit::strategies::junk_values;
use serde_json::{Value, json};

pub(crate) use setup_samples::{declared_default_size, set_up, undoable_samples};
use setup_samples::{early_setup, org_chart_setup, rich_session, structure_setup, sweep_svg, third_shape_for};

use crate::{blank_session, check_session, run, session_with_history, snapshot};

const EMPTY_PARAMS: &[(&str, WithEmptyParams)] = &[
    ("app.version", WithEmptyParams::Succeeds),
    ("document.inspect", WithEmptyParams::Succeeds),
    ("document.properties", WithEmptyParams::Succeeds),
    ("document.set_properties", WithEmptyParams::Succeeds),
    ("document.next_format", WithEmptyParams::NeedsParams),
    ("document.next_formatting", WithEmptyParams::Succeeds),
    ("document.sketch", WithEmptyParams::NeedsParams),
    // The documents of a session: the list answers `{}`, the other two need the id of a document.
    ("document.list", WithEmptyParams::Succeeds),
    ("document.activate", WithEmptyParams::NeedsParams),
    ("document.run", WithEmptyParams::NeedsParams),
    // Compare Drawings: the other drawing must be named.
    ("drawing.compare", WithEmptyParams::NeedsParams),
    ("file.new", WithEmptyParams::Succeeds),
    ("file.open", WithEmptyParams::NeedsParams),
    ("file.export", WithEmptyParams::NeedsParams),
    ("file.print", WithEmptyParams::NeedsParams),
    ("file.print_preview", WithEmptyParams::Succeeds),
    ("file.print_header_footer", WithEmptyParams::Succeeds),
    ("file.set_print_header_footer", WithEmptyParams::Succeeds),
    ("file.save", WithEmptyParams::NeedsAFile),
    ("file.save_as", WithEmptyParams::NeedsParams),
    // With no path it asks about the drawing's own file, as `file.save` does, which a new drawing does not have.
    ("file.check_compatibility", WithEmptyParams::NeedsAFile),
    ("file.status", WithEmptyParams::Succeeds),
    ("edit.undo", WithEmptyParams::Succeeds),
    ("edit.redo", WithEmptyParams::Succeeds),
    ("page.add", WithEmptyParams::Succeeds),
    // The first page that is not a background is copied.
    ("page.duplicate", WithEmptyParams::Succeeds),
    ("page.rename", WithEmptyParams::NeedsParams),
    ("page.presets", WithEmptyParams::Succeeds),
    ("page.setup", WithEmptyParams::Succeeds),
    ("page.size", WithEmptyParams::NeedsParams),
    ("page.orientation", WithEmptyParams::NeedsParams),
    ("page.scale", WithEmptyParams::NeedsParams),
    ("page.units", WithEmptyParams::NeedsParams),
    ("page.paper", WithEmptyParams::NeedsParams),
    ("page.auto_size", WithEmptyParams::NeedsParams),
    // The first page that is not a background is fitted to its shapes; a page with none is left as it is, and the answer says so.
    ("page.fit_to_drawing", WithEmptyParams::Succeeds),
    ("page.type", WithEmptyParams::NeedsParams),
    ("page.background", WithEmptyParams::NeedsParams),
    // The page designs: each change names a design or the words of a title.
    ("page.designs", WithEmptyParams::Succeeds),
    ("page.design_background", WithEmptyParams::NeedsParams),
    ("page.design_background_color", WithEmptyParams::NeedsParams),
    ("page.design_border", WithEmptyParams::NeedsParams),
    ("page.design_title", WithEmptyParams::NeedsParams),
    // Not enabled in a drawing of one page: there is nothing to delete or to put in another place.
    ("page.delete", WithEmptyParams::NothingYet),
    ("page.move", WithEmptyParams::NothingYet),
    ("command.batch", WithEmptyParams::NeedsParams),
    ("stencil.list", WithEmptyParams::Succeeds),
    ("stencil.open", WithEmptyParams::NeedsParams),
    // A stencil that is edited (to -10): a new one needs nothing, the others name the stencil.
    ("stencil.new", WithEmptyParams::Succeeds),
    ("stencil.edit", WithEmptyParams::NeedsParams),
    ("stencil.save", WithEmptyParams::NeedsParams),
    ("stencil.save_as", WithEmptyParams::NeedsParams),
    ("stencil.close", WithEmptyParams::NeedsParams),
    ("stencil.copy", WithEmptyParams::NeedsParams),
    // My Shapes (-5): the list takes nothing and needs no drawing, an add names its masters and where they go.
    ("stencil.my_shapes", WithEmptyParams::Succeeds),
    ("master.add_to_my_shapes", WithEmptyParams::NeedsParams),
    ("stencil.search", WithEmptyParams::NeedsParams),
    ("stencil.quick", WithEmptyParams::Succeeds),
    ("stencil.add_quick", WithEmptyParams::NeedsParams),
    ("stencil.remove_quick", WithEmptyParams::NeedsParams),
    ("stencil.reset", WithEmptyParams::NeedsParams),
    ("stencil.icon", WithEmptyParams::NeedsParams),
    ("shape.drop", WithEmptyParams::NeedsParams),
    ("shape.move", WithEmptyParams::NeedsParams),
    ("shape.resize", WithEmptyParams::NeedsParams),
    ("shape.delete", WithEmptyParams::NeedsParams),
    ("shape.screen_tip", WithEmptyParams::NeedsParams),
    ("shape.set_screen_tip", WithEmptyParams::NeedsParams),
    ("shape.set_text", WithEmptyParams::NeedsParams),
    ("connector.add", WithEmptyParams::NeedsParams),
    ("connector.reconnect", WithEmptyParams::NeedsParams),
    ("connector.reverse_ends", WithEmptyParams::NeedsParams),
    ("connector.autoconnect", WithEmptyParams::NeedsParams),
    ("connector.neighbour", WithEmptyParams::NeedsParams),
    ("connector.style", WithEmptyParams::NeedsParams),
    ("connector.edit_path", WithEmptyParams::NeedsParams),
    ("connector.reroute", WithEmptyParams::NeedsParams),
    ("connector.reset", WithEmptyParams::NeedsParams),
    ("connector.line_jumps", WithEmptyParams::NeedsParams),
    // The connector is named: the empty call is refused in words.
    ("connector.path", WithEmptyParams::NeedsParams),
    ("shape.rotate", WithEmptyParams::NeedsParams),
    ("shape.flip", WithEmptyParams::NeedsParams),
    ("shape.order", WithEmptyParams::NeedsParams),
    ("shape.align", WithEmptyParams::NeedsParams),
    ("shape.distribute", WithEmptyParams::NeedsParams),
    ("shape.array", WithEmptyParams::NeedsParams),
    ("shape.move_by", WithEmptyParams::NeedsParams),
    ("shape.format", WithEmptyParams::NeedsParams),
    ("text.format", WithEmptyParams::NeedsParams),
    // The drawing's language, and the queries of the languages of text (the caret, the drawing and the kinds of text need no params).
    ("document.language", WithEmptyParams::NeedsParams),
    ("language.editing", WithEmptyParams::Succeeds),
    ("language.list", WithEmptyParams::Succeeds),
    ("language.at", WithEmptyParams::Succeeds),
    ("language.kinds", WithEmptyParams::Succeeds),
    // The Text dialog's values of the shapes named.
    ("text.settings", WithEmptyParams::NeedsParams),
    ("text.copy", WithEmptyParams::NeedsParams),
    // The list of DiaCraft's own line ends and dash styles needs nothing and no document.
    ("shape.line_styles", WithEmptyParams::Succeeds),
    ("shape.formatting", WithEmptyParams::NeedsParams),
    // The gradient, the shadow and the Quick Styles name the shapes they work on.
    ("shape.gradient", WithEmptyParams::NeedsParams),
    ("shape.shadow", WithEmptyParams::NeedsParams),
    // The sketch names the shapes it works on.
    ("shape.sketch", WithEmptyParams::NeedsParams),
    // The other five effects name the shapes they work on.
    ("shape.reflection", WithEmptyParams::NeedsParams),
    ("shape.glow", WithEmptyParams::NeedsParams),
    ("shape.soft_edges", WithEmptyParams::NeedsParams),
    ("shape.bevel", WithEmptyParams::NeedsParams),
    ("shape.rotation_3d", WithEmptyParams::NeedsParams),
    ("shape.quick_style", WithEmptyParams::NeedsParams),
    ("shape.quick_styles", WithEmptyParams::NeedsParams),
    ("edit.copy", WithEmptyParams::NeedsShapes),
    // With no shapes named it takes the page's, as edit.copy does.
    ("edit.copy_drawio", WithEmptyParams::NeedsShapes),
    // A copy of the selection, which never falls back to the page, and the copy of a page.
    ("edit.copy_excalidraw", WithEmptyParams::NeedsParams),
    ("edit.copy_page_excalidraw", WithEmptyParams::NeedsShapes),
    ("edit.find", WithEmptyParams::NeedsParams),
    ("edit.replace", WithEmptyParams::NeedsParams),
    ("edit.cut", WithEmptyParams::NeedsParams),
    ("edit.paste", WithEmptyParams::NothingYet),
    // Paste from another program is not enabled until a window has received another program's data.
    ("edit.paste_external", WithEmptyParams::NothingYet),
    // The link's address is named.
    ("edit.paste_hyperlink", WithEmptyParams::NeedsParams),
    ("shape.duplicate", WithEmptyParams::NeedsParams),
    ("shape.transfer_page", WithEmptyParams::NeedsParams),
    ("shape.group", WithEmptyParams::NeedsParams),
    ("shape.ungroup", WithEmptyParams::NeedsParams),
    ("shape.convert_to_group", WithEmptyParams::NeedsParams),
    ("shape.add_to_group", WithEmptyParams::NeedsParams),
    ("shape.remove_from_group", WithEmptyParams::NeedsParams),
    ("shape.change", WithEmptyParams::NeedsParams),
    ("shape.union", WithEmptyParams::NeedsParams),
    ("shape.combine", WithEmptyParams::NeedsParams),
    ("shape.fragment", WithEmptyParams::NeedsParams),
    ("shape.intersect", WithEmptyParams::NeedsParams),
    ("shape.subtract", WithEmptyParams::NeedsParams),
    ("shape.join", WithEmptyParams::NeedsParams),
    ("shape.trim", WithEmptyParams::NeedsParams),
    ("shape.offset", WithEmptyParams::NeedsParams),
    ("shape.fit_curve", WithEmptyParams::NeedsParams),
    ("shape.update_alignment_box", WithEmptyParams::NeedsParams),
    ("text.box", WithEmptyParams::NeedsParams),
    ("shape.draw", WithEmptyParams::NeedsParams),
    ("shape.close", WithEmptyParams::NeedsParams),
    // Edit Points name the shape, its section and its row.
    ("shape.vertices", WithEmptyParams::NeedsParams),
    ("shape.vertex_move", WithEmptyParams::NeedsParams),
    ("shape.vertex_add", WithEmptyParams::NeedsParams),
    ("shape.vertex_delete", WithEmptyParams::NeedsParams),
    ("shape.segment_bend", WithEmptyParams::NeedsParams),
    ("shape.arc_eccentricity", WithEmptyParams::NeedsParams),
    ("select.by_type", WithEmptyParams::NeedsParams),
    ("select.by_region", WithEmptyParams::NeedsParams),
    ("select.choices", WithEmptyParams::Succeeds),
    ("text.block", WithEmptyParams::NeedsParams),
    ("text.block_move", WithEmptyParams::NeedsParams),
    ("text.block_resize", WithEmptyParams::NeedsParams),
    ("text.block_rotate", WithEmptyParams::NeedsParams),
    ("theme.list", WithEmptyParams::Succeeds),
    ("theme.apply", WithEmptyParams::NeedsParams),
    // A variant is a variant of a theme the page has, and this drawing has none.
    ("theme.variant", WithEmptyParams::NothingYet),
    ("theme.color_set", WithEmptyParams::NeedsParams),
    // As a variant: a scheme's effects or connectors go to a page that has a theme, and this drawing has none.
    ("theme.effects", WithEmptyParams::NothingYet),
    ("theme.connectors", WithEmptyParams::NothingYet),
    ("theme.embellishment", WithEmptyParams::NothingYet),
    // The person's setting: told without `on`, with or without a drawing.
    ("theme.apply_to_new_shapes", WithEmptyParams::Succeeds),
    ("theme.colors", WithEmptyParams::Succeeds),
    ("theme.preview", WithEmptyParams::NeedsParams),
    ("theme.colors_new", WithEmptyParams::NothingYet),
    ("theme.colors_edit", WithEmptyParams::NothingYet),
    ("theme.colors_duplicate", WithEmptyParams::NothingYet),
    ("theme.colors_delete", WithEmptyParams::NothingYet),
    ("shape.place", WithEmptyParams::NeedsParams),
    ("shape.pin", WithEmptyParams::NeedsParams),
    ("shape.size", WithEmptyParams::NeedsParams),
    ("shape.set_end", WithEmptyParams::NeedsParams),
    ("shape.set_length", WithEmptyParams::NeedsParams),
    ("shape.placement", WithEmptyParams::NeedsParams),
    // The members of a group are asked by its id.
    ("shape.members", WithEmptyParams::NeedsParams),
    // A query of the edges of the shapes named.
    ("shape.connection_edges", WithEmptyParams::NeedsParams),
    // Doubles or halves the connection points of the shapes named.
    ("shape.connection_points", WithEmptyParams::NeedsParams),
    // The Behavior dialog's Placement tab.
    ("shape.behavior", WithEmptyParams::NeedsParams),
    ("shape.set_behavior", WithEmptyParams::NeedsParams),
    ("shape.protection", WithEmptyParams::NeedsParams),
    ("shape.protect", WithEmptyParams::NeedsParams),
    ("shape.allow_themes", WithEmptyParams::NeedsParams),
    ("shape.remove_theme", WithEmptyParams::NeedsParams),
    ("sample.list", WithEmptyParams::Succeeds),
    ("template.list", WithEmptyParams::Succeeds),
    ("snap.settings", WithEmptyParams::Succeeds),
    // Naming no option changes nothing, which is no step and no error.
    ("snap.set", WithEmptyParams::Succeeds),
    ("snap.at", WithEmptyParams::NeedsParams),
    ("guide.add", WithEmptyParams::NeedsParams),
    ("guide.move", WithEmptyParams::NeedsParams),
    ("guide.delete", WithEmptyParams::NeedsParams),
    ("guide.list", WithEmptyParams::Succeeds),
    // A layer is named, a shape is named, a layer or the unreferenced ones are named: the empty call is refused in words.
    ("layer.list", WithEmptyParams::Succeeds),
    ("layer.add", WithEmptyParams::NeedsParams),
    ("layer.set", WithEmptyParams::NeedsParams),
    ("layer.assign", WithEmptyParams::NeedsParams),
    ("layer.delete", WithEmptyParams::NeedsParams),
    // A container: the gallery takes nothing and an empty container is dropped at the middle of the page; the others name the containers or shapes they work on.
    ("container.styles", WithEmptyParams::Succeeds),
    ("container.add", WithEmptyParams::Succeeds),
    ("container.info", WithEmptyParams::NeedsParams),
    ("container.style", WithEmptyParams::NeedsParams),
    ("container.heading", WithEmptyParams::NeedsParams),
    ("container.margin", WithEmptyParams::NeedsParams),
    ("container.fit", WithEmptyParams::NeedsParams),
    ("container.auto_resize", WithEmptyParams::NeedsParams),
    ("container.lock", WithEmptyParams::NeedsParams),
    ("container.disband", WithEmptyParams::NeedsParams),
    ("container.select_contents", WithEmptyParams::NeedsParams),
    ("container.add_member", WithEmptyParams::NeedsParams),
    ("list.info", WithEmptyParams::NeedsParams),
    ("list.insert", WithEmptyParams::NeedsParams),
    ("list.reorder", WithEmptyParams::NeedsParams),
    ("container.attach_edge", WithEmptyParams::NeedsParams),
    // The swimlanes: a structure of three lanes is made from nothing and the page is read for its structures; the others name the lane, the phase or the orientation they work on.
    ("swimlane.info", WithEmptyParams::Succeeds),
    ("swimlane.create", WithEmptyParams::Succeeds),
    ("swimlane.insert", WithEmptyParams::NeedsParams),
    ("swimlane.insert_phase", WithEmptyParams::NeedsParams),
    ("swimlane.move", WithEmptyParams::NeedsParams),
    ("swimlane.resize", WithEmptyParams::NeedsParams),
    ("swimlane.orientation", WithEmptyParams::NeedsParams),
    ("swimlane.direction", WithEmptyParams::NeedsParams),
    ("swimlane.rotate_label", WithEmptyParams::NeedsParams),
    ("swimlane.style", WithEmptyParams::NeedsParams),
    // A shape is named: the empty call is refused in words. The choices of the Field dialog and the update of every field take nothing.
    ("insert.picture", WithEmptyParams::NeedsParams),
    ("hyperlink.set", WithEmptyParams::NeedsParams),
    ("hyperlink.add", WithEmptyParams::NeedsParams),
    ("hyperlink.list", WithEmptyParams::NeedsParams),
    ("hyperlink.follow", WithEmptyParams::NeedsParams),
    // The comments: a comment needs its text and a reply, an edit and a delete name the comment; the list, the steps, the markers and the author take nothing.
    ("comment.add", WithEmptyParams::NeedsParams),
    ("comment.reply", WithEmptyParams::NeedsParams),
    ("comment.edit", WithEmptyParams::NeedsParams),
    ("comment.delete", WithEmptyParams::NeedsParams),
    ("comment.list", WithEmptyParams::Succeeds),
    ("comment.markers", WithEmptyParams::Succeeds),
    ("comment.next", WithEmptyParams::Succeeds),
    ("comment.previous", WithEmptyParams::Succeeds),
    ("comment.author", WithEmptyParams::Succeeds),
    // The Shape Data of a shape: a shape is named, and the empty call is refused in words; the types take nothing.
    ("shapedata.list", WithEmptyParams::NeedsParams),
    ("shapedata.set", WithEmptyParams::NeedsParams),
    ("shapedata.define", WithEmptyParams::NeedsParams),
    ("shapedata.types", WithEmptyParams::Succeeds),
    // Shape data sets: a set is named, and the empty call is refused in words; the list takes nothing.
    ("shapedata.sets", WithEmptyParams::Succeeds),
    ("shapedata.set_add", WithEmptyParams::NeedsParams),
    ("shapedata.set_rename", WithEmptyParams::NeedsParams),
    ("shapedata.set_define", WithEmptyParams::NeedsParams),
    ("shapedata.set_delete", WithEmptyParams::NeedsParams),
    ("shapedata.set_apply", WithEmptyParams::NeedsParams),
    // Alt text: a shape and a master are named, and the empty call is refused in words; the page's reads the first page that is not a background; the check takes nothing.
    ("shape.alt_text", WithEmptyParams::NeedsParams),
    ("page.alt_text", WithEmptyParams::Succeeds),
    ("master.alt_text", WithEmptyParams::NeedsParams),
    // The master list: a master is named, and the empty call is refused in words.
    ("master.rename", WithEmptyParams::NeedsParams),
    // Names (Drawing Explorer): a shape or a style and its new name, and the empty call is refused in words.
    ("shape.rename", WithEmptyParams::NeedsParams),
    ("style.rename", WithEmptyParams::NeedsParams),
    ("master.delete", WithEmptyParams::NeedsParams),
    // Masters into stencils: a new master of the drawing needs nothing, the others name what they take, and a paste needs something on the clipboard.
    ("master.new", WithEmptyParams::Succeeds),
    ("master.from_shapes", WithEmptyParams::NeedsParams),
    ("master.copy_to", WithEmptyParams::NeedsParams),
    ("master.cut", WithEmptyParams::NeedsParams),
    ("master.paste", WithEmptyParams::NothingYet),
    ("master.move", WithEmptyParams::NeedsParams),
    ("master.edit", WithEmptyParams::NeedsParams),
    ("master.close", WithEmptyParams::NeedsParams),
    ("master.properties", WithEmptyParams::NeedsParams),
    ("master.parts", WithEmptyParams::NeedsAWindow),
    ("review.check_accessibility", WithEmptyParams::Succeeds),
    // Diagram validation: the check, the issues and the rule sets take nothing; an ignore needs an issue, which a drawing with no check has none of, and a stop needs one that is ignored.
    ("process.check_diagram", WithEmptyParams::Succeeds),
    ("process.issues", WithEmptyParams::Succeeds),
    ("process.ignore_issue", WithEmptyParams::NothingYet),
    ("process.stop_ignoring_issue", WithEmptyParams::NothingYet),
    ("process.ignore_rule", WithEmptyParams::NothingYet),
    ("process.stop_ignoring_rule", WithEmptyParams::NothingYet),
    ("process.show_ignored", WithEmptyParams::NeedsParams),
    ("process.rule_sets", WithEmptyParams::Succeeds),
    ("process.rule_set_enable", WithEmptyParams::NeedsParams),
    ("process.import_rules", WithEmptyParams::NeedsParams),
    ("process.issue_shapes", WithEmptyParams::NothingYet),
    // The callouts: the gallery takes nothing, and a callout with no shape and no place is one tied to nothing in the middle of the page; the others name a shape.
    ("callout.styles", WithEmptyParams::Succeeds),
    ("callout.insert", WithEmptyParams::Succeeds),
    ("callout.attach", WithEmptyParams::NeedsParams),
    ("callout.detach", WithEmptyParams::NeedsParams),
    ("callout.list", WithEmptyParams::NeedsParams),
    ("callout.fields", WithEmptyParams::NeedsParams),
    // The Schedule stencils' builders name the shape they build.
    ("calendar.configure", WithEmptyParams::NeedsParams),
    ("gantt.chart", WithEmptyParams::NeedsParams),
    ("gantt.task", WithEmptyParams::NeedsParams),
    ("timeline.configure", WithEmptyParams::NeedsParams),
    ("text.insert_field", WithEmptyParams::NeedsParams),
    ("text.field_choices", WithEmptyParams::Succeeds),
    ("text.field_sample", WithEmptyParams::NeedsParams),
    ("text.update_fields", WithEmptyParams::Succeeds),
    ("text.insert", WithEmptyParams::NeedsParams),
    ("window.settings", WithEmptyParams::Succeeds),
    // Naming no setting changes nothing, which is no step and no error.
    ("window.settings.set", WithEmptyParams::Succeeds),
    ("autoconnect.settings", WithEmptyParams::Succeeds),
    // The box must be named.
    ("autoconnect.set", WithEmptyParams::NeedsParams),
    // Re-Layout Page, Auto Space and the page breaks: the three that work on shapes are not enabled in a drawing with none, and the settings of a page are read with
    // `{}`; what a space or a box is to be must be named.
    ("page.relayout", WithEmptyParams::NothingYet),
    ("page.layout", WithEmptyParams::Succeeds),
    ("shape.autospace", WithEmptyParams::NothingYet),
    ("shape.autoalign", WithEmptyParams::NothingYet),
    ("shape.autoalign_space", WithEmptyParams::NothingYet),
    ("shape.rotate_diagram", WithEmptyParams::NothingYet),
    ("page.spacing", WithEmptyParams::NeedsParams),
    ("page.avoid_page_breaks", WithEmptyParams::NeedsParams),
    // The page's routing: the settings are read with `{}`, and what a call sets must be named: the empty call is refused in words.
    ("page.routing", WithEmptyParams::Succeeds),
    ("page.set_routing", WithEmptyParams::NeedsParams),
    // Ruler & Grid: the settings are read with `{}`, and the empty call to set them is refused in words.
    ("page.ruler_grid_settings", WithEmptyParams::Succeeds),
    ("page.ruler_grid", WithEmptyParams::NeedsParams),
    ("shape.move_off_page_breaks", WithEmptyParams::NothingYet),
    ("page.breaks", WithEmptyParams::Succeeds),
    ("page_breaks.settings", WithEmptyParams::Succeeds),
    ("page_breaks.set", WithEmptyParams::NeedsParams),
    // The Organization Chart: the chart is read with `{}`; the layouts of a whole chart are not enabled in a drawing with no position; the others name a position.
    ("orgchart.import", WithEmptyParams::NeedsParams),
    ("orgchart.info", WithEmptyParams::Succeeds),
    ("orgchart.layout", WithEmptyParams::NothingYet),
    ("orgchart.relayout", WithEmptyParams::NothingYet),
    ("orgchart.arrange", WithEmptyParams::NeedsParams),
    ("orgchart.link", WithEmptyParams::NeedsParams),
    ("orgchart.picture_set", WithEmptyParams::NeedsParams),
    ("orgchart.picture_delete", WithEmptyParams::NeedsParams),
    ("orgchart.picture_hide", WithEmptyParams::NeedsParams),
    // The style families: the list is read with `{}`; a change of style is not enabled in a drawing with no position.
    ("orgchart.styles", WithEmptyParams::Succeeds),
    ("orgchart.change_style", WithEmptyParams::NothingYet),
    // A choice of family is made on a page with no position too, so the command is enabled with a drawing and asks for its family.
    ("orgchart.change_family", WithEmptyParams::NeedsParams),
    // The ShapeSheet's queries: each names the sheet it reads, and the empty call is refused in words.
    ("sheet.read", WithEmptyParams::NeedsParams),
    ("sheet.cell", WithEmptyParams::NeedsParams),
    ("sheet.sections", WithEmptyParams::NeedsParams),
    ("sheet.evaluate", WithEmptyParams::NeedsParams),
    ("sheet.set_cell", WithEmptyParams::NeedsParams),
    ("sheet.set_cells", WithEmptyParams::NeedsParams),
    // The ShapeSheet's rows and sections: each names the sheet and the section, and the empty call is refused in words.
    ("sheet.add_row", WithEmptyParams::NeedsParams),
    ("sheet.delete_row", WithEmptyParams::NeedsParams),
    ("sheet.add_section", WithEmptyParams::NeedsParams),
    ("sheet.delete_section", WithEmptyParams::NeedsParams),
    // A shape's own menu: the shape is named, and the item, and the empty call is refused in words.
    ("shape.actions", WithEmptyParams::NeedsParams),
    ("shape.run_action", WithEmptyParams::NeedsParams),
    ("shape.restore_default_size", WithEmptyParams::NeedsParams),
    ("shape.controls", WithEmptyParams::NeedsParams),
    ("shape.move_control", WithEmptyParams::NeedsParams),
    // The data graphics: the lists run with nothing; a design and shapes must be named.
    // The data sets: the list runs with nothing; the others need a data set, which this drawing does not hold. A file is named by an import and a preview of one.
    ("data.import", WithEmptyParams::NeedsParams),
    ("data.preview", WithEmptyParams::NeedsParams),
    ("data.sets", WithEmptyParams::Succeeds),
    ("data.rows", WithEmptyParams::NothingYet),
    ("data.set", WithEmptyParams::NothingYet),
    ("data.columns", WithEmptyParams::NothingYet),
    ("data.view", WithEmptyParams::NothingYet),
    ("data.link", WithEmptyParams::NothingYet),
    ("data.unlink", WithEmptyParams::NothingYet),
    ("data.autolink", WithEmptyParams::NothingYet),
    ("data.create_shapes", WithEmptyParams::NothingYet),
    ("data.refresh", WithEmptyParams::NothingYet),
    ("data.configure_refresh", WithEmptyParams::NothingYet),
    ("data.refresh_status", WithEmptyParams::NothingYet),
    ("data.conflicts", WithEmptyParams::NothingYet),
    ("data.resolve", WithEmptyParams::NothingYet),
    ("data_graphic.designs", WithEmptyParams::Succeeds),
    // Apply after Linking Data to Shapes: with no `on` the setting is switched.
    ("data_graphic.after_link", WithEmptyParams::Succeeds),
    ("data_graphic.apply", WithEmptyParams::NeedsParams),
    ("data_graphic.remove", WithEmptyParams::NeedsParams),
    ("data_graphic.legend", WithEmptyParams::NeedsParams),
    ("data_graphic.list", WithEmptyParams::Succeeds),
    // The definitions of data graphics: a definition names its items, and every other command names its definition.
    ("data_graphic.define", WithEmptyParams::NeedsParams),
    ("data_graphic.edit", WithEmptyParams::NeedsParams),
    ("data_graphic.item", WithEmptyParams::NeedsParams),
    ("data_graphic.item_delete", WithEmptyParams::NeedsParams),
    ("data_graphic.item_move", WithEmptyParams::NeedsParams),
    // The gallery's tile menu: each names its data graphic.
    ("data_graphic.rename", WithEmptyParams::NeedsParams),
    ("data_graphic.duplicate", WithEmptyParams::NeedsParams),
    ("data_graphic.delete", WithEmptyParams::NeedsParams),
    // The Data Graphic Fields pane: the list runs with nothing, and a tick or a move names its field.
    ("data_graphic.fields", WithEmptyParams::Succeeds),
    ("data_graphic.field", WithEmptyParams::NeedsParams),
    ("data_graphic.position", WithEmptyParams::NeedsParams),
    // Shape reports: the list runs with nothing; a run must name its report.
    ("report.list", WithEmptyParams::Succeeds),
    ("report.run", WithEmptyParams::NeedsParams),
    // A report written to a CSV file: it names its report and its file.
    ("report.export", WithEmptyParams::NeedsParams),
    // The garden and the panel: Repeat Plants names its plant and its block; the panel query answers for every page with nothing named.
    ("garden.repeat", WithEmptyParams::NeedsParams),
    ("panel.inspect", WithEmptyParams::Succeeds),
    // The help queries: a search names its words and a topic its id, and the list of topics needs nothing and no drawing.
    ("help.search", WithEmptyParams::NeedsParams),
    ("help.topic", WithEmptyParams::NeedsParams),
    ("help.topics", WithEmptyParams::Succeeds),
    // The spelling check, the person's dictionaries and the proofing options.
    ("dictionary.add_word", WithEmptyParams::NeedsParams),
    ("dictionary.attach", WithEmptyParams::NeedsParams),
    ("dictionary.clear", WithEmptyParams::NeedsParams),
    ("dictionary.detach", WithEmptyParams::NeedsParams),
    ("dictionary.list", WithEmptyParams::Succeeds),
    ("dictionary.new", WithEmptyParams::NeedsParams),
    ("dictionary.remove_word", WithEmptyParams::NeedsParams),
    ("dictionary.set_default", WithEmptyParams::NeedsParams),
    ("dictionary.set_language", WithEmptyParams::NeedsParams),
    ("dictionary.words", WithEmptyParams::Succeeds),
    ("language.add_dictionary", WithEmptyParams::NeedsParams),
    ("language.dictionaries", WithEmptyParams::Succeeds),
    ("language.remove_dictionary", WithEmptyParams::NeedsParams),
    ("proofing.options", WithEmptyParams::Succeeds),
    ("spelling.change", WithEmptyParams::NeedsParams),
    ("spelling.change_all", WithEmptyParams::NeedsParams),
    ("spelling.check", WithEmptyParams::Succeeds),
    ("spelling.check_text", WithEmptyParams::NeedsParams),
    ("spelling.delete", WithEmptyParams::NeedsParams),
    ("spelling.delete_all", WithEmptyParams::NeedsParams),
    ("spelling.ignore", WithEmptyParams::NeedsParams),
    ("spelling.ignore_all", WithEmptyParams::NeedsParams),
    ("spelling.ignored", WithEmptyParams::Succeeds),
    ("spelling.next", WithEmptyParams::Succeeds),
    ("spelling.suggest", WithEmptyParams::NeedsParams),
];

/// The commands that are enabled in a session with no document.
const RUNS_WITHOUT_A_DOCUMENT: &[&str] = &[
    "app.version",
    "document.list",
    "file.new",
    "stencil.list",
    "stencil.my_shapes",
    "stencil.search",
    "stencil.quick",
    "page.presets",
    "page.designs",
    "theme.list",
    "theme.apply_to_new_shapes",
    "template.list",
    "sample.list",
    "comment.author",
    "language.editing",
    "language.list",
    "orgchart.styles",
    "data_graphic.designs",
    "report.list",
    "shape.line_styles",
    "help.search",
    "help.topic",
    "help.topics",
    "spelling.check_text",
    "spelling.suggest",
    "dictionary.add_word",
    "dictionary.attach",
    "dictionary.clear",
    "dictionary.detach",
    "dictionary.list",
    "dictionary.new",
    "dictionary.remove_word",
    "dictionary.set_default",
    "dictionary.set_language",
    "dictionary.words",
    "language.add_dictionary",
    "language.dictionaries",
    "language.remove_dictionary",
    "proofing.options",
];

/// The commands that are enabled in a session with no document and still need params, so `{}` is refused as bad params and not as disabled.
const NEEDS_PARAMS_WITHOUT_A_DOCUMENT: &[&str] = &[
    "file.open",
    "stencil.open",
    "stencil.close",
    "stencil.search",
    "stencil.icon",
    "help.search",
    "help.topic",
    "spelling.check_text",
    "spelling.suggest",
    "dictionary.add_word",
    "dictionary.attach",
    "dictionary.clear",
    "dictionary.detach",
    "dictionary.new",
    "dictionary.remove_word",
    "dictionary.set_default",
    "dictionary.set_language",
    "language.add_dictionary",
    "language.remove_dictionary",
];

/// A command that only reads: it changes nothing and is not journaled.
const QUERIES: &[&str] = &[
    "app.version",
    "spelling.next",
    "spelling.check",
    "spelling.check_text",
    "spelling.suggest",
    "spelling.ignored",
    "dictionary.list",
    "dictionary.words",
    "language.dictionaries",
    "language.editing",
    "language.list",
    "language.at",
    "language.kinds",
    "document.list",
    "document.inspect",
    "document.properties",
    "document.next_formatting",
    "drawing.compare",
    "file.print_preview",
    "file.print_header_footer",
    "file.status",
    "file.check_compatibility",
    "shape.formatting",
    "shape.line_styles",
    "shape.vertices",
    "shape.quick_styles",
    "report.list",
    "text.settings",
    "text.copy",
    "stencil.list",
    "stencil.my_shapes",
    "stencil.search",
    "stencil.quick",
    "stencil.icon",
    "page.presets",
    "page.designs",
    "page.setup",
    "text.block",
    "theme.list",
    "theme.colors",
    "theme.preview",
    "theme.apply_to_new_shapes",
    "shape.placement",
    "shape.members",
    "shape.behavior",
    "shape.screen_tip",
    "shape.protection",
    "shape.connection_edges",
    "shape.controls",
    "template.list",
    "sample.list",
    "snap.settings",
    "snap.at",
    "guide.list",
    "layer.list",
    "container.styles",
    "container.info",
    "container.select_contents",
    "swimlane.info",
    "list.info",
    "hyperlink.list",
    "hyperlink.follow",
    "comment.list",
    "comment.next",
    "comment.previous",
    "comment.author",
    "shapedata.list",
    "shapedata.types",
    "shapedata.sets",
    "shape.actions",
    "review.check_accessibility",
    "process.issues",
    "process.rule_sets",
    "process.issue_shapes",
    "callout.styles",
    "callout.list",
    "text.field_choices",
    "text.field_sample",
    "window.settings",
    "autoconnect.settings",
    "page.layout",
    "page.routing",
    "page.ruler_grid_settings",
    "page.breaks",
    "page_breaks.settings",
    "orgchart.info",
    "orgchart.styles",
    "sheet.read",
    "sheet.cell",
    "sheet.sections",
    "sheet.evaluate",
    "connector.neighbour",
    "connector.path",
    "select.by_type",
    "select.by_region",
    "select.choices",
    "edit.find",
    "data_graphic.designs",
    "data_graphic.list",
    "data_graphic.fields",
    "data.sets",
    "data.rows",
    "data.preview",
    "data.refresh_status",
    "data.conflicts",
    "panel.inspect",
    "master.parts",
    "help.search",
    "help.topic",
    "help.topics",
];

/// Commands that change the document without being an undo step, with the reason. A command that is
/// neither here, in `QUERIES` nor in `undoable_samples` fails `every_command_undoes_exactly`.
#[rustfmt::skip] const EXCLUDED: &[(&str, &str)] = &[
    (
        "spelling.ignore",
        "the places Ignore passed over are the session's and not the drawing's, so it is no undo step; integration-tests/crates/engine/it/proof/proof_ignore.rs holds it",
    ),
    ("spelling.ignore_all", "the Ignore All list is the session's and not the drawing's, so it is no undo step; integration-tests/crates/engine/it/proof/proof_edits.rs holds it"),
    ("dictionary.add_word", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.remove_word", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.new", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.attach", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.detach", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.set_default", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.set_language", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("dictionary.clear", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("proofing.options", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("language.add_dictionary", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    ("language.remove_dictionary", "a setting of the person, not of a drawing, so it is no undo step; integration-tests/crates/engine/it/proof/proof_commands.rs holds it"),
    (
        "document.activate",
        "switches the document the other commands work on and changes none, so it is no undo step; integration-tests/crates/engine/it/session/side_documents.rs holds it",
    ),
    (
        "document.run",
        "runs another command in a document, whose undo step is that document's and not the call's; integration-tests/crates/engine/it/session/side_documents.rs holds it",
    ),
    (
        "master.edit",
        "opens a master window, a document of its own that becomes the active one, and changes the drawing in no way, so it is no undo step; integration-tests/crates/engine/it/master_window/master_window.rs holds it",
    ),
    (
        "master.close",
        "closes a master window, whose undo step is the owner's and is named Edit Master, made only by an update and not by the call as such; integration-tests/crates/engine/it/master_window/master_window.rs holds it",
    ),
    ("data.view", "the window state of the data sets is view state and no undo step; integration-tests/crates/engine/it/draw/data/data_link.rs holds it"),
    ("data.link", "needs a data set and shapes to link; integration-tests/crates/engine/it/draw/data/data_linking.rs holds its one undo step"),
    ("data.unlink", "needs a data set and shapes to link; integration-tests/crates/engine/it/draw/data/data_linking.rs holds its one undo step"),
    ("data.autolink", "needs a data set and shapes to link; integration-tests/crates/engine/it/draw/data/data_linking.rs holds its one undo step"),
    ("data.create_shapes", "needs a data set and shapes to link; integration-tests/crates/engine/it/draw/data/data_linking.rs holds its one undo step"),
    ("data.refresh", "needs a data set of a file on the disk; integration-tests/crates/engine/it/draw/data/data_refresh.rs holds its one undo step"),
    ("data.resolve", "needs a shape in conflict after a refresh of a file; integration-tests/crates/engine/it/draw/data/data_refresh.rs holds its one undo step"),
    (
        "edit.paste_external",
        "puts on a page what a window read from another program, which no command can give the session (Session::receive_clipboard); integration-tests/crates/engine/it/io/clipboard/external_command.rs holds its one undo step",
    ),
    (
        "file.new",
        "replaces the session's document and starts a fresh history; M0 has no save, so there is no saved state for undo to protect (revisit with file save)",
    ),
    (
        "file.open",
        "replaces the session's document and starts a fresh history, as file.new does; M2 has no save, so there is no saved state for undo to protect, and a file that cannot be opened leaves the open document as it is (revisit with file save)",
    ),
    (
        "file.save",
        "writes the file and marks the drawing saved; the document is not changed, so there is nothing to take back (undo after a save makes the drawing unsaved again)",
    ),
    ("file.save_as", "as file.save, to a path the caller gives: the document is not changed"),
    ("file.export", "writes a picture of one page to a path the caller gives; the document is not changed and no file of the drawing is written"),
    (
        "report.export",
        "writes the rows of a shape report to a CSV file at a path the caller gives; the document is not changed and no file of the drawing is written",
    ),
    (
        "file.print",
        "writes the sheets a print would take to a PDF at a path the caller gives; the document is not changed and no file of the drawing is written",
    ),
    (
        "stencil.open",
        "adds a stencil file to the session's open stencils, which are not part of the document or its history; a failed batch or command puts them back",
    ),
    (
        "stencil.close",
        "takes a stencil out of the session's open stencils: not part of the document or its history, and a drawing that took masters from it keeps them",
    ),
    (
        "stencil.new",
        "adds an empty stencil to the session's documents and open stencils, which are not part of the drawing or its history; a failed batch or command puts them back (integration-tests/crates/engine/it/stencil/store/stencil_edit.rs)",
    ),
    (
        "stencil.edit",
        "reads a stencil file as a document the session holds beside the drawing, or ends that; neither is part of the drawing's history (integration-tests/crates/engine/it/stencil/store/stencil_edit.rs)",
    ),
    (
        "stencil.save",
        "writes a stencil open for editing to its file: the drawing is not changed and its history is not touched (integration-tests/crates/engine/it/stencil/store/stencil_edit.rs)",
    ),
    (
        "stencil.save_as",
        "writes a stencil to a file the caller gives, and opens the copy of a stencil that cannot be changed: the drawing is not changed and its history is not touched (integration-tests/crates/engine/it/stencil/store/stencil_edit.rs)",
    ),
    (
        "master.add_to_my_shapes",
        "adds masters to a stencil of My Shapes: one that is open for editing takes them as a step of its own document, and any other file is written through the session's store; the drawing is not changed and its history is not touched (integration-tests/crates/engine/it/stencil/store/my_shapes.rs)",
    ),
    (
        "stencil.copy",
        "puts what a drop of each master would make on the session's clipboard; the document is not changed, so there is nothing to take back",
    ),
    (
        "text.update_fields",
        "works the text of the fields out again, and a call that finds every field showing what its row gives (the sweep's drawing has none) changes nothing and is no step; a call that changes a text is one undo step (integration-tests/crates/engine/it/draw/data/fields.rs)",
    ),
    ("edit.undo", "moves back along the history; the step it takes back is put again by edit.redo"),
    ("edit.redo", "moves forward along the history; the step it puts again is taken back by edit.undo"),
    ("edit.copy", "puts copies of shapes aside on the session's clipboard; the document is not changed, so there is nothing to take back"),
    (
        "edit.copy_drawio",
        "answers the shapes as a diagram's text for the system clipboard; the document and the session's copy are not changed, so there is nothing to take back",
    ),
    (
        "edit.copy_excalidraw",
        "answers the shapes as a scene's text for the system clipboard; the document and the session's copy are not changed, so there is nothing to take back",
    ),
    ("edit.copy_page_excalidraw", "answers a page as a scene's text for the system clipboard, as edit.copy_excalidraw answers shapes"),
    (
        "window.settings.set",
        "changes the drawing's window settings (grid, rulers, guides, connection points) and marks it unsaved, but is no undo step by the owner's ruling: undo and redo leave the settings alone",
    ),
    (
        "comment.markers",
        "turns the markers of the comments on or off (Show Markup) and marks the drawing unsaved, but is no undo step by the owner's ruling for the View settings: undo and redo leave the setting alone",
    ),
    (
        "autoconnect.set",
        "changes the drawing's AutoConnect box and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave the box alone",
    ),
    (
        "page_breaks.set",
        "changes the drawing's Page Breaks box (View, Show) and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave the box alone",
    ),
    (
        "stencil.add_quick",
        "changes the Quick Shapes of a stencil in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "stencil.remove_quick",
        "changes the Quick Shapes of a stencil in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "stencil.reset",
        "gives a stencil its own Quick Shapes back in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "snap.set",
        "changes the drawing's Snap and Glue options, Dynamic Grid and snap strengths and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave them alone",
    ),
];

/// Text with control characters, as a hostile caller sends for an id or a key: it must never come back
/// raw in an error message.
const HOSTILE_TEXT: &[&str] = &["\u{1b}[2Jevil\nline", "tab\there", "nul\0byte", "\u{7f}del", "\u{85}next line", "\r\n\r\n", "\u{202e}rtl override"];

/// The params of a call that changes nothing, for the commands whose own sample changes something each time it is run (a move by an amount, a turn by an angle). Every other
/// sample is run again as it stands, which is a call that changes nothing when the command sets and does not add (a format, a size, a name, a connector's end), and one that
/// changes something (a page more, a shape more) when it adds.
const CHANGE_NOTHING: &[(&str, &str)] = &[
    ("shape.move", r#"{"ids": [1], "dx": 0, "dy": 0}"#),
    ("shape.rotate", r#"{"ids": [1], "by": 0}"#),
    ("text.block_move", r#"{"id": 1, "dx": 0, "dy": 0}"#),
    ("text.block_rotate", r#"{"id": 1, "by": 0}"#),
    ("command.batch", r#"{"commands": [{"command": "page.rename", "params": {"id": 1, "name": "First"}}], "label": "Nothing"}"#),
];

/// The keys of an answer that count (or say) what the call changed: a command that changed nothing answers 0 for each, `false`, or an empty list.
const COUNTS_OF_CHANGES: &[&str] = &[
    "moved",
    "resized",
    "styled",
    "formatted",
    "rotated",
    "flipped",
    "changed",
    "changed_pages",
    "written",
    "reset",
    "pinned",
    "sized",
    "renamed",
    "cells_rewritten",
    "shapes_linked",
];

/// The ids every registered command has, in order.
const COMMAND_IDS: &[&str] = &[
    "app.version",
    "autoconnect.set",
    "autoconnect.settings",
    "calendar.configure",
    "callout.attach",
    "callout.detach",
    "callout.fields",
    "callout.insert",
    "callout.list",
    "callout.styles",
    "command.batch",
    "comment.add",
    "comment.author",
    "comment.delete",
    "comment.edit",
    "comment.list",
    "comment.markers",
    "comment.next",
    "comment.previous",
    "comment.reply",
    "connector.add",
    "connector.autoconnect",
    "connector.edit_path",
    "connector.line_jumps",
    "connector.neighbour",
    "connector.path",
    "connector.reconnect",
    "connector.reroute",
    "connector.reset",
    "connector.reverse_ends",
    "connector.style",
    "container.add",
    "container.add_member",
    "container.attach_edge",
    "container.auto_resize",
    "container.disband",
    "container.fit",
    "container.heading",
    "container.info",
    "container.lock",
    "container.margin",
    "container.select_contents",
    "container.style",
    "container.styles",
    "data.autolink",
    "data.columns",
    "data.configure_refresh",
    "data.conflicts",
    "data.create_shapes",
    "data.import",
    "data.link",
    "data.preview",
    "data.refresh",
    "data.refresh_status",
    "data.resolve",
    "data.rows",
    "data.set",
    "data.sets",
    "data.unlink",
    "data.view",
    "data_graphic.after_link",
    "data_graphic.apply",
    "data_graphic.define",
    "data_graphic.delete",
    "data_graphic.designs",
    "data_graphic.duplicate",
    "data_graphic.edit",
    "data_graphic.field",
    "data_graphic.fields",
    "data_graphic.item",
    "data_graphic.item_delete",
    "data_graphic.item_move",
    "data_graphic.legend",
    "data_graphic.list",
    "data_graphic.position",
    "data_graphic.remove",
    "data_graphic.rename",
    "dictionary.add_word",
    "dictionary.attach",
    "dictionary.clear",
    "dictionary.detach",
    "dictionary.list",
    "dictionary.new",
    "dictionary.remove_word",
    "dictionary.set_default",
    "dictionary.set_language",
    "dictionary.words",
    "document.activate",
    "document.inspect",
    "document.language",
    "document.list",
    "document.next_format",
    "document.next_formatting",
    "document.properties",
    "document.run",
    "document.set_properties",
    "document.sketch",
    "drawing.compare",
    "edit.copy",
    "edit.copy_drawio",
    "edit.copy_excalidraw",
    "edit.copy_page_excalidraw",
    "edit.cut",
    "edit.find",
    "edit.paste",
    "edit.paste_external",
    "edit.paste_hyperlink",
    "edit.redo",
    "edit.replace",
    "edit.undo",
    "file.check_compatibility",
    "file.export",
    "file.new",
    "file.open",
    "file.print",
    "file.print_header_footer",
    "file.print_preview",
    "file.save",
    "file.save_as",
    "file.set_print_header_footer",
    "file.status",
    "gantt.chart",
    "gantt.task",
    "garden.repeat",
    "guide.add",
    "guide.delete",
    "guide.list",
    "guide.move",
    "help.search",
    "help.topic",
    "help.topics",
    "hyperlink.add",
    "hyperlink.follow",
    "hyperlink.list",
    "hyperlink.set",
    "insert.picture",
    "language.add_dictionary",
    "language.at",
    "language.dictionaries",
    "language.editing",
    "language.kinds",
    "language.list",
    "language.remove_dictionary",
    "layer.add",
    "layer.assign",
    "layer.delete",
    "layer.list",
    "layer.set",
    "list.info",
    "list.insert",
    "list.reorder",
    "master.add_to_my_shapes",
    "master.alt_text",
    "master.close",
    "master.copy_to",
    "master.cut",
    "master.delete",
    "master.edit",
    "master.from_shapes",
    "master.move",
    "master.new",
    "master.parts",
    "master.paste",
    "master.properties",
    "master.rename",
    "orgchart.arrange",
    "orgchart.change_family",
    "orgchart.change_style",
    "orgchart.import",
    "orgchart.info",
    "orgchart.layout",
    "orgchart.link",
    "orgchart.picture_delete",
    "orgchart.picture_hide",
    "orgchart.picture_set",
    "orgchart.relayout",
    "orgchart.styles",
    "page.add",
    "page.alt_text",
    "page.auto_size",
    "page.avoid_page_breaks",
    "page.background",
    "page.breaks",
    "page.delete",
    "page.design_background",
    "page.design_background_color",
    "page.design_border",
    "page.design_title",
    "page.designs",
    "page.duplicate",
    "page.fit_to_drawing",
    "page.layout",
    "page.move",
    "page.orientation",
    "page.paper",
    "page.presets",
    "page.relayout",
    "page.rename",
    "page.routing",
    "page.ruler_grid",
    "page.ruler_grid_settings",
    "page.scale",
    "page.set_routing",
    "page.setup",
    "page.size",
    "page.spacing",
    "page.type",
    "page.units",
    "page_breaks.set",
    "page_breaks.settings",
    "panel.inspect",
    "process.check_diagram",
    "process.ignore_issue",
    "process.ignore_rule",
    "process.import_rules",
    "process.issue_shapes",
    "process.issues",
    "process.rule_set_enable",
    "process.rule_sets",
    "process.show_ignored",
    "process.stop_ignoring_issue",
    "process.stop_ignoring_rule",
    "proofing.options",
    "report.export",
    "report.list",
    "report.run",
    "review.check_accessibility",
    "sample.list",
    "select.by_region",
    "select.by_type",
    "select.choices",
    "shape.actions",
    "shape.add_to_group",
    "shape.align",
    "shape.allow_themes",
    "shape.alt_text",
    "shape.arc_eccentricity",
    "shape.array",
    "shape.autoalign",
    "shape.autoalign_space",
    "shape.autospace",
    "shape.behavior",
    "shape.bevel",
    "shape.change",
    "shape.close",
    "shape.combine",
    "shape.connection_edges",
    "shape.connection_points",
    "shape.controls",
    "shape.convert_to_group",
    "shape.delete",
    "shape.distribute",
    "shape.draw",
    "shape.drop",
    "shape.duplicate",
    "shape.fit_curve",
    "shape.flip",
    "shape.format",
    "shape.formatting",
    "shape.fragment",
    "shape.glow",
    "shape.gradient",
    "shape.group",
    "shape.intersect",
    "shape.join",
    "shape.line_styles",
    "shape.members",
    "shape.move",
    "shape.move_by",
    "shape.move_control",
    "shape.move_off_page_breaks",
    "shape.offset",
    "shape.order",
    "shape.pin",
    "shape.place",
    "shape.placement",
    "shape.protect",
    "shape.protection",
    "shape.quick_style",
    "shape.quick_styles",
    "shape.reflection",
    "shape.remove_from_group",
    "shape.remove_theme",
    "shape.rename",
    "shape.resize",
    "shape.restore_default_size",
    "shape.rotate",
    "shape.rotate_diagram",
    "shape.rotation_3d",
    "shape.run_action",
    "shape.screen_tip",
    "shape.segment_bend",
    "shape.set_behavior",
    "shape.set_end",
    "shape.set_length",
    "shape.set_screen_tip",
    "shape.set_text",
    "shape.shadow",
    "shape.size",
    "shape.sketch",
    "shape.soft_edges",
    "shape.subtract",
    "shape.transfer_page",
    "shape.trim",
    "shape.ungroup",
    "shape.union",
    "shape.update_alignment_box",
    "shape.vertex_add",
    "shape.vertex_delete",
    "shape.vertex_move",
    "shape.vertices",
    "shapedata.define",
    "shapedata.list",
    "shapedata.set",
    "shapedata.set_add",
    "shapedata.set_apply",
    "shapedata.set_define",
    "shapedata.set_delete",
    "shapedata.set_rename",
    "shapedata.sets",
    "shapedata.types",
    "sheet.add_row",
    "sheet.add_section",
    "sheet.cell",
    "sheet.delete_row",
    "sheet.delete_section",
    "sheet.evaluate",
    "sheet.read",
    "sheet.sections",
    "sheet.set_cell",
    "sheet.set_cells",
    "snap.at",
    "snap.set",
    "snap.settings",
    "spelling.change",
    "spelling.change_all",
    "spelling.check",
    "spelling.check_text",
    "spelling.delete",
    "spelling.delete_all",
    "spelling.ignore",
    "spelling.ignore_all",
    "spelling.ignored",
    "spelling.next",
    "spelling.suggest",
    "stencil.add_quick",
    "stencil.close",
    "stencil.copy",
    "stencil.edit",
    "stencil.icon",
    "stencil.list",
    "stencil.my_shapes",
    "stencil.new",
    "stencil.open",
    "stencil.quick",
    "stencil.remove_quick",
    "stencil.reset",
    "stencil.save",
    "stencil.save_as",
    "stencil.search",
    "style.rename",
    "swimlane.create",
    "swimlane.direction",
    "swimlane.info",
    "swimlane.insert",
    "swimlane.insert_phase",
    "swimlane.move",
    "swimlane.orientation",
    "swimlane.resize",
    "swimlane.rotate_label",
    "swimlane.style",
    "template.list",
    "text.block",
    "text.block_move",
    "text.block_resize",
    "text.block_rotate",
    "text.box",
    "text.copy",
    "text.field_choices",
    "text.field_sample",
    "text.format",
    "text.insert",
    "text.insert_field",
    "text.settings",
    "text.update_fields",
    "theme.apply",
    "theme.apply_to_new_shapes",
    "theme.color_set",
    "theme.colors",
    "theme.colors_delete",
    "theme.colors_duplicate",
    "theme.colors_edit",
    "theme.colors_new",
    "theme.connectors",
    "theme.effects",
    "theme.embellishment",
    "theme.list",
    "theme.preview",
    "theme.variant",
    "timeline.configure",
    "window.settings",
    "window.settings.set",
];

/// What `{}` does to a command in a session that has a document, both undo and redo steps and
/// nothing else special.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WithEmptyParams {
    Succeeds,
    NeedsParams,
    /// Refused as a failure, not as bad parameters: the command works on a file that this session's drawing does not have yet.
    NeedsAFile,
    /// Not enabled: it has nothing to work on yet (a paste with nothing on the clipboard).
    NothingYet,
    /// Refused as a failure: with no shapes named a copy takes the page's, and this session's page has none.
    NeedsShapes,
    /// Refused as a failure: it works on a master window, and the session has none open.
    NeedsAWindow,
}

pub(crate) fn setup_for(id: &str) -> Vec<(&'static str, Value)> {
    if let Some(setup) = early_setup(id) {
        return setup;
    }
    if let Some(setup) = setup::diagram_check_setup(id) {
        return setup;
    }
    if let Some(setup) = setup::shape_action_and_control_setup(id) {
        return setup;
    }
    if let Some(setup) = setup::garden_and_shape_data_setup(id) {
        return setup;
    }
    if let Some(setup) = setup::page_and_schedule_setup(id) {
        return setup;
    }
    let Some(mut setup) = setup::shape_base_setup(id) else {
        return Vec::new();
    };
    setup::extend_shape_setup(id, &mut setup);
    setup::extend_path_setup(id, &mut setup);
    setup::extend_text_and_connector_setup(id, &mut setup);
    setup
}

fn is_internal(e: &EngineError) -> bool {
    matches!(e, EngineError::Internal { .. })
}

#[test]
fn every_command_has_unique_id_and_doc() {
    let specs = command_specs();
    let mut seen = HashSet::new();
    for c in specs {
        assert!(seen.insert(c.id), "duplicate command id `{}`", c.id);
        assert!(!c.label.trim().is_empty(), "`{}` has no label", c.id);
        let segments: Vec<&str> = c.id.split('.').collect();
        assert!(
            // A word may hold `_` after its first letter: `shape.set_text` has one.
            segments.len() >= 2
                && segments
                    .iter()
                    .all(|s| s.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')),
            "`{}`: ids are dotted, namespaced words",
            c.id
        );
        assert!(c.menu.iter().all(|m| !m.trim().is_empty()), "`{}` has an empty menu name", c.id);
        assert!(c.shortcut.is_none_or(|s| !s.trim().is_empty()), "`{}` has an empty shortcut", c.id);
        if let Err(e) = param_keys(c.params) {
            panic!("`{}`: its params doc `{}` is not a list of `name: description` entries: {e}", c.id, c.params);
        }
        assert_eq!(find_command(c.id).map(|f| f.id), Some(c.id));
    }
    let mut ids: Vec<&str> = specs.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, COMMAND_IDS);
    assert!(find_command("no.such").is_none());
}

/// The keys the params documentation of command `id` names, in order.
pub(crate) fn keys(id: &str) -> Vec<&'static str> {
    param_keys(find_command(id).unwrap().params).unwrap()
}

/// The description of parameter `key` in the params documentation of command `id`.
fn parameter_note(id: &str, key: &str) -> &'static str {
    find_command(id)
        .unwrap()
        .params
        .split(';')
        .filter_map(|entry| entry.trim().split_once(':'))
        .find_map(|(name, note)| (name.trim() == key).then(|| note.trim()))
        .unwrap()
}

/// The whole-number range the params documentation of command `id` gives for parameter `key`.
fn whole_number_range(id: &str, key: &str) -> &'static str {
    parameter_note(id, key).split_once("whole number from ").unwrap().1.split(',').next().unwrap()
}

/// `page.units` takes the units and the page.
#[test]
fn the_params_doc_names_the_keys_of_page_units() {
    assert_eq!(keys("page.units"), ["units", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_setup_commands() {
    // Page setup: a page is `page`, left out the first that is not a background; the page list commands name theirs `id`.
    assert_eq!(keys("page.size"), ["preset", "width", "height", "origin_x", "origin_y", "page"]);
    assert_eq!(keys("page.orientation"), ["orientation", "page"]);
    assert_eq!(keys("page.scale"), ["preset", "paper", "paper_unit", "drawing", "drawing_unit", "page"]);
    assert_eq!(keys("page.paper"), ["preset", "kind", "orientation", "page"]);
    assert_eq!(keys("page.auto_size"), ["on", "page"]);
    assert_eq!(keys("page.fit_to_drawing"), ["page"]);
    assert_eq!(keys("page.setup"), ["page"]);
    assert_eq!(keys("page.delete"), ["id"]);
    assert_eq!(keys("page.move"), ["id", "to", "renumber"]);
    assert!(keys("page.presets").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_file_and_batch_commands() {
    assert_eq!(keys("page.add"), ["name", "like", "after", "background"]);
    assert_eq!(keys("page.duplicate"), ["id"]);
    // A page's type and background: the page is `page`, as in the page setup commands.
    assert_eq!(keys("page.type"), ["type", "page"]);
    assert_eq!(keys("page.background"), ["background", "page"]);
    assert_eq!(keys("page.rename"), ["id", "name"]);
    assert_eq!(keys("command.batch"), ["commands", "label"]);
    assert_eq!(keys("document.sketch"), ["on", "amount", "line", "fill", "weight"]);
    assert_eq!(keys("drawing.compare"), ["other", "this_is", "pages", "kinds", "formulas", "limit", "scope", "results"]);
    assert_eq!(keys("file.open"), ["path", "edit_template", "as_copy"]);
    assert_eq!(keys("file.save_as"), ["path", "force", "drop_macros", "drop_objects", "compressed", "page"]);
    assert_eq!(keys("file.save"), ["force"]);
    assert_eq!(keys("file.check_compatibility"), ["path", "drop_macros", "drop_objects", "force"]);
    assert_eq!(keys("file.export"), ["path", "page", "pages", "title", "details", "dpi", "text", "transparent", "compressed"]);
    assert_eq!(keys("report.export"), ["report", "path", "scope", "page", "separator"]);
    assert_eq!(keys("file.print"), ["path", "page", "text", "color", "scope", "view", "shapes", "from", "to"]);
    assert_eq!(keys("file.print_preview"), ["page", "scope", "view", "shapes", "from", "to"]);
    assert!(keys("file.print_header_footer").is_empty());
    assert_eq!(
        keys("file.set_print_header_footer"),
        [
            "header_left",
            "header_center",
            "header_right",
            "footer_left",
            "footer_center",
            "footer_right",
            "header_margin",
            "footer_margin",
            "font_family",
            "font_points",
            "bold",
            "italic",
            "color"
        ]
    );
    assert_eq!(keys("file.new"), ["template", "units", "variant", "wizard", "sample"]);
    assert_eq!(keys("stencil.list"), ["page", "document"]);
    // The master list.
    assert_eq!(keys("master.rename"), ["stencil", "master", "name"]);
    assert_eq!(keys("master.delete"), ["stencil", "masters"]);
    assert_eq!(keys("shape.actions"), ["id", "page"]);
    assert_eq!(keys("shape.run_action"), ["id", "row", "page"]);
    assert_eq!(keys("shape.restore_default_size"), ["id", "page"]);
    for id in ["app.version", "document.inspect", "file.status", "edit.undo", "edit.redo"] {
        assert!(keys(id).is_empty(), "{id}");
    }
}

#[test]
fn the_params_docs_name_the_keys_of_the_commands_that_put_masters_into_stencils() {
    assert_eq!(keys("master.new"), ["stencil", "name", "prompt", "keywords", "icon_size", "align_name", "match_by_name"]);
    assert_eq!(keys("master.from_shapes"), ["stencil", "page", "shapes", "name", "at"]);
    assert_eq!(keys("master.copy_to"), ["from", "masters", "stencil", "at"]);
    assert_eq!(keys("master.cut"), ["stencil", "masters"]);
    assert_eq!(keys("master.paste"), ["stencil", "at"]);
    assert_eq!(keys("master.move"), ["stencil", "masters", "to"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_master_window_commands() {
    assert_eq!(keys("master.edit"), ["stencil", "master"]);
    assert_eq!(keys("master.close"), ["update", "document"]);
    assert_eq!(keys("master.properties"), ["stencil", "master", "name", "prompt", "keywords", "icon_size", "align_name", "match_by_name"]);
    assert!(keys("master.parts").is_empty());
}

#[test]
fn master_new_and_master_properties_give_the_same_icon_size_and_align_name_ranges() {
    for key in ["icon_size", "align_name"] {
        assert_eq!(whole_number_range("master.new", key), whole_number_range("master.properties", key), "`{key}`");
    }
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_and_connector_commands() {
    // The editing commands keep the names of the table; `page` is optional on all but `shape.drop`.
    assert_eq!(keys("shape.drop"), ["master", "stencil", "page", "x", "y", "snap", "into_group"]);
    assert_eq!(keys("shape.move"), ["ids", "dx", "dy", "page", "keys", "snap", "into_group"]);
    assert_eq!(keys("shape.resize"), ["id", "ids", "x", "y", "width", "height", "page", "snap"]);
    assert_eq!(keys("shape.delete"), ["ids", "connectors", "page"]);
    assert_eq!(keys("shape.screen_tip"), ["id", "page"]);
    assert_eq!(keys("shape.set_screen_tip"), ["id", "text", "page"]);
    assert_eq!(keys("shape.set_text"), ["id", "text", "start", "end", "page"]);
    assert_eq!(keys("connector.add"), ["from", "to", "page", "snap", "context"]);
    assert_eq!(keys("connector.reconnect"), ["id", "end", "target", "page", "snap"]);
    assert_eq!(keys("connector.reverse_ends"), ["id", "ids", "page"]);
    // The routing styles with a direction and the route a connector has.
    assert_eq!(keys("connector.style"), ["style", "direction", "ids", "page"]);
    assert_eq!(keys("connector.path"), ["id", "page"]);
    assert_eq!(keys("page.routing"), ["page"]);
    // Ruler & Grid: the dialog's five fields on each axis, and the page.
    assert_eq!(keys("page.ruler_grid_settings"), ["page"]);
    assert_eq!(
        keys("page.ruler_grid"),
        [
            "grid_x",
            "grid_y",
            "min_spacing_x",
            "min_spacing_y",
            "grid_origin_x",
            "grid_origin_y",
            "subdivisions_x",
            "subdivisions_y",
            "ruler_zero_x",
            "ruler_zero_y",
            "page"
        ]
    );
    assert_eq!(
        keys("page.set_routing"),
        [
            "style",
            "direction",
            "separate",
            "overlap",
            "appearance",
            "plow",
            "split",
            "between_shapes",
            "shape_size",
            "connector_to_connector",
            "connector_to_shape",
            "page"
        ]
    );
}

#[test]
fn the_params_docs_name_the_keys_of_the_effect_commands() {
    // The five effects beside the shadow; the four a theme answers take `theme`.
    assert_eq!(keys("shape.reflection"), ["ids", "page", "preset", "transparency", "size", "blur", "distance", "theme"]);
    assert_eq!(keys("shape.glow"), ["ids", "page", "preset", "colour", "size", "transparency", "theme"]);
    assert_eq!(keys("shape.soft_edges"), ["ids", "page", "preset", "size", "theme"]);
    assert_eq!(
        keys("shape.bevel"),
        [
            "ids",
            "page",
            "top",
            "top_width",
            "top_height",
            "bottom",
            "bottom_width",
            "bottom_height",
            "depth_colour",
            "depth_size",
            "contour_colour",
            "contour_size",
            "material",
            "lighting",
            "lighting_angle",
            "reset",
            "theme"
        ]
    );
    assert_eq!(keys("shape.rotation_3d"), ["ids", "page", "preset", "x", "y", "z", "perspective", "keep_text_flat", "distance_from_ground", "reset"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_sketch_command() {
    assert_eq!(keys("shape.sketch"), ["ids", "page", "on", "amount", "line", "fill", "weight", "seed", "new_seed", "only", "theme", "from_style"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_array_and_move_commands() {
    assert_eq!(keys("shape.array"), ["ids", "rows", "row_spacing", "columns", "column_spacing", "between", "match_rotation", "page"]);
    assert_eq!(keys("shape.move_by"), ["ids", "dx", "dy", "distance", "angle", "duplicate", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_distribute_commands() {
    assert_eq!(keys("shape.distribute"), ["ids", "how", "guides", "label", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_arrange_and_format_commands() {
    params::assert_arrange_command_keys();
    params::assert_format_command_keys();
    params::assert_format_effect_and_text_command_keys();
    params::assert_insert_tab_command_keys();
    params::assert_shape_data_command_keys();
    params::assert_callout_command_keys();
}

/// The language commands.
#[test]
fn the_params_docs_name_the_keys_of_the_language_commands() {
    assert_eq!(keys("document.language"), ["language"]);
    assert_eq!(keys("language.editing"), ["languages"]);
    assert_eq!(keys("language.list"), ["filter", "in_document"]);
    assert_eq!(keys("language.at"), ["ids", "page", "start", "end"]);
    assert!(keys("language.kinds").is_empty());
}

/// The spelling check's commands.
#[test]
fn the_params_docs_name_the_keys_of_the_spelling_commands() {
    assert_eq!(keys("spelling.next"), ["from", "until", "budget", "suggestions"]);
    assert_eq!(keys("spelling.check"), ["ids", "page", "max", "budget", "from", "suggestions"]);
    assert_eq!(keys("spelling.check_text"), ["text", "language", "spans", "suggestions"]);
    assert_eq!(keys("spelling.suggest"), ["word", "language", "max"]);
    assert_eq!(keys("spelling.change"), ["page", "id", "start", "end", "word", "to"]);
    assert_eq!(keys("spelling.change_all"), ["word", "to", "language", "resume", "until"]);
    assert_eq!(keys("spelling.delete"), ["page", "id", "start", "end", "word"]);
    assert_eq!(keys("spelling.delete_all"), ["word", "resume", "until"]);
    assert_eq!(keys("spelling.ignore"), ["page", "id", "nth", "start", "end", "word"]);
    assert_eq!(keys("spelling.ignore_all"), ["word"]);
    assert!(keys("spelling.ignored").is_empty());
    assert_eq!(
        keys("proofing.options"),
        ["check_as_you_type", "hide_errors", "ignore_uppercase", "ignore_numbers", "ignore_internet", "flag_repeated", "main_dictionary_only"]
    );
    assert!(keys("dictionary.list").is_empty());
    assert_eq!(keys("dictionary.words"), ["dictionary"]);
    assert_eq!(keys("dictionary.add_word"), ["word", "dictionary"]);
    assert_eq!(keys("dictionary.remove_word"), ["word", "dictionary"]);
    assert_eq!(keys("dictionary.new"), ["name", "language"]);
    assert_eq!(keys("dictionary.attach"), ["file", "language"]);
    assert_eq!(keys("dictionary.detach"), ["dictionary"]);
    assert_eq!(keys("dictionary.set_default"), ["dictionary"]);
    assert_eq!(keys("dictionary.set_language"), ["dictionary", "language"]);
    assert_eq!(keys("dictionary.clear"), ["dictionary"]);
    assert!(keys("language.dictionaries").is_empty());
    assert_eq!(keys("language.add_dictionary"), ["aff", "dic", "file", "language"]);
    assert_eq!(keys("language.remove_dictionary"), ["language"]);
}

/// The data sets.
#[test]
fn the_params_docs_name_the_keys_of_the_data_set_commands() {
    const FILE: [&str; 12] =
        ["kind", "path", "bytes", "selection", "named_range", "headers", "delimiter", "encoding", "columns", "filter", "key", "name"];
    assert_eq!(keys("data.import"), [&FILE[..], &["quick_link", "page"]].concat());
    assert_eq!(keys("data.preview"), [&FILE[..], &["count"]].concat());
    assert!(keys("data.sets").is_empty());
    assert_eq!(keys("data.rows"), ["set", "from", "count"]);
    assert_eq!(keys("data.set"), ["set", "rename", "remove", "replace_links"]);
    assert_eq!(
        keys("data.columns"),
        ["set", "column", "display_name", "reset_name", "visible", "order", "width", "type", "unit", "currency", "calendar", "lang_id", "hyperlink"]
    );
    assert_eq!(keys("data.view"), ["order", "active", "sort", "refresh_on_open"]);
}

/// Refreshing linked data.
#[test]
fn the_params_docs_name_the_keys_of_the_data_refresh_commands() {
    assert_eq!(keys("data.refresh"), ["sets", "trust", "bytes", "autolink", "page"]);
    assert_eq!(keys("data.configure_refresh"), ["set", "interval", "overwrite", "key", "source"]);
    assert!(keys("data.refresh_status").is_empty());
    assert_eq!(keys("data.conflicts"), ["set"]);
    assert_eq!(keys("data.resolve"), ["set", "action", "shape", "page", "shapes", "row"]);
}

/// Linking rows to shapes.
#[test]
fn the_params_docs_name_the_keys_of_the_data_linking_commands() {
    assert_eq!(keys("data.link"), ["set", "row", "shapes", "replace", "page"]);
    assert_eq!(keys("data.unlink"), ["shapes", "rows", "set", "page"]);
    assert_eq!(keys("data.autolink"), ["set", "rules", "shapes", "replace", "page"]);
    assert_eq!(keys("data.create_shapes"), ["set", "rows", "master", "stencil", "at", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_data_set_commands() {
    assert!(keys("shapedata.sets").is_empty());
    assert_eq!(keys("shapedata.set_add"), ["name", "source", "shape", "from", "page"]);
    assert_eq!(keys("shapedata.set_rename"), ["name", "to"]);
    assert_eq!(keys("shapedata.set_define"), ["name", "fields"]);
    assert_eq!(keys("shapedata.set_delete"), ["name"]);
    assert_eq!(keys("shapedata.set_apply"), ["sets", "ids", "masters", "remove_existing", "page"]);
}

#[test]
fn the_params_doc_names_the_keys_of_the_data_callout_command() {
    assert_eq!(keys("callout.fields"), ["id", "page", "rows", "separator", "labels"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_auto_align_commands() {
    assert_eq!(keys("shape.autoalign"), ["ids", "page"]);
    assert_eq!(keys("shape.autoalign_space"), ["ids", "horizontal", "vertical", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_control_handle_commands() {
    // The control handles.
    assert_eq!(keys("shape.controls"), ["id", "page"]);
    assert_eq!(keys("shape.move_control"), ["id", "row", "x", "y", "dx", "dy", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_my_shapes_commands() {
    assert!(keys("stencil.my_shapes").is_empty());
    assert_eq!(keys("master.add_to_my_shapes"), ["stencil", "masters", "to"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_template_commands() {
    // File > New uses the catalogue list, with an optional search query.
    assert_eq!(keys("template.list"), ["query"]);
    assert!(keys("sample.list").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_text_box_and_text_block_commands() {
    // The Text tool's commands: the box is placed by its centre as `shape.drop` places a shape; the block commands name one shape by `id`.
    assert_eq!(keys("text.box"), ["page", "x", "y", "width", "height", "text", "vertical"]);
    // The drawing tools; `begin` and `end` glue the ends of a drawn line.
    assert_eq!(keys("shape.draw"), ["page", "tool", "points", "shift", "tolerance", "smoothing", "continue", "vertex", "close", "begin", "end"]);
    assert_eq!(keys("shape.close"), ["id", "page"]);
    // Edit Points.
    assert_eq!(keys("shape.vertices"), ["id", "page"]);
    assert_eq!(keys("shape.vertex_move"), ["id", "section", "row", "x", "y", "page"]);
    assert_eq!(keys("shape.vertex_add"), ["id", "x", "y", "section", "reach", "page"]);
    assert_eq!(keys("shape.vertex_delete"), ["id", "section", "row", "page"]);
    assert_eq!(keys("shape.segment_bend"), ["id", "section", "row", "x", "y", "reach", "page"]);
    assert_eq!(keys("shape.arc_eccentricity"), ["id", "section", "row", "angle", "ratio", "page"]);
    // Select by Type, Area Select and Lasso Select.
    assert_eq!(keys("select.by_type"), ["types", "roles", "layers", "page"]);
    assert_eq!(keys("select.by_region"), ["polygon", "rect", "partial", "page"]);
    assert_eq!(keys("select.choices"), ["page"]);
    assert_eq!(keys("text.block"), ["id", "page"]);
    assert_eq!(keys("text.block_move"), ["id", "dx", "dy", "page"]);
    assert_eq!(keys("text.block_resize"), ["id", "x", "y", "width", "height", "page"]);
    assert_eq!(keys("text.block_rotate"), ["id", "angle", "by", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_theme_commands() {
    // The Design tab's Themes and Variants galleries: a page is `page`, as in the page setup commands, and `scope` widens it to every page.
    assert_eq!(keys("theme.list"), ["page"]);
    assert_eq!(keys("theme.apply"), ["theme", "variant", "scope", "page"]);
    assert_eq!(keys("theme.variant"), ["variant", "colors", "styles", "scope", "page"]);
    // The palette of a page's theme and the preview of a theme or a variant on a copy.
    assert_eq!(keys("theme.colors"), ["page"]);
    assert_eq!(keys("theme.colors_new"), ["name", "colors", "scope", "page"]);
    assert_eq!(keys("theme.colors_edit"), ["name", "colors", "new_name"]);
    assert_eq!(keys("theme.colors_duplicate"), ["name"]);
    assert_eq!(keys("theme.colors_delete"), ["name"]);
    // A colour set goes to pages as a theme does, and the preview takes one too.
    assert_eq!(keys("theme.color_set"), ["set", "scope", "page"]);
    // The effects or the connectors of a scheme go to pages as a theme does, and the preview takes either.
    assert_eq!(keys("theme.effects"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.connectors"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.embellishment"), ["level", "scope", "page"]);
    assert_eq!(keys("theme.apply_to_new_shapes"), ["on"]);
    assert_eq!(keys("theme.preview"), ["theme", "variant", "colors", "styles", "color_set", "effects", "connectors", "scope", "page", "ids"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_size_and_position_commands() {
    // The Size & Position window's commands: the shapes are `ids` where several can be given one thing, `id` for a line; `page` last.
    assert_eq!(keys("shape.pin"), ["ids", "at", "page"]);
    assert_eq!(keys("shape.place"), ["ids", "x", "y", "page", "snap"]);
    assert_eq!(keys("shape.size"), ["ids", "width", "height", "page"]);
    assert_eq!(keys("shape.set_end"), ["id", "end", "x", "y", "page"]);
    assert_eq!(keys("shape.set_length"), ["id", "length", "page"]);
    assert_eq!(keys("shape.placement"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_behavior_commands() {
    // The Behavior dialog's Placement tab: the shapes are `ids`, each box of the tab a key, `page` last.
    assert_eq!(keys("shape.behavior"), ["ids", "page"]);
    assert_eq!(
        keys("shape.set_behavior"),
        [
            "ids",
            "placement",
            "route_through_x",
            "route_through_y",
            "do_not_move",
            "allow_on_top",
            "plow",
            "show_handles",
            "show_control_handles",
            "show_box",
            "in_group",
            "can_be_split",
            "splits",
            "non_printing",
            "joins_groups",
            "select",
            "own_content",
            "edit_group_text",
            "snap_to_members",
            "takes_drops",
            "page"
        ]
    );
}

#[test]
fn the_params_docs_name_the_keys_of_the_protection_commands() {
    // The Protection dialog: the shapes are `ids`, the locks one object, `page` last.
    assert_eq!(keys("shape.protection"), ["ids", "page"]);
    assert_eq!(keys("shape.protect"), ["ids", "locks", "page"]);
    assert_eq!(keys("shape.allow_themes"), ["ids", "allow", "page"]);
    assert_eq!(keys("shape.remove_theme"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_connection_point_commands() {
    // The shapes are `id` or `ids`, then the page and the minimum distance between points.
    assert_eq!(keys("shape.connection_edges"), ["id", "ids", "page", "min_gap"]);
    // The shapes, what to do, which edge (by number or by a place with its reach), then the page and the minimum distance.
    assert_eq!(keys("shape.connection_points"), ["id", "ids", "action", "edge", "at", "reach", "page", "min_gap"]);
}

#[test]
fn every_command_with_empty_params() {
    let table_ids: Vec<&str> = EMPTY_PARAMS.iter().map(|(id, _)| *id).collect();
    let registered: Vec<&str> = command_specs().iter().map(|c| c.id).collect();
    for id in &registered {
        assert!(table_ids.contains(id), "`{id}` is not in EMPTY_PARAMS: say what `{{}}` does to it");
    }
    for id in &table_ids {
        assert!(registered.contains(id), "`{id}` is in EMPTY_PARAMS but no such command is registered");
    }

    let mut failures = vec![];
    for (id, expected) in EMPTY_PARAMS {
        for params in [json!({}), Value::Null] {
            let mut s = rich_session();
            let before = snapshot(&s);
            let r = s.execute(id, &params);
            match (expected, &r) {
                (WithEmptyParams::Succeeds, Ok(_)) => {}
                (WithEmptyParams::NeedsParams, Err(EngineError::BadParams { .. }))
                | (WithEmptyParams::NeedsAFile | WithEmptyParams::NeedsShapes | WithEmptyParams::NeedsAWindow, Err(EngineError::Failed { .. }))
                | (WithEmptyParams::NothingYet, Err(EngineError::Disabled { .. })) => {
                    if snapshot(&s) != before {
                        failures.push(format!("{id} {params}: failed but changed the session"));
                    }
                }
                _ => failures.push(format!("{id} {params}: expected {expected:?}, got {r:?}")),
            }
            if s.panics_caught() != 0 {
                failures.push(format!("{id} {params}: caught a panic"));
            }
            if let Err(e) = check_session(&s) {
                failures.push(format!("{id} {params}: {e}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_command_without_a_document() {
    let mut failures = vec![];
    for c in command_specs() {
        let mut s = Session::isolated();
        let runs = RUNS_WITHOUT_A_DOCUMENT.contains(&c.id);
        let info = s.commands().into_iter().find(|i| i.id == c.id).unwrap();
        let r = s.execute(c.id, &json!({}));
        if NEEDS_PARAMS_WITHOUT_A_DOCUMENT.contains(&c.id) {
            // Enabled, and `{}` is refused for what it lacks: not a refusal for having no document.
            if !info.enabled || !matches!(r, Err(EngineError::BadParams { .. })) || snapshot(&s) != snapshot(&Session::isolated()) {
                failures.push(format!("{}: expected an enabled command that needs params and changes nothing, got {r:?} ({info:?})", c.id));
            }
            continue;
        }
        match (&r, runs) {
            (Ok(_), true) => {
                if !info.enabled {
                    failures.push(format!("{}: ran without a document but is listed as disabled", c.id));
                }
            }
            (Err(EngineError::Disabled { cmd, reason }), false) => {
                if cmd != c.id || info.enabled || info.disabled_reason.as_deref() != Some(reason.as_str()) {
                    failures.push(format!("{}: the error ({cmd}, {reason}) and the command list ({info:?}) disagree", c.id));
                }
                if snapshot(&s) != snapshot(&Session::isolated()) {
                    failures.push(format!("{}: refused but changed the session", c.id));
                }
            }
            _ => failures.push(format!("{}: {} to run without a document, got {r:?}", c.id, if runs { "expected" } else { "not expected" })),
        }
        if s.panics_caught() != 0 {
            failures.push(format!("{}: caught a panic", c.id));
        }
        if let Err(e) = check_session(&s) {
            failures.push(format!("{}: {e}", c.id));
        }
    }
    for id in RUNS_WITHOUT_A_DOCUMENT {
        assert!(find_command(id).is_some(), "`{id}` is in RUNS_WITHOUT_A_DOCUMENT but no such command is registered");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Hostile parameters for a command: not an object, an unknown key, then each documented key set to
/// each junk value, and all of them at once.
fn junk_params(doc: &str) -> Vec<Value> {
    let keys = param_keys(doc).unwrap();
    let junk = junk_values();
    let mut out = vec![Value::Null, json!([]), json!("str"), json!(42), json!({"unknownKey": 1}), json!({"": 1})];
    // Keys made of control characters: they come back in "unknown parameter" errors.
    for key in HOSTILE_TEXT {
        out.push(json!({ *key: 1 }));
    }
    for key in &keys {
        for v in &junk {
            out.push(json!({ *key: v.clone() }));
        }
    }
    if !keys.is_empty() {
        for v in &junk {
            out.push(Value::Object(keys.iter().map(|k| ((*k).to_owned(), v.clone())).collect()));
        }
    }
    out
}

/// Junk inside `command.batch`'s structure, which the plain junk values do not reach.
fn junk_batches() -> Vec<Value> {
    let step = |command: &str, params: Value| json!({"command": command, "params": params});
    vec![
        json!({"commands": [step("command.batch", json!({"commands": []}))]}),
        json!({"commands": [step("page.add", json!({})), step("command.batch", json!({"commands": [step("page.add", json!({}))]}))]}),
        json!({"commands": [{"command": 5}]}),
        json!({"commands": [{"command": "page.add", "params": [1]}]}),
        json!({"commands": [{"command": "page.add", "params": "x"}]}),
        json!({"commands": [{"command": "page.add", "extra": 1}]}),
        json!({"commands": [null, 1, "x", [], {}]}),
        json!({"commands": [step("page.rename", json!({"id": u64::MAX, "name": "x"}))]}),
        json!({"commands": [step("edit.undo", json!({})), step("file.new", json!({}))]}),
        json!({"commands": vec![step("app.version", json!({})); 10_000]}),
        json!({"commands": vec![step("page.add", json!({})); 300]}),
        json!({"commands": vec![step("page.add", json!({"name": "x".repeat(300)})); 3]}),
        // Control characters in a step's command, in a key of its params and in a key of the step.
        json!({"commands": [step(HOSTILE_TEXT[0], json!({}))]}),
        json!({"commands": [step("page.add", json!({}) ), step("page.add", json!({ HOSTILE_TEXT[0]: 1 }))]}),
        json!({"commands": [{"command": "page.add", HOSTILE_TEXT[3]: 1}]}),
        json!({"commands": [step(&format!("{}{}", HOSTILE_TEXT[0].repeat(50), "z".repeat(5000)), json!({}))]}),
    ]
}

#[test]
fn every_command_with_junk_params() {
    type Make = fn() -> Session;
    let states: [(&str, Make); 3] =
        [("no document", Session::isolated), ("a blank document", blank_session), ("history to undo and redo", rich_session)];
    let mut failures = vec![];
    let mut calls = 0usize;
    for (state, make) in states {
        for c in command_specs() {
            let mut cases = junk_params(c.params);
            if c.id == "command.batch" {
                cases.extend(junk_batches());
            }
            for params in cases {
                calls += 1;
                let mut s = make();
                let before = snapshot(&s);
                let r = s.execute(c.id, &params);
                let at = || format!("{} [{state}] {}", c.id, params.to_string().chars().take(120).collect::<String>());
                if let Err(e) = &r
                    && e.to_string().chars().any(char::is_control)
                {
                    failures.push(format!("{}: the error text holds a control character: {:?}", at(), e.to_string()));
                }
                match &r {
                    Err(e) if is_internal(e) => failures.push(format!("{}: PANIC caught: {e}", at())),
                    Err(EngineError::UnknownCommand(_)) => failures.push(format!("{}: the command was not found", at())),
                    Err(_) if snapshot(&s) != before => failures.push(format!("{}: failed but changed the session", at())),
                    Ok(_) if QUERIES.contains(&c.id) && snapshot(&s) != before => failures.push(format!("{}: a query changed the session", at())),
                    _ => {}
                }
                if s.panics_caught() != 0 {
                    failures.push(format!("{}: caught a panic", at()));
                }
                if let Err(e) = check_session(&s) {
                    failures.push(format!("{}: {e}", at()));
                }
            }
        }
    }
    assert!(calls > 500, "only {calls} calls: the sweep has gone thin");
    failures.sort();
    failures.dedup();
    assert!(
        failures.is_empty(),
        "{} failures (of {calls} calls):\n{}",
        failures.len(),
        failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// The model a command made survives DiaCraft's own format: each sample is run in its session, the drawing is saved as `.diacraft`
/// and opened in a session of its own, and the model after the reopen is the model saved, for a second save of it too. A command whose result the format could not hold would be a drawing that
/// is lost the first time it is saved.
#[test]
fn every_commands_result_survives_a_diacraft_save_and_reopen() {
    let _declared = declared_default_size();
    let dir = crate::support::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    for (k, (id, params)) in samples.into_iter().enumerate() {
        let mut s = session_with_history();
        set_up(&mut s, id);
        run(&mut s, id, params.clone());
        let first = dir.path(&format!("c{k}.diacraft"));
        // Every Save As writes its time: both saves below read one pinned clock.
        s.pin_clock(Some(crate::support::native_common::PINNED));
        run(&mut s, "file.save_as", json!({ "path": first }));
        let mut again = Session::isolated();
        again.pin_clock(Some(crate::support::native_common::PINNED));
        run(&mut again, "file.open", json!({ "path": first }));
        assert!(s.document() == again.document(), "after `{id}` {params}: the model read back is not the model saved");
        check_session(&again).unwrap_or_else(|e| panic!("after `{id}` {params}: {e}"));
        // The reopened drawing saves as the same file, and its second generation is the same model.
        let second = dir.path(&format!("d{k}.diacraft"));
        run(&mut again, "file.save_as", json!({ "path": second }));
        assert!(
            dir.read(&format!("c{k}.diacraft")) == dir.read(&format!("d{k}.diacraft")),
            "after `{id}` {params}: the save after a reopen is another file"
        );
    }
}

/// **Saving as both foreign formats.** The result of every undoable command is saved as **both foreign formats** and read back through the real readers, and then
/// **across**: the VSDX file is opened and saved as an `.odg`, the `.odg` is opened and saved as a VSDX type. Each save answers the `carried` field, and **none is refused** but for one thing the
/// target cannot represent, refused in words with nothing written: a text on a position's picture. A background page is written as a master page.
#[test]
fn every_commands_result_saves_as_both_foreign_formats_and_reads_back() {
    let _declared = declared_default_size();
    let dir = crate::support::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    let made = |id: &str, params: &Value| {
        let mut s = session_with_history();
        set_up(&mut s, id);
        run(&mut s, id, params.clone());
        s
    };
    let vsdx_ok = |name: &str, what: &str| {
        diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default())
            .unwrap_or_else(|e| panic!("{what}: the VSDX file does not read: {e}"));
    };
    let odg_ok = |name: &str, what: &str| {
        diacraft_odg::read(&dir.read(name), &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("{what}: the .odg does not read: {e}"));
    };
    let mut refused: Vec<String> = Vec::new();
    for (k, (id, params)) in samples.into_iter().enumerate() {
        let what = format!("after `{id}` {params}");
        // From the drawing to a VSDX type, and across to an `.odg`.
        let mut s = made(id, &params);
        run(&mut s, "file.save_as", json!({ "path": dir.path(&format!("v{k}.vsdx")) }));
        vsdx_ok(&format!("v{k}.vsdx"), &what);
        match s.execute("file.save_as", &json!({ "path": dir.path(&format!("v{k}-across.odg")) })) {
            Ok(out) => {
                assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                odg_ok(&format!("v{k}-across.odg"), &what);
            }
            Err(e) => refused.push(format!("{what}: VSDX to .odg: {e}")),
        }
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e}"));
        // From the drawing to an `.odg`, and across to a VSDX type.
        let mut t = made(id, &params);
        match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}.odg")) })) {
            Ok(_) => {
                odg_ok(&format!("o{k}.odg"), &what);
                match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}-across.vsdx")) })) {
                    Ok(out) => {
                        assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                        vsdx_ok(&format!("o{k}-across.vsdx"), &what);
                    }
                    Err(e) => refused.push(format!("{what}: .odg to VSDX: {e}")),
                }
            }
            Err(e) => refused.push(format!("{what}: to .odg: {e}")),
        }
        check_session(&t).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    // A refusal is for a position that holds a picture: an `.odg` has no place for the text of a picture frame, and the words say so.
    assert!(
        refused.iter().all(|r| r.contains("Nothing was written") && r.contains("`orgchart.picture_") && r.contains("a text on a picture")),
        "{} saves were refused, and not every one for a position's picture, in words:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

#[test]
fn every_command_undoes_exactly() {
    let _declared = declared_default_size();
    let samples = undoable_samples();
    let undoable: Vec<&str> = samples.iter().map(|(id, _)| *id).collect();

    // Every command is looked at: it is undoable (and checked below), a query, or excluded with a reason.
    for c in command_specs() {
        let kinds = [undoable.contains(&c.id), QUERIES.contains(&c.id), EXCLUDED.iter().any(|(id, _)| *id == c.id)];
        assert_eq!(
            kinds.iter().filter(|k| **k).count(),
            1,
            "command `{}` is {} of undoable_samples, QUERIES and EXCLUDED: a command that changes the document goes in undoable_samples \
             with params that succeed, one that only reads goes in QUERIES, and one that cannot be undone goes in EXCLUDED with the reason",
            c.id,
            if kinds.iter().any(|k| *k) { "in more than one" } else { "in none" },
        );
        assert_eq!(c.journal, !QUERIES.contains(&c.id), "`{}`: queries are not journaled, everything else is", c.id);
    }
    for id in QUERIES.iter().copied().chain(EXCLUDED.iter().map(|(id, _)| *id)).chain(undoable.iter().copied()) {
        assert!(find_command(id).is_some(), "`{id}` is listed in the undo sweep but no such command is registered");
    }
    for (id, reason) in EXCLUDED {
        assert!(reason.split_whitespace().count() >= 5, "`{id}` is excluded without a real reason: {reason:?}");
    }

    // A query changes nothing. One that asks about shapes is given the shapes the editing commands start from (1 and 2, and the connector 3).
    for id in QUERIES {
        // A query that needs params or a file of the drawing's own is normally run where its own tests are (`stencil_open.rs`, `save_check_before.rs`); `list.info` is given its list and id below.
        let skipped = EMPTY_PARAMS
            .iter()
            .any(|(i, expected)| i == id && matches!(expected, WithEmptyParams::NeedsParams | WithEmptyParams::NeedsAFile) && *i != "list.info");
        if skipped {
            continue;
        }
        let mut s = rich_session();
        set_up(&mut s, id);
        let before = snapshot(&s);
        let params = match *id {
            "data.rows" => json!({"set": 1}),
            "shape.formatting" => json!({"ids": [1, 2, 3]}),
            "list.info" => json!({"id": 1}),
            "process.issue_shapes" => json!({"issue": 1}),
            _ => json!({}),
        };
        run(&mut s, id, params);
        assert_eq!(snapshot(&s), before, "query `{id}` changed the session");
    }

    // An undoable command makes exactly one undo step, and one undo takes back exactly that.
    for (id, params) in samples {
        let mut s = session_with_history();
        set_up(&mut s, id);
        let before = s.document().cloned().unwrap();
        let steps = s.history().unwrap().undo_len();

        // No `continue` on a failure: a sample that does not run proves nothing.
        s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: the sample params must succeed: {e}"));
        let after = s.document().cloned().unwrap();
        assert_ne!(after, before, "{id} {params}: the sample changed nothing, so undoing it proves nothing");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{id}: exactly one undo step");
        assert_eq!(s.history().unwrap().redo_len(), 0);

        run(&mut s, "edit.undo", json!({}));
        let undone = s.document().unwrap();
        assert_eq!(undone, &before, "{id} {params}: undo must restore the document exactly");
        assert!(
            undone.pages.iter().zip(&before.pages).all(|(a, b)| std::sync::Arc::ptr_eq(a, b)),
            "{id}: undo must bring back the very pages that were there"
        );
        assert_eq!(s.history().unwrap().undo_len(), steps, "{id}");
        assert_eq!(s.history().unwrap().redo_len(), 1, "{id}");

        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document(), Some(&after), "{id} {params}: redo must restore the edited document exactly");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn hostile_command_ids_never_come_back_raw() {
    let mut failures = vec![];
    for id in HOSTILE_TEXT {
        let mut s = crate::blank_session();
        let r = s.execute(id, &json!({}));
        match &r {
            Err(EngineError::UnknownCommand(_)) => {}
            other => failures.push(format!("{id:?}: expected UnknownCommand, got {other:?}")),
        }
        if let Err(e) = r
            && e.to_string().chars().any(char::is_control)
        {
            failures.push(format!("{id:?}: the error text holds a control character: {:?}", e.to_string()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The counts an answer gives of what a call changed that are not nothing, as `key: value`.
fn counted_changes(answer: &Value) -> Vec<String> {
    let Some(map) = answer.as_object() else { return Vec::new() };
    map.iter()
        .filter(|(key, value)| {
            COUNTS_OF_CHANGES.contains(&key.as_str())
                && match value {
                    Value::Number(n) => n.as_f64() != Some(0.0),
                    Value::Bool(b) => *b,
                    Value::Array(list) => !list.is_empty(),
                    _ => false,
                }
        })
        .map(|(key, value)| format!("{key}: {value}"))
        .collect()
}

/// What a session shows of its history and of its drawing's being changed: the steps, the revision, whether the drawing is unsaved.
fn history_marks(s: &Session) -> (usize, usize, u64, bool) {
    (s.history().map_or(0, |h| h.undo_len()), s.history().map_or(0, |h| h.redo_len()), s.revision(), s.is_dirty())
}

/// **An edit that leaves the drawing as it was is no undo step, moves no revision and does not make the drawing unsaved, whichever command made it**
/// (a move by nothing, a reconnect to where the end is). Each sample is run, and then run again (or its call that changes nothing, `CHANGE_NOTHING`):
/// when the second call leaves the document as it was it leaves the history, the revision and the unsaved mark as they were, and when it changes the
/// document it is one step and the revision moves. A call that changes nothing counts nothing in its answer (`moved` 0, `changed` false).
#[test]
fn a_call_that_leaves_the_drawing_as_it_was_is_no_step_no_revision_and_no_unsaved_mark() {
    let _declared = declared_default_size();
    let samples = undoable_samples();
    let mut unchanged: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (id, params) in samples {
        let mut s = session_with_history();
        set_up(&mut s, id);
        s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: the sample params must succeed: {e}"));
        let again = CHANGE_NOTHING.iter().find(|(c, _)| *c == id).map_or_else(|| params.clone(), |(_, p)| serde_json::from_str::<Value>(p).unwrap());
        let (document, marks) = (s.document().cloned().unwrap(), history_marks(&s));
        let Ok(answer) = s.execute(id, &again) else { continue };
        let changed = s.document() != Some(&document);
        let after = history_marks(&s);
        let what = format!("{id} {again} -> {answer}");
        if CHANGE_NOTHING.iter().any(|(c, _)| *c == id) && changed {
            failures.push(format!("{what}: the call that is to change nothing changed the document"));
        }
        if changed {
            if (after.0, after.1) != (marks.0 + 1, 0) || after.2 == marks.2 || !after.3 {
                failures.push(format!("{what}: a call that changed the document is one step and a revision: {marks:?} then {after:?}"));
            }
        } else {
            unchanged.push(id.to_owned());
            let counted = counted_changes(&answer);
            if !counted.is_empty() {
                failures.push(format!("{what}: the document is as it was, and the answer counts a change: {}", counted.join(", ")));
            }
            if after != marks {
                failures.push(format!(
                    "{what}: the document is as it was, and the history, the revision or the unsaved mark moved: {marks:?} then {after:?}"
                ));
            }
        }
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    assert!(unchanged.len() >= 60, "the sweep found only {} calls that change nothing: {unchanged:?}", unchanged.len());
    assert!(failures.is_empty(), "{} of {} calls:\n{}", failures.len(), unchanged.len(), failures.join("\n"));
}

/// The Text dialog's reading.
#[test]
fn the_params_doc_of_text_settings_names_its_keys() {
    assert_eq!(keys("text.settings"), ["ids", "page", "start"]);
}
