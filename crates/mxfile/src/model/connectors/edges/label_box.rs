//! The line and the fill of the box a connector's label draws round its words.

use diacraft_doc::{Cell as DocCell, Cells};

use crate::model::figures;
use crate::style::Colour;

/// The line and the fill of a label's box: its border, 1 px wide, and its background.
pub(super) fn box_cells(cells: &mut Cells, border: Colour, background: Option<Colour>) {
    cells.put("LineWeight", DocCell::inches(0.01));
    cells.put("LinePattern", DocCell::number(1.0));
    cells.put("LineColor", DocCell::text_constant(&border.to_hex()));
    let see_through = figures::fill::with_alpha(0.0, border.a);
    if see_through > 0.0 {
        cells.put("LineColorTrans", DocCell::number(see_through));
    }
    let Some(fill) = background else { return };
    cells.put("FillPattern", DocCell::number(1.0));
    cells.put("FillForegnd", DocCell::text_constant(&fill.to_hex()));
    let see_through = figures::fill::with_alpha(0.0, fill.a);
    if see_through > 0.0 {
        cells.put("FillForegndTrans", DocCell::number(see_through));
    }
}
