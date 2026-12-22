//! A dialog a frame drew, with its help button.

use diacraft_help::tables::Place;
use egui::Rect;

/// A dialog a frame drew, with its help button.
#[derive(Clone, Debug)]
pub(crate) struct DrawnDialog {
    pub(crate) dialog: &'static str,
    /// The page or tab on view, as the help map names it.
    pub(crate) tab: Option<String>,
    /// Where its help button is.
    pub(crate) button: Rect,
    /// The button was pressed in this frame.
    pub(crate) clicked: bool,
    /// For a dialog that is not a modal (Find), where it is: it takes F1 only with the pointer or the keyboard on it.
    pub(crate) window: Option<Rect>,
}

impl DrawnDialog {
    /// The places of the dialog, the tab on view first.
    pub(super) fn places(&self) -> Vec<Place> {
        let whole = Place::Dialog { id: self.dialog.to_owned(), tab: None };
        match &self.tab {
            Some(tab) => vec![Place::Dialog { id: self.dialog.to_owned(), tab: Some(tab.clone()) }, whole],
            None => vec![whole],
        }
    }
}
