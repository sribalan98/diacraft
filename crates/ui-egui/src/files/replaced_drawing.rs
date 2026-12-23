//! Another drawing replaced the one in the window: what was asked of the old one is let go.
//!
//! **A card, a dialog or a chooser answers only the drawing it was opened for.** A shape, a page or a layer of one drawing has an id that means another in the next, and what was
//! asked to be saved, exported or printed was the old drawing. The drawings of a window are counted (`ui.generation`).

use crate::app::DiacraftApp;
use crate::dialogs::page_setup::PageSetupState;
use crate::window::page_tabs::TabsState;

impl DiacraftApp {
    /// Closes every card and dialog that keeps ids of the drawing that is gone, or would write the one that replaced it. A chooser that is up is left on the screen, and its answer
    /// is not taken (`chooser.rs`). Called by `drawing_replaced`.
    pub(crate) fn forget_what_was_asked_of_the_old_drawing(&mut self) {
        self.choosers_of_another_drawing();
        // An import, a refresh or a new data source that waits for its file: the dialog and the read are let go of with the old drawing (`dialogs/page_setup.rs`).
        if self.reads_for_the_drawing() {
            self.tell_that_the_drawing_changed();
        }
        self.close_wizard();
        self.forget_save_questions();
        // A Don't Save said to the drawing that is gone is none for the one that took its place.
        self.saving.closing.forget_the_drawings_answer();
        // The card that names a file to save, export or print is the window's own chooser.
        if self.close_name_card_of_the_drawing() {
            self.tell_that_the_drawing_changed();
        }
        // The card of a web page writes the drawing.
        self.close_web_page_card();
        // The Insert dialogs name a shape or a page, and so does the picture a position was asked for.
        self.ui.insert.links = None;
        self.ui.insert.field = None;
        self.ui.insert.symbol = None;
        self.ui.insert.want_dialog = false;
        self.ui.insert.want_link_file = false;
        self.ui.insert.org_target = None;
        // These name a shape, a page or a layer too, and so do the boxes of a comment.
        self.close_protection();
        self.close_ruler_grid();
        self.close_schedule_dialog();
        self.close_select_by_type();
        self.close_callout_fields();
        self.ui.org_arrange = None;
        self.ui.doc_properties = None;
        self.forget_comments();
        self.forget_dialogs_of_pages_and_shapes();
    }

    /// The dialogs, what was read of a page or of the data, and the row of tabs' pointer work: all about the drawing that is gone.
    fn forget_dialogs_of_pages_and_shapes(&mut self) {
        self.ui.page_setup = PageSetupState::default();
        self.ui.text_dialog = None;
        self.ui.snap_dialog = None;
        self.ui.layers = Default::default();
        self.ui.shape_data.define = None;
        self.ui.shape_data.ask = None;
        self.ui.link_data = Default::default();
        self.ui.refresh = Default::default();
        self.close_add_data_set();
        self.close_delete_data_set();
        self.close_rename_data_graphic();
        self.close_delete_data_graphic();
        self.ui.zoom_dialog = None;
        self.ui.proof.language_dialog = None;
        self.ui.reports_dialog = None;
        self.forget_compare();
        self.ui.data.forget_dialogs();
        self.ui.offset_dialog = None;
        self.ui.fit_dialog = None;
        self.ui.colors_dialog = None;
        self.ui.theme_colours = None;
        self.ui.data_graphic_item = None;
        self.ui.data_graphic_edit = None;
        self.ui.palette = None;
        self.ui.relayout = Default::default();
        self.ui.distribute = None;
        self.ui.array = None;
        self.ui.move_shapes = None;
        self.ui.behavior = None;
        self.close_find_dialog();
        self.ui.tabs = TabsState::default();
    }
}
