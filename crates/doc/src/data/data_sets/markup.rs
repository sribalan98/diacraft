//! What a file holds on the records of a data set that no field of the model says.
//!
//! A reader keeps it with the data set ([`super::FileRecord::records`]), by the record that holds it, and a writer puts it back while it writes that record: the markup goes only when its record goes.

use std::sync::Arc;

use super::LinkRule;
use crate::sheet::raw::{Passthrough, RawAttrs};

/// A record of a data set's element in a file, by what names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DataRecord {
    /// The data set's own element.
    Set,
    /// The relationship to its rows.
    Rel,
    /// The list of its columns.
    Columns,
    /// The column of this identity.
    Column(Arc<str>),
    /// The link of a row to a shape.
    Link { row: u32, page: u32, shape: u32 },
    /// The conflict of a shape.
    Conflict { row: u32, page: u32, shape: u32 },
    /// The key element that names this column.
    Key(Arc<str>),
    /// The value of the key column for a linked row.
    KeyValue { column: Arc<str>, row: u32 },
    /// A Link Data rule.
    Rule(LinkRule),
}

/// What a file held of one record beside what the model says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordMarkup {
    pub record: DataRecord,
    /// The attributes no field holds, and the numbers that are no numbers (named in [`RecordMarkup::unread`]).
    pub attrs: RawAttrs,
    /// The elements and other nodes inside the record that no field holds.
    pub kept: Passthrough,
    /// The attributes of [`RecordMarkup::attrs`] that are numbers a reader read as none, each with the value the model shows in their place: the file's text is written while the model
    /// still shows that value.
    pub unread: Vec<(Arc<str>, u32)>,
}
