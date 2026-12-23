//! The phases of running a ribbon command.

use serde_json::json;

use super::names_the_shape_clicked;
use crate::app::DiacraftApp;
use crate::ribbon::spec::{Ctl, Kind, Press};

/// The open text's Paste and the text strip's own buttons, which act on the text box.
pub(super) fn text_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl) -> bool {
    // The open text's Paste goes into the box, and the text strip's own buttons do what they do (`edit/typing/text_menu.rs`, `mini_toolbar/text.rs`).
    app.text_menu_run(ctx, ctl) || app.mini_text_run(ctx, ctl)
}

/// Commands that need a file, asking for it with the native dialog first.
pub(super) fn file_dialog_command(app: &mut DiacraftApp, ctx: &egui::Context, command: &str) -> bool {
    // A command that needs a file (`file.export` takes a path) asks for one with the native dialog first, as the File view does.
    if command == "orgchart.import" {
        app.open_employee_import();
        return true;
    }
    if command == "file.export" {
        app.export_dialog(ctx);
        return true;
    }
    false
}

/// Paste in the context menu, which goes where the right click was.
pub(super) fn context_paste_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Paste in the context menu goes where the right click was; from the ribbon and the keys the copies land a step from the originals.
    if matches!(ctl.id, "CanvasPaste" | "ConnectorPaste" | "CanvasPasteSpecial")
        && let Some((x, y)) = app.ui.edit.context_at()
    {
        app.run_ribbon_params(ctx, command, &json!({"x": x, "y": y}));
        return true;
    }
    false
}

/// The ShapeSheet and shape-clicked commands whose parameters come from the box, the click or the shape's row.
pub(super) fn shape_context_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // A box of the ShapeSheet window's View group sends the other way from how it is; the right-click row opens the sheet of the shape under the click, or the page's.
    if command == "window.sheetView" {
        let params = app.sheet_view_press(ctl.args);
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    // Edit Text in the shape's or a connector's menu opens the text of the shape right-clicked, and Show Linked Row goes to that shape's row.
    if names_the_shape_clicked(ctl) {
        let params = app.ui.edit.context_hit().map_or_else(|| json!({}), |id| json!({ "id": id }));
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    if ctl.id == "CanvasShowShapeSheet" {
        let params = match app.ui.edit.context_hit() {
            Some(id) => json!({"of": "shape", "id": id}),
            None => json!({"of": "page"}),
        };
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    false
}

/// Refresh All, whose data files are read while the window goes on (`features/data/refresh.rs`): the command itself answers with what it read.
pub(super) fn refresh_command(app: &mut DiacraftApp, command: &str) -> bool {
    if command == "window.refreshAll" {
        app.press_refresh_all();
        return true;
    }
    false
}

/// Delete, which acts on the selection.
pub(super) fn delete_command(app: &mut DiacraftApp, command: &str) -> bool {
    // Delete acts on the selection and takes the connectors glued to it along (`edit/keyboard/keys.rs`).
    if command == "shape.delete" {
        app.delete_selection();
        return true;
    }
    false
}

/// The page commands: Auto Size's toggle and the Insert tab's Pages group.
pub(super) fn page_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Auto Size is a toggle of the page on view: the control sends the state it is not in.
    if ctl.press == Press::AutoSize {
        let on = !app.auto_size_on();
        app.run_ribbon_params(ctx, command, &json!({"on": on}));
        return true;
    }
    // The Insert tab's Pages group works on the page on view (`page_tabs.rs`), New Page's own part as its Blank Page does; Background Page... opens Page Setup with the parameters it carries.
    if matches!(ctl.id, "BlankPageInsertMenu" | "BlankPageInsert" | "DuplicateThisPage" | "InsertPage") {
        app.run_pages_control(ctx, ctl.id);
        return true;
    }
    false
}

/// The theme and Design tab commands.
pub(super) fn design_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Apply Theme to New Shapes is the person's setting: the box sends the state it is not in.
    if command == "theme.apply_to_new_shapes" {
        let on = !app.session.apply_theme_to_new_shapes();
        app.run_ribbon_params(ctx, command, &json!({"on": on}));
        return true;
    }
    // The Design tab's connector and theme commands name the page on view, and a style the connectors selected (`ribbon/design.rs`).
    if matches!(command, "connector.style" | "connector.line_jumps" | "connector.reroute" | "connector.reset" | "theme.apply" | "theme.embellishment")
    {
        match app.design_params(ctl) {
            Ok(params) => app.run_ribbon_params(ctx, command, &params),
            Err(why) => app.set_notice(&why),
        }
        return true;
    }
    false
}

/// A Snap & Glue option's check box, which sends the option the other way from how the document has it.
pub(super) fn snap_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // So is a check box of a Snap & Glue option (Dynamic Grid): it sends `snap.set` with the option the other way from how the document has it.
    if ctl.kind == Kind::Check && command == "snap.set" {
        match app.snap_box_toggle(ctl.args) {
            Some(params) => app.run_ribbon_params(ctx, command, &params),
            None => app.set_notice(&format!("internal error: `{}` names no Snap & Glue option; please report this bug", ctl.id)),
        }
        return true;
    }
    false
}
