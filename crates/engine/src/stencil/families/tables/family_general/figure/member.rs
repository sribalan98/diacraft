//! A member of a group figure: what it draws and how it differs from the group.

use diacraft_doc::Cell;

use crate::stencil::MASTER_SHAPE_ID;

use super::Path;

/// A member of a group figure: what it draws and how it differs from the group. Its frame is the group's whole box unless it says otherwise.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Member {
    pub name: &'static str,
    pub paths: Vec<Path>,
    /// The frame, as formulas of the group (`Sheet.5!`): pin, width and height. `None` for the whole box of the group.
    pub frame: Option<[String; 4]>,
    /// Cells of the member's own: its fill, its line pattern.
    pub cells: Vec<(&'static str, Cell)>,
    /// The words the member shows when it is dropped.
    pub text: Option<&'static str>,
    /// The size of its text, in inches.
    pub text_height: Option<f64>,
    /// A control handle of the member's own that sets where its words stand: where it starts, as formulas of the member.
    pub text_handle: Option<(&'static str, String)>,
}

impl Member {
    /// A member over the group's whole box that draws `paths`.
    pub(in crate::stencil) fn new(name: &'static str, paths: Vec<Path>) -> Member {
        Member { name, paths, frame: None, cells: Vec::new(), text: None, text_height: None, text_handle: None }
    }

    /// A fill of a tint of the group's fill: lighter for a positive `percent`, darker for a negative one, which follows the group's colour and its theme.
    pub(in crate::stencil) fn tinted(mut self, percent: i32) -> Member {
        let call = if percent >= 0 { "TINT" } else { "SHADE" };
        self.cells
            .push(("FillForegnd", Cell::with_formula(&format!("{call}(Sheet.{MASTER_SHAPE_ID}!FillForegnd,{})", percent.unsigned_abs()), None)));
        self
    }

    pub(in crate::stencil) fn cell(mut self, name: &'static str, cell: Cell) -> Member {
        self.cells.push((name, cell));
        self
    }

    /// The size of the member's text, in points.
    pub(in crate::stencil) fn text_size(mut self, points: f64) -> Member {
        self.text_height = Some(points / 72.0);
        self
    }
}
