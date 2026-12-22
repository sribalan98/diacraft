//! The window, the page, the selection and the view a strip stands over: it closes once the menu is gone and any of them is changed by another route.

use crate::ribbon::mini_strip::{self, Place};

/// The window, the page, the selection and the view a strip stands over: it closes once the menu is gone and any of them is changed by another route.
#[derive(PartialEq)]
pub(super) struct Seen {
    /// The window of the drawing in front (several views of one drawing).
    pub(super) window: u32,
    pub(super) page: u32,
    pub(super) selection: Vec<u32>,
    pub(super) zoom: f64,
    pub(super) centre: (f64, f64),
    /// The strip of an open text: the shape whose text is open and the characters selected in it.
    pub(super) text: Option<(u32, Option<(usize, usize)>)>,
}

impl Seen {
    /// The controls of the strip that stands over this: the words', or the shapes'.
    pub(super) fn table(&self) -> &'static [Place] {
        if self.text.is_some() { mini_strip::text_strip() } else { mini_strip::shape_strip() }
    }
}
