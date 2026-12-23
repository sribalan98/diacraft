//! What a drop writes on the instance's top-level shape, besides its pin.

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, ShapeRef, Sheet, SheetRef, Value};

use crate::draw::worked::Worked;

use super::Scaling;

/// What a drop writes on the instance's top-level shape, besides its pin.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Writes {
    /// *r*, written as `DropOnPageScale`, when the drop is beyond the range.
    pub factor: Option<f64>,
    /// `Width` and `Height` as scaled, each with all its digits.
    pub sizes: Vec<(&'static str, f64)>,
    /// Words for a ratio that was left unused.
    pub note: Option<String>,
}

/// Whether a drop follows the page's drawing scale. Every drop of a master does ([`Follow::Page`]); the trial instance Change Shape makes of the master it swaps to
/// ([`Follow::Never`]) is not a drop on a page: the shape it changes is already there and keeps the size it has. A command that drops many shapes follows the page too and leaves what reads
/// their cells to the one settle it makes for them all ([`Follow::Unsettled`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    Page,
    Never,
    Unsettled,
}

impl Writes {
    /// What dropping master `master` on page `page`, whose one top-level shape is the first that is not deleted, writes. Nothing for [`Follow::Never`].
    pub(crate) fn of_shape(doc: &Document, page: u32, master: u32, follow: Follow) -> Writes {
        if follow == Follow::Never {
            return Writes::default();
        }
        let scaling = Scaling::read(doc, page, master);
        if !scaling.beyond() {
            return Writes { note: scaling.note().map(str::to_owned), ..Writes::default() };
        }
        let Some(m) = doc.master(master) else { return Writes::default() };
        let Some(top) = m.shapes.iter().position(|s| !s.del).and_then(|at| u32::try_from(at).ok()) else { return Writes::default() };
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), top));
        let worked = Worked::new(doc);
        let one_d = ["BeginX", "BeginY", "EndX", "EndY"]
            .iter()
            .all(|n| worked.resolver().resolve(&sheet, &CellAddr::direct(n)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()));
        match size_cells(&worked, &sheet, &scaling, one_d) {
            Some(sizes) => Writes { factor: scaling.factor(), sizes, note: None },
            None => Writes { note: scaling.too_big().note().map(str::to_owned), ..Writes::default() },
        }
    }

    /// Puts the cells in `sheet`: `DropOnPageScale` and the sizes. Nothing for a drop that is not beyond the range.
    pub(crate) fn put(&self, sheet: &mut Sheet) {
        if let Some(factor) = self.factor {
            sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
        }
        for (name, value) in &self.sizes {
            sheet.cells.insert(CellName::new(name), exact_length(*value));
        }
    }

    /// The names of the cells written.
    pub(crate) fn names(&self) -> Vec<&'static str> {
        self.factor.map(|_| "DropOnPageScale").into_iter().chain(self.sizes.iter().map(|(name, _)| *name)).collect()
    }
}

/// The size cells a drop beyond the range writes on the master's shape at `sheet`, each the master's value times *r*: `Width` and `Height`, none
/// where a `GUARD` protects the cell (it stays inherited), none where the shape's lock keeps a size that holds a formula (`LockWidth`, `LockHeight`, as a resize keeps it), and for a
/// one-dimensional shape (`one_d`) none where the cell holds a formula (a `Width` that is a formula of the ends follows them). `None` when a value would not be a usable number
/// ([`Scaling::scale`]). Empty for a drop that is not beyond the range.
pub(crate) fn size_cells(worked: &Worked<'_>, sheet: &SheetRef, scaling: &Scaling, one_d: bool) -> Option<Vec<(&'static str, f64)>> {
    let mut out = Vec::new();
    if !scaling.beyond() {
        return Some(out);
    }
    let locked = |lock: &str| worked.number_named(sheet, lock).is_some_and(|n| n != 0.0);
    for (name, lock) in [("Width", "LockWidth"), ("Height", "LockHeight")] {
        let Some(found) = worked.resolver().resolve(sheet, &CellAddr::direct(name)) else { continue };
        let formula = found.formula.cell;
        if formula.is_some_and(Cell::is_guarded) {
            continue;
        }
        if one_d && formula.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))) {
            continue;
        }
        // A size the shape's lock keeps and that holds a formula (the height of a group of compartments is the sum of theirs) is kept, as a resize keeps it.
        if locked(lock) && formula.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)) {
            continue;
        }
        // The master's size, as the picture reads it: a size that is a formula and no saved value is what the formula works out to.
        let Some(value) = worked.number_of(sheet, &CellAddr::direct(name), &found).filter(|n| n.is_finite()) else { continue };
        out.push((name, scaling.scale(value)?));
    }
    Some(out)
}

/// A length written with all its digits, in inches: the scaled `Width` over the master's is then the factor, to the last place.
pub(crate) fn exact_length(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap_or_else(|| Value::from_text("0"))).with_unit("IN")
}

/// The `DropOnPageScale` cell: a plain value with all its digits and no unit.
pub(crate) fn factor_cell(ratio: f64) -> Cell {
    Cell::constant(Value::from_number(ratio).unwrap_or_else(|| Value::from_text("1")))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/drop_scale/writes/tests.rs"]
mod tests;
