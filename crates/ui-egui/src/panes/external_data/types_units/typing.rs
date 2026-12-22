//! What a column's type and its settings are, as the dialog holds them: each field holds what the dialog would show if its type were chosen.

use diacraft_engine::data_units::DEFAULT_DURATION_UNIT;
use diacraft_engine::doc::data_sets::{Column, ColumnType};
use serde_json::{Map, Value, json};

/// What a column's type and its settings are, as the dialog holds them: each field holds what the dialog would show if its type were chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::panes::external_data) struct Typing {
    pub kind: ColumnType,
    /// A number column's unit by its code, `None` for a plain number.
    pub unit: Option<String>,
    /// A duration column's unit by its code.
    pub duration: String,
    /// A currency column's currency by its code.
    pub currency: String,
    pub calendar: u32,
    /// The language tag shown.
    pub language: String,
    pub hyperlink: bool,
}

impl Typing {
    /// What the dialog shows for `column`. A column with no language shows the drawing's, and a currency column with no code the first of the list.
    pub(in crate::panes::external_data) fn of(column: &Column, drawing_language: &str, first_currency: &str) -> Typing {
        let held = |kind: ColumnType| column.kind == kind;
        let unit = column.unit.as_deref().map(str::to_owned);
        Typing {
            kind: column.kind,
            unit: unit.clone().filter(|_| held(ColumnType::Number)),
            duration: unit.filter(|_| held(ColumnType::Duration)).unwrap_or_else(|| DEFAULT_DURATION_UNIT.to_owned()),
            currency: column.currency.as_deref().filter(|_| held(ColumnType::Currency)).unwrap_or(first_currency).to_owned(),
            calendar: column.calendar.filter(|_| held(ColumnType::Date)).unwrap_or(0),
            language: column.language().unwrap_or(drawing_language).to_owned(),
            hyperlink: column.hyperlink && held(ColumnType::String),
        }
    }

    /// Puts in `params` the keys of `data.columns` that take `column` to this typing: `type` when it is another, and, of the keys the type reads, those whose value is not the one
    /// the column holds. `shown` is what the dialog showed when it opened for the column: a language not changed there is left as it is.
    pub(in crate::panes::external_data) fn write(&self, column: &Column, shown: &Typing, params: &mut Map<String, Value>) {
        let mut put = |key: &str, value: Value| {
            params.insert(key.to_owned(), value);
        };
        if self.kind != column.kind {
            put("type", json!(self.kind.word()));
        }
        let language = (self.language != shown.language).then(|| json!(self.language));
        match self.kind {
            ColumnType::Number => {
                if self.unit.as_deref() != column.unit.as_deref() {
                    put("unit", json!(self.unit));
                }
            }
            ColumnType::Duration => {
                // A duration column with no unit is in days already.
                let held = column.unit.as_deref().unwrap_or(DEFAULT_DURATION_UNIT);
                if !held.eq_ignore_ascii_case(&self.duration) {
                    put("unit", json!(self.duration));
                }
            }
            ColumnType::Currency => {
                if column.currency.as_deref() != Some(self.currency.as_str()) {
                    put("currency", json!(self.currency));
                }
            }
            ColumnType::Date => {
                if self.calendar != column.calendar.unwrap_or(0) {
                    put("calendar", json!(self.calendar));
                }
                if let Some(language) = language {
                    put("lang_id", language);
                }
            }
            ColumnType::String => {
                if let Some(language) = language {
                    put("lang_id", language);
                }
                if self.hyperlink != column.hyperlink {
                    put("hyperlink", json!(self.hyperlink));
                }
            }
            ColumnType::FixedList | ColumnType::VariableList => {
                if let Some(language) = language {
                    put("lang_id", language);
                }
            }
            ColumnType::Boolean => {}
        }
    }
}
