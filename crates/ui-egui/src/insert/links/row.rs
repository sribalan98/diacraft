//! One link of the draft: a row of the shape as it was (`name`), or one made in the dialog.

/// One link of the draft: a row of the shape as it was (`name`), or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub name: Option<String>,
    pub description: String,
    pub address: String,
    pub sub_address: String,
    /// The row's `ExtraInfo`: the zoom of a link of this drawing, or what a file put there.
    pub extra_info: String,
    /// The picker changed `extra_info`, so OK sends it. A row of the shape that it did not change keeps its own.
    pub extra_info_changed: bool,
    pub default: bool,
}

impl Row {
    pub(crate) fn made() -> Row {
        Row {
            name: None,
            description: String::new(),
            address: String::new(),
            sub_address: String::new(),
            extra_info: String::new(),
            extra_info_changed: false,
            default: false,
        }
    }

    /// What the list says of the row: its description, else where it goes, else its place in the list from 1 (`Hyperlink1`).
    pub(super) fn caption(&self, place: usize) -> String {
        let words = [&self.description, &self.address, &self.sub_address].into_iter().find(|t| !t.trim().is_empty());
        let mut text =
            words.map_or_else(|| place.checked_add(1).map_or_else(|| "Hyperlink".to_owned(), |n| format!("Hyperlink{n}")), |t| t.trim().to_owned());
        if self.default {
            text.push_str("  (default)");
        }
        text
    }

    /// Whether the row says where it goes: a link with neither an address nor a sub-address is no link.
    pub(super) fn goes_somewhere(&self) -> bool {
        !self.address.trim().is_empty() || !self.sub_address.trim().is_empty()
    }
}
