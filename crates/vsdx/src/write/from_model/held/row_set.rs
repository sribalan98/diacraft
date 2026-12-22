//! The rows of the relationships of one source, in the order they are written, with the `Id`s in use (ASCII case-insensitively) and the walk that makes a new one.

use std::collections::HashMap;

use diacraft_doc::Rel;

use crate::write::trees::parts::RelRow;

/// The rows of the relationships of one source, in the order they are written, with the `Id`s in use (ASCII case-insensitively) and the walk that makes a new one.
#[derive(Default)]
pub(in crate::write) struct RowSet {
    pub rows: Vec<RelRow>,
    ids: HashMap<String, usize>,
    n: u32,
}

impl RowSet {
    /// The rows of the model's `rows`, the first of each `Id`: OPC knows one row by an `Id`, and a second is not written.
    pub(in crate::write) fn of<'r>(rows: impl IntoIterator<Item = &'r Rel>) -> RowSet {
        let mut set = RowSet::default();
        for row in rows {
            set.push(RelRow { id: row.id.to_string(), ty: row.kind.to_string(), target: row.target.to_string(), external: row.external });
        }
        set
    }

    /// Adds a row, unless its `Id` is in use. → whether it was added.
    pub(in crate::write) fn push(&mut self, row: RelRow) -> bool {
        crate::work::model_row();
        let key = row.id.to_ascii_lowercase();
        if self.ids.contains_key(&key) {
            return false;
        }
        self.ids.insert(key, self.rows.len());
        self.rows.push(row);
        true
    }

    /// The row with this `Id`.
    pub(in crate::write) fn get(&self, id: &str) -> Option<&RelRow> {
        self.ids.get(&id.to_ascii_lowercase()).and_then(|at| self.rows.get(*at))
    }

    /// The least `rId` that is not in use and that no walk before gave: the walk goes up the numbers once, however many are asked for.
    pub(in crate::write) fn fresh_id(&mut self) -> Option<String> {
        loop {
            self.n = self.n.checked_add(1)?;
            crate::work::id_scan(1);
            let id = format!("rId{}", self.n);
            if !self.ids.contains_key(&id.to_ascii_lowercase()) {
                return Some(id);
            }
        }
    }

    /// Adds a row of a new `Id`. → the `Id`.
    pub(in crate::write) fn add(&mut self, ty: &str, target: &str, external: bool) -> Option<String> {
        let id = self.fresh_id()?;
        self.push(RelRow { id: id.clone(), ty: ty.to_owned(), target: target.to_owned(), external });
        Some(id)
    }

    /// Takes out every row `goes` says goes, in one pass.
    pub(in crate::write) fn drop_where(&mut self, goes: impl Fn(&RelRow) -> bool) {
        let rows = std::mem::take(&mut self.rows);
        self.ids.clear();
        for row in rows {
            if !goes(&row) {
                self.ids.insert(row.id.to_ascii_lowercase(), self.rows.len());
                self.rows.push(row);
            }
        }
    }

    /// The first row of this type that leads to a part inside the package.
    pub(in crate::write) fn first_of(&self, ty: &str) -> Option<&RelRow> {
        self.rows.iter().find(|r| r.ty == ty && !r.external)
    }
}
