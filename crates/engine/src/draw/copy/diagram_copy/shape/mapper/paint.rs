//! The colour a cell holds and the stops of a fill gradient.

use diacraft_doc::{CellAddr, SectionKey, SheetRef};
use diacraft_sort::SharedSort as _;

use super::super::super::colour;
use crate::draw::read::Reader;

/// The colour a cell holds as `#RRGGBB`, a theme's colour too (the renderer's reading, where the saved value is no colour of its own).
pub(in crate::draw::copy::diagram_copy) fn paint(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    paint_at(reader, sheet, &CellAddr::direct(name))
}

#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 0 to 1e9 before rounding")]
pub(in crate::draw::copy::diagram_copy) fn paint_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    if let Some(colour) = colour(reader, sheet, addr) {
        return Some(colour);
    }
    reader.resolver().resolve(sheet, addr)?.value.cell.and_then(|c| c.value.as_ref())?;
    match diacraft_render::read_cell(reader.doc(), sheet, addr) {
        diacraft_render::CellValue::Color(c) => Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
        diacraft_render::CellValue::Num(n) if n.is_finite() && (0.0..1.0e9).contains(&n) => {
            reader.doc().color(n.round() as i64).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        }
        _ => None,
    }
}

/// The colours of the gradient's stops, in the order of their positions.
pub(in crate::draw::copy::diagram_copy) fn gradient_stops(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<String> {
    let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &SectionKey::new("FillGradient", None), 100) else { return Vec::new() };
    let mut stops: Vec<(f64, String)> = rows
        .iter()
        .filter_map(|row| {
            let addr = |name: &str| CellAddr::in_row("FillGradient", None, row.key.clone(), name);
            let position = reader.addr_number(sheet, &addr("GradientStopPosition"));
            paint_at(reader, sheet, &addr("GradientStopColor")).map(|c| (if position.is_finite() { position } else { 0.0 }, c))
        })
        .collect();
    stops.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
    stops.into_iter().map(|s| s.1).collect()
}
