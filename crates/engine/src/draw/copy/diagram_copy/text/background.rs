//! The colour of a text block's background, and the border round it that a file gave and DiaCraft does not draw.

use diacraft_doc::{CellAddr, SheetRef};

use super::super::shape::user_text;
use crate::draw::read::Reader;

/// `style` with the `labelBorderColor` that the file gave the label of `sheet`: written while there is a text, `blank` being none, and only as `#RRGGBB`.
pub(super) fn with_border(reader: &Reader<'_>, sheet: &SheetRef, mut style: Vec<(&'static str, String)>, blank: bool) -> Vec<(&'static str, String)> {
    let is_colour = |kept: &String| kept.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()));
    let kept = user_text(reader, sheet, "drawio_label_border").filter(|kept| !blank && is_colour(kept));
    style.extend(kept.map(|kept| ("labelBorderColor", kept.to_ascii_lowercase())));
    style
}

/// The colour of the block's background (`TextBkgnd`), as the renderer reads it: a `#RRGGBB`, or a colour of the drawing's table one less than the number; 0 and 255 are none.
#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 1 to 1e9 before rounding")]
pub(super) fn background_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    let addr = CellAddr::direct("TextBkgnd");
    let resolver = reader.resolver();
    let found = resolver.resolve(sheet, &addr)?;
    let found = if found.value.cell.is_none() && !found.holds_unsaved_formula() { resolver.root_standin(sheet, &addr, &found)? } else { found };
    let value = found
        .value
        .cell
        .and_then(|cell| cell.value.as_ref())
        .filter(|_| !reader.worked().needs_working_out(sheet, &addr, &found) && !found.reads_theme());
    let read = match value {
        Some(value) => {
            let text = value.text();
            if text.starts_with('#') {
                return diacraft_color::Rgba::from_hex(text).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b));
            }
            value.number()
        }
        None => match diacraft_render::read_cell(reader.doc(), sheet, &addr) {
            diacraft_render::CellValue::Color(c) => return Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
            diacraft_render::CellValue::Num(n) => Some(n),
            _ => None,
        },
    };
    let n = read.filter(|n| n.is_finite() && *n != 0.0 && *n != 255.0 && (1.0..1.0e9).contains(n))?;
    reader.doc().color(n.round() as i64 - 1).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}
