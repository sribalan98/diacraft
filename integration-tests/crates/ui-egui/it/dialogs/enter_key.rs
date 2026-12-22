//! Enter in a dialog while one of its buttons has the keyboard (Tab moves between the options, Space acts on the selected button, Enter performs the default
//! button): it does one thing, and not the button and OK both.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::dialogs::garden::garden_panel::window_with_repeat_card;
use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, press, run_command};

/// The buttons whose own press closes a dialog or runs its OK: Enter on them says nothing about the default button. `Workbook` is no button but the path box
/// of Quick Import, which bears the role of one; Enter in that box is Done, as before.
const OWN_WAY: [&str; 10] = ["OK", "Cancel", "Close", "Run", "Compare", "Import", "Finish", "Next >", "Done", "Workbook"];

/// A dialog of the window: what it is, how it is opened, and how to see that its OK ran.
struct Dialog {
    name: &'static str,
    open: fn(&TempDir) -> Window,
    ran: fn(&Window) -> bool,
}

/// A window with a selected shape on the first of two pages.
fn a_drawing() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    w
}

/// Gives the keyboard to the button labelled `label` whose element is `name`, as Tab does.
pub(crate) fn focus_on(w: &mut Window, name: &str, label: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    let button = w.get_all_by_label(label).find(|n| n.accesskit_node().role() == Role::Button && n.rect().contains(at));
    button.unwrap_or_else(|| panic!("no button {label}")).focus();
    w.rest();
}

/// The button under the keyboard opens something or changes the dialog's draft: with the dialog gone after one Enter, its OK ran too.
#[test]
fn enter_on_a_button_that_is_not_ok_does_not_press_ok_as_well() {
    let cases: [(&str, Value, &str, &str, &str); 5] = [
        ("window.layerProperties", json!({}), "layers.remove", "Remove", "layers.ok"),
        ("window.pageSetup", json!({"tab": "Layout and Routing"}), "pagesetup.routing.spacing", "Spacing...", "pagesetup.ok"),
        ("window.textDialog", json!({"tab": "Tabs"}), "textdialog.tabs.add", "Add", "textdialog.ok"),
        ("window.assignLayer", json!({}), "assign.all", "All", "assign.ok"),
        ("window.reorderPages", json!({}), "reorder.down", "Move Down", "reorder.close"),
    ];
    let mut closed = Vec::new();
    for (command, params, name, label, ok) in cases {
        let mut w = a_drawing();
        run_command(&mut w, "layer.add", json!({"name": "Walls"}));
        run_command(&mut w, command, params);
        w.rest();
        if command == "window.layerProperties" {
            crate::support::press(&mut w, "layers.row.0.name");
        }
        if command == "window.textDialog" {
            crate::support::press(&mut w, "textdialog.tabs.position");
            crate::edit::text::editing::type_text(&mut w, "1");
        }
        assert!(w.state().element(ok).is_some(), "{command} opened its dialog");
        focus_on(&mut w, name, label);
        key(&mut w, Key::Enter, Modifiers::NONE);
        if w.state().element(ok).is_none() {
            closed.push(command);
        }
    }
    assert!(closed.is_empty(), "Enter on a button closed the dialog with OK too: {closed:?}");
}

/// Whether the element is drawn no more: the dialog it was in has closed.
fn gone(w: &Window, element: &str) -> bool {
    w.state().element(element).is_none()
}

fn opened(command: &str, params: Value) -> Window {
    let mut w = a_drawing();
    run_command(&mut w, command, params);
    w
}

/// [`opened`] on a page with a layer.
fn with_a_layer(command: &str) -> Window {
    let mut w = a_drawing();
    run_command(&mut w, "layer.add", json!({"name": "Walls"}));
    run_command(&mut w, command, json!({}));
    w
}

fn then_press(mut w: Window, element: &str) -> Window {
    press(&mut w, element);
    w.rest();
    w
}

/// Distribute Shapes, which needs three selected.
fn distributing_three() -> Window {
    let mut w = a_drawing();
    for x in [2.0, 7.0] {
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0}));
    }
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    run_command(&mut w, "window.distributeShapes", json!({}));
    w
}

/// The drawing with a shape data field of the selected shape.
fn with_a_field(ask: bool) -> (Window, u32) {
    let mut w = a_drawing();
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "value": "Ada", "ask": ask}]}));
    (w, id)
}

/// The card that says a set of shape data cannot be deleted: the shape that holds it is protected.
fn protected_set_card() -> Window {
    let (mut w, id) = with_a_field(false);
    run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": id}));
    run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [id]}));
    run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockCustProp", "formula": "1"}));
    run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
    w
}

/// A dialog that reads a data file, with a CSV file of the test's typed into its box.
fn with_a_data_file(dir: &TempDir, command: &str, file_box: &str) -> Window {
    let path = dir.file("parts.csv");
    std::fs::write(&path, "Part,Qty\nPump,2\n").unwrap();
    let mut w = then_press(opened(command, json!({})), file_box);
    type_text(&mut w, path.to_str().unwrap());
    w
}

/// Which widget has the keyboard, when it is a button.
fn focused_button(w: &Window) -> Option<String> {
    let node = w.query_all(By::new().predicate(|node| node.is_focused())).next()?;
    let node = node.accesskit_node();
    (node.role() == Role::Button).then(|| node.label().unwrap_or_default())
}

/// The buttons Tab reaches in the dialog, in order: how many Tabs from where the dialog opens, and the button's label.
fn buttons_tab_reaches(dialog: &Dialog, dir: &TempDir) -> Vec<(usize, String)> {
    let mut w = (dialog.open)(dir);
    let mut first = None;
    let mut found = Vec::new();
    for tabs in 1..=150 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        let Some(id) = w.ctx.memory(|m| m.focused()) else { continue };
        if first == Some(id) {
            break;
        }
        first.get_or_insert(id);
        if let Some(label) = focused_button(&w).filter(|label| !OWN_WAY.contains(&label.as_str())) {
            found.push((tabs, label));
        }
    }
    found
}

/// Tabs to each button of each dialog, presses Enter, and says which of the presses ran OK as well.
fn enter_ran_ok_too(dialogs: &[Dialog]) -> Vec<String> {
    let dir = TempDir::new("enter-default");
    let mut wrong = Vec::new();
    for dialog in dialogs {
        let buttons = buttons_tab_reaches(dialog, &dir);
        assert!(!buttons.is_empty(), "{}: Tab reaches no button", dialog.name);
        for (tabs, label) in buttons {
            let mut w = (dialog.open)(&dir);
            for _ in 0..tabs {
                key(&mut w, Key::Tab, Modifiers::NONE);
            }
            assert_eq!(focused_button(&w).as_deref(), Some(label.as_str()), "{}: {tabs} Tabs", dialog.name);
            key(&mut w, Key::Enter, Modifiers::NONE);
            if (dialog.ran)(&w) {
                wrong.push(format!("{}: {label}", dialog.name));
            }
        }
    }
    wrong
}

#[test]
fn enter_on_a_button_of_a_layer_page_text_or_print_dialog_does_not_press_its_ok() {
    let dialogs = [
        Dialog {
            name: "Layer Properties",
            open: |_| then_press(with_a_layer("window.layerProperties"), "layers.row.0.name"),
            ran: |w| gone(w, "layers.ok"),
        },
        Dialog {
            name: "New Layer",
            open: |_| then_press(opened("window.layerProperties", json!({})), "layers.new"),
            ran: |w| gone(w, "new_layer.ok"),
        },
        Dialog { name: "Assign to Layer", open: |_| with_a_layer("window.assignLayer"), ran: |w| gone(w, "assign.ok") },
        Dialog { name: "Page Setup", open: |_| opened("window.pageSetup", json!({"tab": "Layout and Routing"})), ran: |w| gone(w, "pagesetup.ok") },
        Dialog {
            name: "Spacing of Page Setup",
            open: |_| then_press(opened("window.pageSetup", json!({"tab": "Layout and Routing"})), "pagesetup.routing.spacing"),
            ran: |w| gone(w, "routingspacing.ok"),
        },
        Dialog { name: "Reorder Pages", open: |_| opened("window.reorderPages", json!({})), ran: |w| gone(w, "reorder.close") },
        Dialog {
            name: "Text",
            open: |_| {
                let mut w = then_press(opened("window.textDialog", json!({"tab": "Tabs"})), "textdialog.tabs.position");
                type_text(&mut w, "1");
                w
            },
            ran: |w| gone(w, "textdialog.ok"),
        },
        Dialog { name: "Colors", open: |_| opened("window.colorsDialog", json!({"target": "fill"})), ran: |w| gone(w, "colors.ok") },
        Dialog { name: "Zoom", open: |_| opened("window.zoomDialog", json!({})), ran: |w| gone(w, "zoom.ok") },
        Dialog { name: "Ruler and Grid", open: |_| opened("window.rulerGrid", json!({})), ran: |w| gone(w, "rulergrid.ok") },
        Dialog { name: "Header and Footer", open: |_| opened("window.headerFooter", json!({})), ran: |w| gone(w, "print.headerFooter.ok") },
    ];
    let wrong = enter_ran_ok_too(&dialogs);
    assert!(wrong.is_empty(), "Enter on these buttons ran OK too: {wrong:#?}");
}

#[test]
fn enter_on_a_button_of_a_shape_or_report_dialog_does_not_press_its_ok() {
    let dialogs = [
        Dialog { name: "Array Shapes", open: |_| opened("arrange.array_shapes", json!({})), ran: |w| gone(w, "array.ok") },
        Dialog { name: "Move Shapes", open: |_| opened("arrange.move_shapes", json!({})), ran: |w| gone(w, "move.ok") },
        Dialog { name: "Re-Layout Page", open: |_| opened("window.relayoutOptions", json!({})), ran: |w| gone(w, "relayout.ok") },
        Dialog { name: "Spacing Options", open: |_| opened("window.spacingOptions", json!({})), ran: |w| gone(w, "spacing.ok") },
        Dialog { name: "Distribute", open: |_| distributing_three(), ran: |w| gone(w, "distribute.ok") },
        Dialog { name: "Offset", open: |_| opened("operations.offsetDialog", json!({})), ran: |w| gone(w, "offset.ok") },
        Dialog { name: "Fit Curve", open: |_| opened("operations.fitCurveDialog", json!({})), ran: |w| gone(w, "fit.ok") },
        Dialog { name: "Reports", open: |_| opened("window.shapeReports", json!({})), ran: |w| gone(w, "reports.run") },
        Dialog {
            name: "Run Report",
            open: |_| then_press(opened("window.shapeReports", json!({})), "reports.run"),
            ran: |w| gone(w, "runreport.ok"),
        },
        Dialog { name: "Repeat Plants", open: |_| window_with_repeat_card("2 IN").0, ran: |w| gone(w, "repeat.ok") },
        Dialog { name: "Compare Drawings", open: |_| opened("window.compareDrawings", json!({})), ran: |w| gone(w, "compare.ok") },
        Dialog {
            name: "the card a drop asks",
            open: |_| {
                let (mut w, id) = with_a_field(true);
                run_command(&mut w, "window.askShapeData", json!({"id": id}));
                w
            },
            ran: |w| gone(w, "ask.ok"),
        },
        Dialog { name: "Define Shape Data", open: |_| opened("window.defineShapeData", json!({})), ran: |w| gone(w, "data.ok") },
        Dialog { name: "Behavior", open: |_| opened("window.behavior", json!({})), ran: |w| gone(w, "behavior.ok") },
        Dialog { name: "Protection", open: |_| opened("window.protection", json!({})), ran: |w| gone(w, "protection.ok") },
        Dialog { name: "Snap and Glue", open: |_| opened("window.snapGlue", json!({"tab": "General"})), ran: |w| gone(w, "snapglue.ok") },
        Dialog { name: "Select by Type", open: |_| opened("window.selectByType", json!({})), ran: |w| gone(w, "select_type.ok") },
    ];
    let wrong = enter_ran_ok_too(&dialogs);
    assert!(wrong.is_empty(), "Enter on these buttons ran OK too: {wrong:#?}");
}

#[test]
fn enter_on_a_button_of_a_data_link_or_language_dialog_does_not_press_its_default() {
    let dialogs = [
        Dialog { name: "Add Shape Data Set", open: |_| opened("window.addShapeDataSet", json!({})), ran: |w| gone(w, "setadd.ok") },
        Dialog {
            name: "the card that asks for a set's name",
            open: |_| then_press(opened("window.addShapeDataSet", json!({})), "setadd.ok"),
            ran: |w| gone(w, "setname.ok"),
        },
        Dialog { name: "the card of a protected set", open: |_| protected_set_card(), ran: |w| gone(w, "setprotected.ok") },
        Dialog { name: "Language", open: |_| opened("window.language", json!({})), ran: |w| gone(w, "language.ok") },
        Dialog {
            name: "the target of a hyperlink",
            open: |_| then_press(opened("window.hyperlinks", json!({})), "links.sub_address.browse"),
            ran: |w| gone(w, "link_target.ok"),
        },
        // Enter is Done here, and it starts the import: the box with the file's name gives way to the progress.
        Dialog {
            name: "Quick Import",
            open: |dir| with_a_data_file(dir, "window.quickImport", "data.quick.file"),
            ran: |w| gone(w, "data.quick.file"),
        },
        // Enter is Next here, and Back can be used on the second page alone.
        Dialog {
            name: "Data Selector",
            open: |_| opened("window.dataSelector", json!({})),
            ran: |w| w.state().element("data.selector.back").is_some_and(|e| e.enabled),
        },
    ];
    let wrong = enter_ran_ok_too(&dialogs);
    assert!(wrong.is_empty(), "Enter on these buttons ran the default button too: {wrong:#?}");
}
