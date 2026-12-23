//! The fields of the Shape Data window out of view. A field takes the room it took the last time it was laid out, and is not laid out again until
//! it comes near the view. A field that holds the keyboard, and the fields beside it, stay laid out, so that Tab and Shift+Tab reach the next one.

use egui::{ComboBox, Id, Ui};

/// How far above and below the view a field is still laid out.
const BESIDE: f32 = 200.0;

/// What a field took the last time it was laid out: its height, and its editor.
#[derive(Clone, Copy)]
struct Took {
    height: f32,
    editor: Id,
}

/// The fields of one listing as they were last laid out, by their place in it, at the width the window had then.
#[derive(Default)]
pub(crate) struct Rows {
    width: f32,
    took: Vec<Option<Took>>,
    /// The place of the field that last held the keyboard.
    holder: Option<usize>,
}

impl Rows {
    /// The room to leave for the field at `at`, which starts at the cursor, when it need not be laid out: it is out of view, neither it nor a field
    /// beside it held the keyboard last, and its drop-down is not open. `None` when it is to be drawn.
    pub(super) fn away(&mut self, ui: &Ui, at: usize) -> Option<f32> {
        if (self.width - ui.available_width()).abs() > 0.5 {
            self.width = ui.available_width();
            self.took.clear();
        }
        let took = self.took.get(at).copied().flatten()?;
        let (top, view) = (ui.cursor().top(), ui.clip_rect());
        let bottom = top + took.height;
        // Which field holds the keyboard is remembered: in the pass in which Tab takes it on, egui names no holder until the next field asks, and that
        // field must be drawn to ask. The editor is known by its id, and another widget of the field (the date button) by where it is.
        let focus = ui.memory(|m| m.focused()).and_then(|id| ui.ctx().read_response(id)).map(|response| response.rect);
        let inside = focus.is_some_and(|rect| ui.max_rect().x_range().intersects(rect.x_range()) && (top..bottom).contains(&rect.center().y));
        if inside || ui.memory(|m| m.has_focus(took.editor)) {
            self.holder = Some(at);
        }
        if (bottom >= view.top() - BESIDE && top <= view.bottom() + BESIDE) || ComboBox::is_open(ui.ctx(), took.editor) {
            return None;
        }
        let near = self.holder.is_some_and(|holder| holder.abs_diff(at) <= 1);
        (!near).then_some(took.height)
    }

    /// The field at `at` was laid out: it took `height`, and `editor` is what takes the keyboard in it.
    pub(super) fn laid(&mut self, at: usize, height: f32, editor: Id) {
        if self.took.len() <= at {
            self.took.resize(at + 1, None);
        }
        self.took[at] = Some(Took { height, editor });
    }
}
