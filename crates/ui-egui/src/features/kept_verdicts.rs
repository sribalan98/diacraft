//! What the ribbon's verdicts read from the drawing, kept while the drawing, the page and the selection stay as they were. The ribbon asks its controls in every frame, and a
//! verdict about the shapes selected walks the page.

use std::cell::RefCell;

use crate::{DiacraftApp, work};

/// What the answers were read of: the window's generation and the session's revision, the page on view, the page of the selection and the shapes selected.
#[derive(Debug)]
struct Key {
    generation: u64,
    revision: u64,
    page: Option<u32>,
    selection_page: Option<u32>,
    selection: Vec<u32>,
}

/// The answers read of one key, each `None` until it is asked for.
#[derive(Debug, Default)]
pub(crate) struct Answers {
    pub(crate) can_remove_theme: Option<bool>,
    pub(crate) themes_allowed: Option<bool>,
    /// The word of the reroute setting the connectors selected agree on.
    pub(crate) reroute: Option<Option<&'static str>>,
    /// The name of the data graphic Edit Data Graphic opens on, or why there is none.
    pub(crate) edited_graphic: Option<std::result::Result<String, String>>,
}

#[derive(Debug, Default)]
pub(crate) struct KeptVerdicts(RefCell<(Option<Key>, Answers)>);

impl Key {
    fn of(app: &DiacraftApp) -> Key {
        Key {
            generation: app.ui.generation,
            revision: app.session.revision(),
            page: app.page_on_view(),
            selection_page: app.ui.edit.selection_page(),
            selection: app.ui.edit.selection().to_vec(),
        }
    }

    /// Whether this is still what the window shows.
    fn holds(&self, app: &DiacraftApp) -> bool {
        self.generation == app.ui.generation
            && self.revision == app.session.revision()
            && self.page == app.page_on_view()
            && self.selection_page == app.ui.edit.selection_page()
            && self.selection == app.ui.edit.selection()
    }
}

impl DiacraftApp {
    /// The answer in the place `slot` names, read by `read` when it has not been read of the drawing, the page and the selection as they are now.
    pub(crate) fn kept_verdict<T: Clone>(&self, slot: fn(&mut Answers) -> &mut Option<T>, read: impl FnOnce() -> T) -> T {
        {
            let (key, answers) = &mut *self.ui.kept_verdicts.0.borrow_mut();
            if !key.as_ref().is_some_and(|key| key.holds(self)) {
                *key = Some(Key::of(self));
                *answers = Answers::default();
            }
            if let Some(held) = slot(answers) {
                return held.clone();
            }
        }
        // Read with nothing borrowed: a reading may ask for another answer.
        work::count(|w| w.verdicts_read += 1);
        let answer = read();
        *slot(&mut self.ui.kept_verdicts.0.borrow_mut().1) = Some(answer.clone());
        answer
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/kept_verdicts/tests.rs"]
mod tests;
