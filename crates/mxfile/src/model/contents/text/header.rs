//! The header of a swimlane or of a table, which is its text block: the strip `startSize` thick along one side of the box, its title level or, with `horizontal=0`,
//! reading from bottom to top.

mod axis;

use axis::{Axis, Span};
use diacraft_doc::{Cell as ModelCell, Cells, round9};

use crate::error::DrawioError;
use crate::model::figures::outlines::{self, Family};
use crate::model::passes::kit::Forms;
use crate::style::{Direction, HAlign, Key, Style};

/// The header of a shape: its thickness in px and the side of the box it lies on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::model) struct Header {
    px: f64,
    side: Side,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Header {
    /// The header of a swimlane, or of a `table` whose `startSize` is above 0, and `None` for any other shape. It lies at the top, at the left with `horizontal=0`, turned by
    /// `direction` as the outline is. A `group` holds no flip cell, so its header is mirrored with the outline.
    pub(in crate::model) fn of(style: &Style, direction: Direction, group: bool) -> Option<Header> {
        let px = if Family::of(style.text(Key::Shape)) == Family::Swimlane {
            style.header_size().max(0.0)
        } else if style.text(Key::Shape) == Some("table") {
            style.num(Key::StartSize).filter(|size| *size > 0.0)?
        } else {
            return None;
        };
        let middle = if style.flag(Key::Horizontal) { (0.5, 0.0) } else { (0.0, 0.5) };
        let side = match outlines::orient(middle, direction, style.group_flip(group)) {
            (_, y) if y <= 0.0 => Side::Top,
            (_, y) if y >= 1.0 => Side::Bottom,
            (x, _) if x <= 0.0 => Side::Left,
            _ => Side::Right,
        };
        Some(Header { px, side })
    }
}

/// The cells of the text block of a shape of `w` by `h` inches that has a header, under the flips `flip` of its frame. A title that does not wrap begins and ends where the header
/// does, as it is aligned, and a flip that runs along the header is taken back, as for a label in the box; a flip does not move the title otherwise.
pub(super) fn block(
    forms: &mut Forms<'_>,
    cells: &mut Cells,
    style: &Style,
    (w, h): (f64, f64),
    header: Header,
    flip: (bool, bool),
) -> Result<(), DrawioError> {
    let upright = matches!(header.side, Side::Left | Side::Right);
    let thick = round9((header.px / 100.0).clamp(0.0, if upright { w.max(0.0) } else { h.max(0.0) }));
    let across_x = match header.side {
        Side::Left => Span::Low,
        Side::Right => Span::High,
        Side::Top | Side::Bottom => Span::Whole,
    };
    let across_y = match header.side {
        Side::Bottom => Span::Low,
        Side::Top => Span::High,
        Side::Left | Side::Right => Span::Whole,
    };
    let x = Axis { name: "Width", length: w, thick, span: across_x };
    let y = Axis { name: "Height", length: h, thick, span: across_y };
    // The axis the title runs along, with its flip and its pin, and the one across it.
    let ((along, mirrored, along_pin), (across, across_pin)) =
        if style.flag(Key::Horizontal) { ((x, flip.0, "TxtPinX"), (y, "TxtPinY")) } else { ((y, flip.1, "TxtPinY"), (x, "TxtPinX")) };
    let wraps = style.wraps();
    let own = match style.align() {
        _ if wraps => 0.5,
        HAlign::Left => 0.0,
        HAlign::Center => 0.5,
        HAlign::Right => 1.0,
    };
    let width = if wraps { along.size(forms)? } else { forms.length(&format!("MAX({},TEXTWIDTH(TheText))", along.formula()), along.strip())? };
    cells.put("TxtWidth", width);
    cells.put("TxtHeight", across.size(forms)?);
    cells.put(along_pin, along.place(forms, if mirrored { 1.0 - own } else { own })?);
    cells.put(across_pin, across.place(forms, 0.5)?);
    let block = along.strip();
    let pinned = if own <= 0.0 {
        ModelCell::inches(0.0)
    } else if own >= 1.0 {
        forms.length("TxtWidth", block)?
    } else {
        forms.length("TxtWidth*0.5", block * 0.5)?
    };
    cells.put("TxtLocPinX", pinned);
    cells.put("TxtLocPinY", forms.length("TxtHeight*0.5", thick * 0.5)?);
    Ok(())
}
