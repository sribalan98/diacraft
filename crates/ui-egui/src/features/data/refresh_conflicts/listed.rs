//! One shape in conflict, as `data.conflicts` lists it.

use diacraft_engine::shown;
use serde_json::Value;

use super::{NAME_CHARS, count_of};
use crate::features::data::refresh::id_of;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Listed {
    pub(super) set: u32,
    pub(super) set_name: String,
    pub(super) page: u32,
    pub(super) page_name: String,
    pub(super) shape: u32,
    pub(super) shape_name: String,
    /// The shape's row has the key of another row; else its row is gone.
    pub(super) repeated: bool,
    /// The rows a repeated row could be.
    pub(super) rows: Vec<u32>,
    /// How many more rows the shape could be linked to than `rows` lists.
    pub(super) rows_left_out: usize,
}

impl Listed {
    pub(super) fn of(entry: &Value) -> Option<Listed> {
        let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
        let (page, shape) = (id_of(entry, "page")?, id_of(entry, "shape")?);
        Some(Listed {
            set: id_of(entry, "set")?,
            set_name: text("set_name").unwrap_or_default(),
            page,
            page_name: text("page_name").unwrap_or_else(|| format!("Page {page}")),
            shape,
            shape_name: text("shape_name").unwrap_or_else(|| format!("Sheet.{shape}")),
            repeated: entry.get("kind").and_then(Value::as_str) == Some("repeated_row"),
            rows: entry
                .get("rows")
                .and_then(Value::as_array)
                .map(|rows| rows.iter().filter_map(|r| r.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
                .unwrap_or_default(),
            rows_left_out: count_of(entry.get("rows_left_out")),
        })
    }

    /// The line of the list: the data set's name, a colon and the shape's name.
    pub(super) fn line(&self) -> String {
        format!("{}: {}", shown(&self.set_name, NAME_CHARS), shown(&self.shape_name, NAME_CHARS))
    }

    pub(super) fn key(&self) -> (u32, u32, u32) {
        (self.set, self.page, self.shape)
    }
}
