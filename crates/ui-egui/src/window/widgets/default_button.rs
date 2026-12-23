//! Enter as the default button of a dialog.

use egui::{Context, Key, Modifiers};

/// Whether Enter presses the dialog's default button, and takes the key when it does: **only while nothing has the keyboard** and no popup is open. A button that has the
/// keyboard (reached by Tab) is pressed by Enter itself, and that press must not press OK as well. A box that ends its
/// typing on Enter gives the keyboard up as it is drawn, so a dialog that asks after drawing lets OK follow the typing, and one that asks before holds OK back while
/// `text_edit_focused`.
pub(crate) fn take_default_enter(ctx: &Context) -> bool {
    !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
}
