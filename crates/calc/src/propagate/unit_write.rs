//! The `U` that the write of a worked result gives its cell.

use std::sync::Arc;

use diacraft_doc::{CachedUnit, CellAddr, Resolver, SheetRef, Source};

use crate::eval::values::store::{Encoded, is_kind_unit};

/// What writing a result to the cell at `addr` of `sheet` does to the cell's `U`: `result` is the `V` and unit of the result ([`crate::encode`]), and `typed` says that the cell has a unit of its own
/// kind (`Width`, `Angle`...).
///
/// The unit of the result's kind is written, and for a free cell (`User`, `Prop`, `Scratch`) the unit of a length too: a cell with a unit of its own kind is not given one, for the stored number does
/// not depend on it. A result with none to write takes away a unit that said a kind where it writes another `V` than the cell holds, for a number under `BOOL` reads as a truth value and under
/// `DATE` as a date. A result that writes the `V` the cell holds, or the first one of a cell that holds none, keeps the unit, which a definition may have declared for it; a unit that only says
/// how a number is shown stays. A reading takes the unit of the cell the formula is in for a value that has none, so where that is another cell and says a kind, `NUM` (a plain number) is
/// written.
///
/// **The unit is the written cell's own, whatever the cell it takes its formula from says** (a text in `V` with no `U` is no text to a program that reads the `U`): an instance's cell that holds a
/// cached result beside `F="Inh"` says `STR`, `DATE` or `BOOL` itself, though its master's cell says it too. Writing a unit a cell holds already changes nothing.
#[must_use]
pub fn cached_unit(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr, result: &Encoded, typed: bool) -> CachedUnit {
    if let Some(unit) = result.u.as_deref().filter(|u| is_kind_unit(u) || !typed) {
        return CachedUnit::Set(Arc::from(unit));
    }
    let Some(found) = res.resolve(sheet, addr) else { return CachedUnit::Keep };
    if found.value.cell.and_then(|c| c.value.as_ref()).is_none_or(|held| held.text() == result.v) {
        return CachedUnit::Keep;
    }
    let formula = found.formula.cell.and_then(|c| c.unit.as_deref());
    if !found.value.cell.and_then(|c| c.unit.as_deref()).or(formula).is_some_and(is_kind_unit) {
        return CachedUnit::Keep;
    }
    if !typed && found.formula.source != Source::Local && formula.is_some_and(is_kind_unit) {
        return CachedUnit::Set(Arc::from("NUM"));
    }
    CachedUnit::Clear
}
