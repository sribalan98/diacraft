//! Row index lookup of a layer row.

use diacraft_doc::{EffectiveRow, RowKey};

pub(super) fn row_ix(row: &EffectiveRow<'_>) -> Option<u32> {
    match row.key {
        RowKey::Ix(ix) => Some(ix),
        RowKey::Name(_) => None,
    }
}
