//! One column of a data set.

use super::ColumnType;
use crate::sheet::raw::RawAttrs;
use std::sync::Arc;

/// The width a new column has in the window, in pixels.
pub const DEFAULT_COLUMN_WIDTH: u32 = 100;

/// The attribute of a file's `DataColumn` that holds the language tag.
const LANG_ID: &str = "LangID";

/// One column of a data set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// The column's heading in the source as read at import (`ColumnNameID`), unique in the set. It is what names the column to the commands.
    pub identity: Arc<str>,
    /// The name of the Shape Data row (`Prop.<name>`) that holds the column's value on a linked shape (`Name`), unique in the set.
    pub field_name: Arc<str>,
    /// The heading the window shows and the `Label` of the linked fields. It starts as the identity.
    pub display_name: Arc<str>,
    /// The column's place in the window, 0 for the left-most (`DisplayOrder`).
    pub order: u32,
    /// The column's width in the window, in pixels (`DisplayWidth`).
    pub width: u32,
    /// Whether the column shows in the window and on linked shapes (`Mapped`, absent meaning shown).
    pub visible: bool,
    pub kind: ColumnType,
    /// The unit of a number column, the currency of a currency column and the calendar of a date column, where the file or the import gives them.
    pub unit: Option<Arc<str>>,
    pub currency: Option<Arc<str>>,
    pub calendar: Option<u32>,
    /// The `Hyperlink` mark. What it does is not known: it is kept and nothing reads it.
    pub hyperlink: bool,
    /// The attributes a file gave that the model has no field for (`LangID`, `Degree`, `OrigLabel`), as read.
    pub raw: RawAttrs,
}

impl Column {
    /// A column of strings named `identity`, linked to shapes by the field `field_name`, shown under its identity.
    pub fn new(identity: impl Into<Arc<str>>, field_name: impl Into<Arc<str>>) -> Column {
        let identity = identity.into();
        Column {
            display_name: Arc::clone(&identity),
            identity,
            field_name: field_name.into(),
            order: 0,
            width: DEFAULT_COLUMN_WIDTH,
            visible: true,
            kind: ColumnType::String,
            unit: None,
            currency: None,
            calendar: None,
            hyperlink: false,
            raw: RawAttrs::default(),
        }
    }

    /// [`Column::new`] with a type.
    pub fn of_type(mut self, kind: ColumnType) -> Column {
        self.kind = kind;
        self
    }

    /// The language tag the file gave or a command set (`LangID`); `None` for none.
    pub fn language(&self) -> Option<&str> {
        self.raw.get(LANG_ID).filter(|tag| !tag.is_empty())
    }

    /// Puts `tag` in place of the column's `LangID`, or takes it away. The other attributes keep their order.
    pub(super) fn set_language(&mut self, tag: Option<&str>) {
        if self.language() == tag {
            return;
        }
        let mut raw = RawAttrs::new();
        let mut placed = false;
        for (name, value) in self.raw.iter() {
            if name != LANG_ID {
                raw.push(name, value);
            } else if let Some(tag) = tag.filter(|_| !placed) {
                raw.push(LANG_ID, tag);
                placed = true;
            }
        }
        if let Some(tag) = tag.filter(|_| !placed) {
            raw.push(LANG_ID, tag);
        }
        self.raw = raw;
    }
}
