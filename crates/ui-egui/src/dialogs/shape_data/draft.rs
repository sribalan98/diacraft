//! A field of the draft: a row of the shape as it was (`row`), or one made in the dialog.

use serde_json::{Value, json};

use super::Live;

/// A field of the draft: a row of the shape as it was (`row`), or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    pub row: Option<String>,
    /// The name of a field made here.
    pub name: String,
    pub label: String,
    /// The type's word (`unknown` for a `Type` cell that holds no number of the eight), and the word it had when the dialog opened: a type that is not changed is not sent.
    pub kind: String,
    pub was_kind: String,
    /// The whole number the row's `Type` cell holds, for a type the dialog does not know.
    pub type_code: Option<i64>,
    pub format: String,
    pub value: String,
    /// The value the row had when the dialog opened: a value that is not changed is not sent.
    pub was_value: String,
    pub prompt: String,
    pub sort_key: String,
    pub invisible: bool,
    pub ask: bool,
    /// What the label, format, prompt and sort key boxes and the two ticks held when the dialog opened: one that is not changed is not sent.
    pub was_label: String,
    pub was_format: String,
    pub was_prompt: String,
    pub was_sort_key: String,
    pub was_invisible: bool,
    pub was_ask: bool,
    /// The `LangID` cell's text, and what it was when the dialog opened.
    pub lang_id: String,
    pub was_lang_id: String,
    /// The calendar's number, and what it was when the dialog opened.
    pub calendar: Option<u32>,
    pub was_calendar: Option<u32>,
}

impl Draft {
    /// A field made in the dialog, whose Language box shows the drawing's language `language`.
    pub(super) fn made(language: &str) -> Draft {
        Draft {
            row: None,
            name: String::new(),
            label: String::new(),
            kind: "string".to_owned(),
            was_kind: "string".to_owned(),
            type_code: Some(0),
            format: String::new(),
            value: String::new(),
            was_value: String::new(),
            prompt: String::new(),
            sort_key: String::new(),
            invisible: false,
            ask: false,
            was_label: String::new(),
            was_format: String::new(),
            was_prompt: String::new(),
            was_sort_key: String::new(),
            was_invisible: false,
            was_ask: false,
            lang_id: language.to_owned(),
            was_lang_id: String::new(),
            calendar: None,
            was_calendar: None,
        }
    }

    pub(super) fn of(field: &Value) -> Draft {
        let text = |key: &str| field.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let calendar = field.get("calendar").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        // A value that shows nothing is typed as nothing (a date never set holds a plain 0); a truth value is typed as its words, the others as the engine stores them (which a person can type
        // back whatever the format shows).
        let value = if text("shown").is_empty() {
            String::new()
        } else if text("type") == "boolean" {
            text("shown")
        } else {
            text("value")
        };
        let flag = |key: &str| field.get(key).and_then(Value::as_bool).unwrap_or(false);
        Draft {
            row: Some(text("row")),
            name: text("row"),
            label: text("label"),
            kind: text("type"),
            was_kind: text("type"),
            type_code: field.get("type_code").and_then(Value::as_i64),
            format: text("format"),
            was_value: value.clone(),
            value,
            prompt: text("prompt"),
            sort_key: text("sort_key"),
            invisible: flag("invisible"),
            ask: flag("ask"),
            was_label: text("label"),
            was_format: text("format"),
            was_prompt: text("prompt"),
            was_sort_key: text("sort_key"),
            was_invisible: flag("invisible"),
            was_ask: flag("ask"),
            lang_id: text("lang_id"),
            was_lang_id: text("lang_id"),
            calendar,
            was_calendar: calendar,
        }
    }

    /// What the list says of the field.
    pub(super) fn caption(&self) -> String {
        let mut text = if self.label.trim().is_empty() { "(new field)".to_owned() } else { self.label.trim().to_owned() };
        if self.invisible {
            text.push_str("  (hidden)");
        }
        text
    }

    /// The field as `shapedata.define` takes it: a box of a field the shape has is sent only when it was changed, a box that is greyed for the field's type (`live`) not at all, and the engine
    /// checks what is sent.
    pub(super) fn json(&self, live: Live) -> Value {
        let new = self.row.is_none();
        let mut map = serde_json::Map::new();
        match &self.row {
            Some(row) => {
                map.insert("row".to_owned(), json!(row));
                // A value that was not typed over is left as it is.
                if self.value != self.was_value {
                    map.insert("value".to_owned(), json!(self.value));
                }
            }
            None => {
                if !self.name.trim().is_empty() {
                    map.insert("name".to_owned(), json!(self.name.trim()));
                }
                map.insert("value".to_owned(), json!(self.value));
            }
        }
        if (new && !self.label.trim().is_empty()) || (!new && self.label != self.was_label) {
            map.insert("label".to_owned(), json!(self.label.trim()));
        }
        if new || self.kind != self.was_kind {
            map.insert("type".to_owned(), json!(self.kind));
        }
        for (key, value, was) in
            [("format", &self.format, &self.was_format), ("prompt", &self.prompt, &self.was_prompt), ("sort_key", &self.sort_key, &self.was_sort_key)]
        {
            if new || value != was {
                map.insert(key.to_owned(), json!(value));
            }
        }
        for (key, value, was) in [("invisible", self.invisible, self.was_invisible), ("ask", self.ask, self.was_ask)] {
            if new || value != was {
                map.insert(key.to_owned(), json!(value));
            }
        }
        // A new field is given the language the box shows or would show; a field the shape has sends it only when its box is live and it changed.
        if (new || live.language) && self.lang_id != self.was_lang_id {
            map.insert("lang_id".to_owned(), json!(self.lang_id.trim()));
        }
        if live.calendar
            && self.calendar != self.was_calendar
            && let Some(n) = self.calendar
        {
            map.insert("calendar".to_owned(), json!(n));
        }
        Value::Object(map)
    }
}
