//! The Info page: the summary fields as the drawing has them and as they are typed.

use serde_json::{Map, Value, json};

use super::SUMMARY;

/// The Info page: the summary fields as the drawing has them and as they are typed.
#[derive(Debug, Default)]
pub(crate) struct InfoPage {
    /// The window's generation and the drawing's revision the fields were read at. `None`: they are read again when the page is next on view.
    pub(super) read_at: Option<(u64, u64)>,
    pub(super) fields: [String; SUMMARY.len()],
    pub(super) loaded: [String; SUMMARY.len()],
    pub(super) readonly: [bool; SUMMARY.len()],
    pub(super) custom_total: u64,
    /// Why the last edit was refused, in the engine's words.
    pub(super) error: Option<String>,
    /// A field held the keyboard when the page was last drawn: the fields are not read over what is being typed.
    pub(super) held: bool,
    /// An Escape ended the edit of a field, or closed the dialog, in this frame: it is not the File view's, which does not close for it.
    pub(crate) escaped: bool,
}

impl InfoPage {
    pub(super) fn load(&mut self, at: (u64, u64), read: &Value) {
        let word = |key: &str| read.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        self.loaded = SUMMARY.map(|(key, _)| word(key));
        self.fields = self.loaded.clone();
        self.readonly = SUMMARY.map(|(key, _)| read["readonly"].as_array().is_some_and(|fields| fields.iter().any(|field| field == key)));
        self.custom_total = read["custom_total"].as_u64().unwrap_or(0);
        self.read_at = Some(at);
    }

    /// Whether a field holds text that the drawing does not have yet.
    pub(super) fn pending(&self) -> bool {
        self.fields != self.loaded
    }

    /// The fields that differ from the drawing's, as the parameters of `document.set_properties`.
    pub(super) fn params(&self) -> Value {
        let mut params = Map::new();
        for ((key, _), (now, was)) in SUMMARY.iter().zip(self.fields.iter().zip(&self.loaded)) {
            if now != was {
                params.insert((*key).to_owned(), json!(now));
            }
        }
        Value::Object(params)
    }
}
