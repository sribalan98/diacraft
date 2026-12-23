//! The picker while it is open.

use serde_json::{Value, json};

use super::{ZOOM_LIST, zoom::Zoom};
use crate::insert::links::Row;

/// The least and the most percentage a follow shows a page at from a link's `ExtraInfo` (R24 (b)).
const FOLLOWED: std::ops::RangeInclusive<u16> = 10..=400;

/// What a zoom's `ExtraInfo` starts with.
const ZOOM_KEY: &str = "zoom=";

/// The picker while it is open.
#[derive(Clone, Debug)]
pub(crate) struct TargetPicker {
    /// The place of the page chosen, in the drawing's pages.
    pub(super) page: usize,
    pub(super) shape: String,
    pub(super) zoom: Zoom,
    /// The person chose from the Zoom list, so Default Zoom takes a zoom away.
    pub(super) zoom_chosen: bool,
    /// A frame has passed since the press that opened the picker, which is not to act on it too.
    pub(super) waited: bool,
}

impl TargetPicker {
    /// The picker over `row`, with the drawing's `pages` in order.
    pub(crate) fn open(row: &Row, pages: &[String]) -> TargetPicker {
        let (page, shape) = split_target(&row.sub_address, pages).unwrap_or((0, ""));
        let zoom = zoom_of(&row.extra_info).map_or(Zoom::Default, Zoom::Percent);
        TargetPicker { page, shape: shape.to_owned(), zoom, zoom_chosen: false, waited: false }
    }

    /// Writes what the picker chose into `row`: its sub-address, and its `ExtraInfo` when the zoom changes it.
    pub(super) fn write_into(&self, row: &mut Row, pages: &[String]) {
        let Some(page) = pages.get(self.page) else { return };
        let shape = self.shape.trim();
        row.sub_address = if shape.is_empty() { page.clone() } else { format!("{page}/{shape}") };
        let extra = match self.zoom {
            Zoom::Percent(n) => Some(format!("{ZOOM_KEY}{n}")),
            Zoom::Default => (self.zoom_chosen && row.extra_info.starts_with(ZOOM_KEY)).then(String::new),
            Zoom::NotRead(_) => None,
        };
        if let Some(extra) = extra
            && extra != row.extra_info
        {
            row.extra_info = extra;
            row.extra_info_changed = true;
        }
    }

    /// The picker for the window state and the tests.
    pub(crate) fn state(&self, pages: &[String]) -> Value {
        json!({
            "page": pages.get(self.page),
            "pages": pages,
            "shape": self.shape,
            "zoom": self.zoom.label(),
            "zooms": ZOOM_LIST.iter().map(|z| json!({"label": z.label(), "enabled": z.available()})).collect::<Vec<_>>(),
        })
    }
}

/// The percentage a link's `ExtraInfo` asks a follow to show the page at: `zoom=<n>`, `n` a whole number from 10 to 400. Any other `ExtraInfo` is kept and ignored: `None`.
pub(crate) fn zoom_of(extra_info: &str) -> Option<u16> {
    let digits = extra_info.strip_prefix(ZOOM_KEY)?;
    // `parse` takes a leading `+`, which is not a digit of the cell's.
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|n| FOLLOWED.contains(n))
}

/// The page and the shape a sub-address names among the drawing's `pages`, as the engine reads it: the whole text as a page's name, else the text before a `/` as a page's
/// name and what follows it as the shape. → the place of the page in the list and the shape's text; `None` when it names no page.
fn split_target<'a>(sub_address: &'a str, pages: &[String]) -> Option<(usize, &'a str)> {
    let text = sub_address.trim();
    let place = |name: &str| pages.iter().position(|p| p == name);
    if let Some(at) = place(text) {
        return Some((at, ""));
    }
    // A page's name may hold a slash itself, so every slash may be the one that ends it: the engine looks at the first 64.
    text.match_indices('/').take(64).find_map(|(slash, _)| {
        let at = place(text.get(..slash)?)?;
        Some((at, text.get(slash + 1..)?))
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/insert/link_target/target_picker/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/insert/link_target/target_picker/kani_proofs.rs"]
mod kani_proofs;
