//! The ground of a page design, which no style draws by hand.

use diacraft_doc::{Cell, FormulaSlot, Resolver, Sheet, SheetRef, Value};

/// The name of the `User` row that marks a shape of a page design.
pub const DECOR_ROW: &str = "DiaCraftDecor";
const ENABLED: &str = "SketchEnabled";

/// Whether the shape at `at` is the ground of a page design with no `SketchEnabled` of its own that is on. A ground fills the page to its edges,
/// which a wobble would leave open, so it is drawn plain whatever its styles say; a value of its own stands.
pub fn is_plain_ground(res: &Resolver<'_>, at: &SheetRef) -> bool {
    let SheetRef::Shape(shape_ref) = at else { return false };
    let Some(shape) = res.shape(shape_ref) else { return false };
    if !design_mark(&shape.sheet).is_some_and(|mark| mark.starts_with("ground:")) {
        return false;
    }
    let own = shape.sheet.cell(ENABLED).filter(|cell| !matches!(cell.formula, FormulaSlot::Inherit));
    own.is_none_or(|cell| number(cell) == Some(0.0))
}

/// What `User.DiaCraftDecor` of the sheet says: the layer and the design that a shape of a page design belongs to.
pub fn design_mark(sheet: &Sheet) -> Option<&str> {
    let user = sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = user.rows.iter().find(|r| r.name.as_deref() == Some(DECOR_ROW))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(Value::text)
}

fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number)
}
