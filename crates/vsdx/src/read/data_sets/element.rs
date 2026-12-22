//! The parts of a `DataRecordSet` element: its attributes and its children.

use std::sync::Arc;

use diacraft_doc::data_sets::{DataRecord, LinkReplace, MAX_DATA_COLUMNS, MAX_LINK_RULES};
use diacraft_opc::xml::El;

use super::{Element, Held, declaration, flag, keep_attr, link_rule, number};
use crate::ns::{Scope, ScopeExt};
use crate::read::reader::Reader;

/// The most links, conflicts and rules a data set takes, and what one costs the pool.
const MAX_LINKS_PER_SET: usize = 1 << 20;
const LINK_BYTES: u64 = 128;

impl Reader<'_> {
    /// The attributes of a `DataRecordSet` element.
    pub(super) fn set_attrs(&mut self, e: &El, out: &mut Element<'_>) -> Result<(), Held> {
        for (k, v) in &e.attrs {
            let v = v.as_str();
            match k.as_str() {
                "ID" => out.id = number(v),
                "ConnectionID" => match number(v) {
                    Some(n) => out.connection = Some(n),
                    // Counts as absent, and is written as it was: the writer writes no number of its own for a set with no connection.
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                "Command" => out.record.command = Some(Arc::from(v)),
                "Name" => out.parts.name = Arc::from(v),
                "TimeRefreshed" => out.parts.settings.time_refreshed = Some(Arc::from(v)),
                "NextRowID" => match number(v) {
                    Some(n) => out.parts.next_row_id = n,
                    None => out.next_row_text = Some(Arc::from(v)),
                },
                "RowOrder" => out.row_order = Some(Arc::from(v)),
                "RefreshOverwriteAll" => out.parts.settings.overwrite = flag(v),
                "RefreshNoReconciliationUI" => out.parts.settings.no_conflict_window = flag(v),
                // One that is no number counts as 0, and is written as it was while the value stays 0 (a writer writes no number of its own for 0).
                "RefreshInterval" => match number(v) {
                    Some(n) => out.parts.settings.interval = n,
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                "Options" => match number(v) {
                    Some(n) => out.parts.settings.options = n,
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                // Never and Always are the rule; any other value counts as Prompt and is kept as read.
                "ReplaceLinks" if matches!(v, "0" | "1") => {
                    out.parts.settings.replace_links = number(v).and_then(LinkReplace::from_code).unwrap_or_default()
                }
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut out.record.attrs, k, v)?,
            }
        }
        Ok(())
    }

    /// The `Rel` of a `DataRecordSet`: its relationship id and what it holds beside it.
    pub(super) fn set_rel<'a>(&mut self, child: &'a El, csc: &Scope, out: &mut Element<'a>) -> Result<(), Held> {
        out.rel_id = csc.rel_id(child).map(str::to_owned);
        let extras = self.extras(child, csc, &[], |_| false)?;
        out.record.records.extend(extras.of(DataRecord::Rel));
        Ok(())
    }

    /// The `DataColumns` of a `DataRecordSet`.
    pub(super) fn set_data_columns(&mut self, child: &El, out: &mut Element<'_>) -> Result<(), Held> {
        self.data_columns(child, out)
    }

    /// A `PrimaryKey` of the `DataRecordSet` that `sc` is the scope inside. It waits for the columns, and is entered again when it is read: one that waits is
    /// not open.
    pub(super) fn set_primary_key<'a>(&mut self, child: &'a El, sc: &Scope, out: &mut Element<'a>, typed: usize) -> Result<(), Held> {
        // Every one counts, whether it names a column or not.
        if out.key_elements.len() >= MAX_DATA_COLUMNS {
            return Err(Held::because("a key of more columns than the model holds"));
        }
        out.keys.extend(child.attr("ColumnNameID").map(Arc::from));
        out.key_elements.push((typed, child, sc.clone()));
        Ok(())
    }

    /// A `RowMap` of a `DataRecordSet`: its place, or a count of the one that lacks a number.
    pub(super) fn set_row_map(&mut self, child: &El, csc: &Scope, out: &mut Element<'_>) -> Result<(), Held> {
        if out.maps.len() >= MAX_LINKS_PER_SET {
            return Err(Held::because("more links than the model holds"));
        }
        self.pay(LINK_BYTES)?;
        match self.place(child, csc)? {
            Some(place) => out.maps.push(place),
            None => out.unnumbered += 1,
        }
        Ok(())
    }

    /// A `RefreshConflict` of a `DataRecordSet`: its place, or a count of the one that lacks a number.
    pub(super) fn set_refresh_conflict(&mut self, child: &El, csc: &Scope, out: &mut Element<'_>) -> Result<(), Held> {
        if out.conflicts.len() >= MAX_LINKS_PER_SET {
            return Err(Held::because("more conflicts than the model holds"));
        }
        self.pay(LINK_BYTES)?;
        match self.place(child, csc)? {
            Some(place) => out.conflicts.push(place),
            None => out.unnumbered += 1,
        }
        Ok(())
    }

    /// An `AutoLinkComparison` of a `DataRecordSet`; `false` when it is kept as it was.
    pub(super) fn set_auto_link_comparison<'a>(&mut self, child: &'a El, csc: &Scope, out: &mut Element<'a>, typed: usize) -> Result<bool, Held> {
        self.pay(LINK_BYTES)?;
        match link_rule(child, &out.columns).filter(|rule| out.rules.len() < MAX_LINK_RULES && !out.rules.contains(rule)) {
            Some(rule) => {
                let extras = self.extras(child, csc, &["ColumnName", "ContextType", "ContextTypeLabel"], |_| false)?;
                out.record.records.extend(extras.of(DataRecord::Rule(rule.clone())));
                out.rules.push(rule);
                Ok(true)
            }
            // A rule the model cannot hold, and one that repeats another, stay as they were.
            None => {
                self.keep_child(&mut out.record.kept, typed, child)?;
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/read/data_sets/element/tests.rs"]
mod tests;
