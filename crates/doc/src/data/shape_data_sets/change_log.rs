//! The `Change_Log` element.

use super::{
    CHANGE_LOG, LogItem, LogList, MAX_LOG_ITEMS, NAME, ShapeDataSetsError, attrs_with, element, local, other_attrs, qualified, read_children,
};
use crate::parts::package::Kept;
use crate::sheet::raw::RawElement;
use std::sync::Arc;

const ITEM: &str = "Item";

/// The `Change_Log` element. What it is for is not known: it is kept, and DiaCraft adds an entry to `New_Items` when it adds a set and writes nothing else.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeLog {
    pub lists: Vec<LogList>,
    pub kept: Kept,
}

impl ChangeLog {
    pub(super) fn read(el: &RawElement) -> Result<ChangeLog, ShapeDataSetsError> {
        let mut lists: Vec<LogList> = Vec::new();
        let mut items = 0usize;
        let kept = read_children(el, |list| {
            if lists.len() >= MAX_LOG_ITEMS {
                return Err(ShapeDataSetsError::TooManyLogItems);
            }
            let mut read = Vec::new();
            let kept = read_children(list, |item| {
                if local(&item.name) != ITEM {
                    return Ok(false);
                }
                items = items.saturating_add(1);
                if items > MAX_LOG_ITEMS {
                    return Err(ShapeDataSetsError::TooManyLogItems);
                }
                read.push(LogItem {
                    name: Arc::from(item.attrs.get(NAME).unwrap_or_default()),
                    kept: Kept { raw: other_attrs(item, &[NAME]), kept: read_children(item, |_| Ok(false))? },
                });
                Ok(true)
            })?;
            lists.push(LogList { name: Arc::clone(&list.name), items: read, kept: Kept { raw: list.attrs.clone(), kept } });
            Ok(true)
        })?;
        Ok(ChangeLog { lists, kept: Kept { raw: el.attrs.clone(), kept } })
    }

    pub(super) fn write(&self, prefix: &str) -> RawElement {
        let lists = self
            .lists
            .iter()
            .map(|list| {
                let items = list
                    .items
                    .iter()
                    .map(|item| element(&qualified(prefix, ITEM), attrs_with(&[(NAME, &item.name)], &item.kept.raw), Vec::new(), &item.kept.kept))
                    .collect();
                element(&list.name, list.kept.raw.clone(), items, &list.kept.kept)
            })
            .collect();
        element(&qualified(prefix, CHANGE_LOG), self.kept.raw.clone(), lists, &self.kept.kept)
    }
}
