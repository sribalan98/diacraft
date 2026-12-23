//! The four connection points the reader gives every shape: the middles of its sides, in the order of DiaCraft's basic shapes.

use diacraft_doc::Sheet;

use crate::write::elements::drawn_frame::is_backward;

/// Whether the sheet's `Connection` rows are DiaCraft's four side middles: then they come back as they are.
/// A shape with a side below 0 has none: its sides are the other way round from the frame its element has.
pub(super) fn standard_connection(sheet: &Sheet) -> bool {
    !is_backward(sheet) && sheet.sections.iter().find(|s| s.name.as_str() == "Connection").is_some_and(|section| standard_rows(&section.rows))
}

/// Whether `rows` are DiaCraft's four side middles, in order.
pub(super) fn standard_rows(rows: &[std::sync::Arc<diacraft_doc::Row>]) -> bool {
    let shares = [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)];
    if rows.len() != 4 {
        return false;
    }
    let share = |row: &diacraft_doc::Row, cell: &str, axis: &str| -> Option<f64> {
        let c = row.cells.get(cell)?;
        match c.formula.text() {
            None => c.value.as_ref()?.number().filter(|n| *n == 0.0).map(|_| 0.0),
            Some(f) if f == axis => Some(1.0),
            Some(f) => f.strip_prefix(axis)?.strip_prefix('*')?.parse::<f64>().ok(),
        }
    };
    // The reader's rows hold the directions a connector leaves by and `Type` 0 as well, and nothing else: rows that hold other
    // cells, or other directions, are not what the reader rebuilds. A row that says none of the three is the shares alone (the engine's new shapes):
    // the reader gives it the standard ones, which is what the model's silence means.
    let directions = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
    let constant = |row: &diacraft_doc::Row, cell: &str, want: f64| {
        row.cells.get(cell).is_some_and(|c| {
            matches!(c.formula, diacraft_doc::FormulaSlot::Absent)
                && c.extra.is_none()
                && c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(want)
        })
    };
    rows.iter().zip(shares).zip(directions).all(|((row, (x, y)), (dx, dy))| {
        share(row, "X", "Width") == Some(x)
            && share(row, "Y", "Height") == Some(y)
            && (!row.cells.contains_key("DirX") || constant(row, "DirX", dx))
            && (!row.cells.contains_key("DirY") || constant(row, "DirY", dy))
            && (!row.cells.contains_key("Type") || constant(row, "Type", 0.0))
            && row.cells.keys().all(|name| matches!(name.as_str(), "X" | "Y" | "DirX" | "DirY" | "Type"))
    })
}
