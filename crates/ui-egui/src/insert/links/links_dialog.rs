//! The Hyperlinks dialog while it is open.

use serde_json::{Map, Value, json};

use super::Row;
use crate::insert::link_target::TargetPicker;

/// The Hyperlinks dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct LinksDialog {
    pub(super) page: u32,
    /// The shapes it is for, in the order they were selected: one, whose list the draft is, or several, which the draft's rows are added to.
    pub(super) ids: Vec<u32>,
    pub(crate) rows: Vec<Row>,
    /// The row the boxes show.
    pub(crate) selected: usize,
    /// What the engine refused the last OK with, or why a file could not be an address, said in the dialog.
    pub(crate) error: Option<String>,
    /// The names of the pages, for the Hyperlink picker.
    pub(crate) pages: Vec<String>,
    /// The Hyperlink picker over this dialog, while it is open.
    pub(crate) target: Option<TargetPicker>,
    /// The row waiting for the file the file picker was asked for. The rows cannot be changed until it has answered.
    pub(super) awaiting_file: Option<usize>,
}

impl LinksDialog {
    pub(super) fn new(page: u32, ids: Vec<u32>, rows: Vec<Row>, pages: Vec<String>) -> LinksDialog {
        LinksDialog { page, ids, rows, selected: 0, error: None, pages, target: None, awaiting_file: None }
    }

    /// Whether the dialog adds its rows to several shapes (`hyperlink.add`) rather than setting one shape's list.
    pub(super) fn adding(&self) -> bool {
        self.ids.len() > 1
    }

    /// The `links` of the `hyperlink.set` or `hyperlink.add` OK sends: each row that goes somewhere, kept rows by name.
    pub(super) fn links(&self) -> Vec<Value> {
        self.rows
            .iter()
            .filter(|r| r.goes_somewhere())
            .map(|r| {
                let mut map = Map::new();
                if let Some(name) = &r.name {
                    map.insert("name".to_owned(), json!(name));
                }
                map.insert("description".to_owned(), json!(r.description.trim()));
                map.insert("address".to_owned(), json!(r.address.trim()));
                map.insert("sub_address".to_owned(), json!(r.sub_address.trim()));
                if r.extra_info_changed {
                    map.insert("extra_info".to_owned(), json!(r.extra_info));
                }
                map.insert("default".to_owned(), json!(r.default));
                Value::Object(map)
            })
            .collect()
    }
}
