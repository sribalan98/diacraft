//! The dialog a master asks the window for (ours): after a drop a person makes, and for a menu item that opens one. A command opens nothing: `shape.drop` and
//! `shape.run_action` name no window, and a program uses the command the dialog sends.

use diacraft_engine::draw::actions::{Dialog, drop_dialog};
use serde_json::json;

use crate::app::DiacraftApp;

/// The dialogs a stencil family owns, by the name its masters declare (`Dialog::Own`), with what opens each.
pub(crate) const OWN: &[(&str, Opener)] = &[
    // The data callouts' Configure Callout.
    ("callout_fields", DiacraftApp::open_callout_fields),
    // A site map node's Modify Shape Text... opens the box where its words are typed.
    ("shape_text", DiacraftApp::start_text),
    // The Schedule stencils' Calendar, Gantt Chart and Timeline dialogs (`schedule.rs`).
    ("calendar", DiacraftApp::open_schedule_dialog),
    ("gantt_chart", DiacraftApp::open_schedule_dialog),
    ("timeline", DiacraftApp::open_schedule_dialog),
    // The Controls stencil's Hyperlink opens the hyperlink editor on a hand drop.
    ("hyperlinks", DiacraftApp::open_links_of),
    // A position's Arrange Subordinates... and Change Picture....
    ("org_arrange", DiacraftApp::open_org_arrange),
    ("org_picture", |app, _page, id| app.open_org_picture(id)),
    // A plant's Repeat Plants... opens the card of its block (`garden.rs`).
    (diacraft_engine::draw::garden::REPEAT_PLANTS_DIALOG, DiacraftApp::open_repeat_plants),
];

/// Opens a family's dialog for a shape: the window, the page and the shape's `ID`.
pub(crate) type Opener = fn(&mut DiacraftApp, u32, u32);

impl DiacraftApp {
    /// Opens the hyperlink editor for the shape `id` of `page`, which is selected for it.
    pub(crate) fn open_links_of(&mut self, _page: u32, id: u32) {
        self.select(&[id]);
        if let Err(e) = self.open_links() {
            self.set_notice(&crate::dialogs::shape_data::words(&e));
        }
    }

    /// After a person dropped the shapes `ids` on `page` (a drag, Ctrl+Enter, a drop on an AutoConnect arrow): **one** dialog at the most, that of the first shape whose master declares one,
    /// else the values each shape's master asks for on drop, one card after another (every master inserted is asked for). Cancel keeps the shapes as they fell, and
    /// records nothing.
    pub(crate) fn after_user_drop(&mut self, page: u32, ids: &[u32]) {
        let declared = self.session.document().and_then(|doc| ids.iter().find_map(|id| drop_dialog(doc, page, *id).map(|dialog| (*id, dialog))));
        match declared {
            Some((id, dialog)) => self.open_shape_dialog(page, id, dialog),
            None => self.ask_for_inserted_data(page, Vec::from(ids).into_iter()),
        }
    }

    /// Opens `dialog` for the shape `id` of `page`. Nothing while a card waits for an answer: it is neither replaced nor stacked.
    pub(crate) fn open_shape_dialog(&mut self, page: u32, id: u32, dialog: Dialog) {
        if self.is_modal_open() {
            return;
        }
        match dialog {
            Dialog::ShapeData(rows) => self.ask_for_rows(page, id, rows),
            Dialog::LineEnds => {
                self.select(&[id]);
                if let Err(e) = self.execute("format.options", &json!({})) {
                    self.set_notice(&crate::dialogs::shape_data::words(&e));
                }
            }
            Dialog::Own(name) => {
                if let Some((_, open)) = OWN.iter().find(|(known, _)| *known == name) {
                    open(self, page, id);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/drop/tests.rs"]
mod tests;
