//! The relationship rows of one source.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Rel, ShapeList};

use crate::write::trees::parts::{RelRow, least_free_rid};

/// The rows of the relationships of one source, in the order they are written, with the `Id`s in use (ASCII case-insensitively) and the walk that makes a new one.
#[derive(Default)]
pub(in crate::write) struct RowSet {
    pub rows: Vec<RelRow>,
    ids: HashMap<String, usize>,
    /// The `Id`s the shapes of the source name ([`RowSet::holding`]), in lower case: no new row takes one.
    named: HashSet<String>,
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

    /// Holds back the `Id`s the `Rel`s of `shapes` name. A row made for a shape that names none then takes none of them, whichever of the two shapes comes first, and the row of the named one is made under its own `Id`.
    pub(in crate::write) fn holding(&mut self, shapes: &ShapeList) -> &mut RowSet {
        self.named.extend(shapes.walk().filter_map(|(shape, _)| shape.foreign.as_ref()?.rel_id.as_ref().map(|id| id.to_ascii_lowercase())));
        self
    }

    /// The least `rId` that is not in use, that no shape names and that no walk before gave: the walk goes up the numbers once, however many are asked for.
    pub(in crate::write) fn fresh_id(&mut self) -> Option<String> {
        least_free_rid(&mut self.n, |key| self.ids.contains_key(key) || self.named.contains(key), crate::work::id_scan)
    }

    /// Adds a row of a new `Id`. → the `Id`.
    pub(in crate::write) fn add(&mut self, ty: &str, target: &str, external: bool) -> Option<String> {
        let id = self.fresh_id()?;
        self.push(RelRow { id: id.clone(), ty: ty.to_owned(), target: target.to_owned(), external });
        Some(id)
    }

    /// [`RowSet::add`] of an internal row with the `Id` the shape already names, when no row has it: the file then says of the shape what the drawing says, and the next save finds nothing to write.
    pub(in crate::write) fn add_named(&mut self, own: Option<&str>, ty: &str, target: &str) -> Option<String> {
        if let Some(own) = own.filter(|own| !own.is_empty())
            && self.push(RelRow { id: own.to_owned(), ty: ty.to_owned(), target: target.to_owned(), external: false })
        {
            return Some(own.to_owned());
        }
        self.add(ty, target, false)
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
