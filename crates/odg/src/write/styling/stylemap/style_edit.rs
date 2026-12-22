//! What a restyle changes of a shape: each style cell that differs, with its value in the model (`None`: the cell is gone, so the property is the style's parent's again).

use crate::write::styling::stylemap::CellVal;
use crate::write::styling::stylemap::Op;
use crate::write::styling::stylemap::fill_ops;

/// What a restyle changes of a shape: each style cell that differs, with its value in the model (`None`: the cell is gone, so the property is
/// the style's parent's again).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct StyleEdit {
    pub changes: Vec<(&'static str, Option<CellVal>)>,
    /// The numbers the model's line-end cells and `LineWeight` (inches) have, each the shape's own or what its line style gives it: what the attributes of a
    /// line end are worked out from (the width is the mark's spread times `S`, which is the size class's base plus the weight). Set by
    /// [`crate::write::elements::own::decide_line_end`] for an edit that changes a line-end cell.
    pub line: Vec<(&'static str, f64)>,
    /// The line-end cells (`BeginArrow`, `EndArrow`) of the model whose end is DiaCraft's filled diamond (a custom end that names the master `Filled Diamond`): the writer draws
    /// the marker of its own for each ([`crate::write::splice::styles::markers::DIAMOND`]) and not number 4's, the cell carried all the same. Set with `line` by [`crate::write::elements::own::decide_line_end`].
    pub diamonds: Vec<&'static str>,
    /// The four margin cells' values in the model, for the paddings that are written together.
    pub margins: Vec<(&'static str, Option<CellVal>)>,
    /// The `draw:fill` the style must state when the edit sets a fill colour or turns a gradient off and says nothing of `FillPattern`: `solid`, when the
    /// model's fill pattern is 1 (`own::decide_fill` sets it). Without it the style's `draw:fill` stays as the file has it, so a colour set
    /// on a shape whose fill is a gradient, a hatch or a bitmap, or whose styles state no fill at all, was drawn by an ODF reader as it was before
    /// (milestone 1, class F4). A pattern of 0 is never stated by an edit that does not change it: the file's own `none`, bitmap or hatch stays.
    pub fill_kind: Option<&'static str>,
    /// Whether the model's shadow is visible (`ShdwPattern` 1): the reader gives `ShapeShdwType` 1 with a visible shadow and none with a hidden one, so a type of 1 is written by the
    /// visible shadow alone, and only then (`ops_for`). `None` when the edit does not know, and a type is then carried.
    pub shadow_visible: Option<bool>,
    /// The fill the edit writes as a display form (a gradient or a hatch of DiaCraft's own, `fx::fill_of`): its attributes are put after the cells' own ([`StyleEdit::fx_ops`]),
    /// and the cells that stand for it are written or carried as it says (`ops_for`).
    pub fx: Option<super::super::fx::Fill>,
    /// The fill kind the style must say again (`solid` or `none`) because the shape had a gradient of DiaCraft's own written as a display form and has none now: `draw:fill` then says
    /// `gradient` still, and a program that draws the style would draw the gradient the model no longer has.
    pub fx_off: Option<&'static str>,
    /// The style sheet the shape's three links name now, when they named another: written as the `style:parent-style-name` of its automatic style
    /// The root's ID (0) taking the parent out.
    pub parent: Option<u32>,
}

impl StyleEdit {
    /// Whether the line's cap is the flat one (`LineCap` 1), the form of a dash it draws is the flat form: the cap the edit says (the shape's own, or its line style's, set with `line` by
    /// [`crate::write::elements::own::decide_line_end`]). No cap known is the round one, which the reader and the renderer give a line that says none.
    pub(crate) fn cap_is_flat(&self) -> bool {
        self.line.iter().any(|(name, v)| *name == "LineCap" && *v == 1.0)
    }

    /// The attributes that say the display form of the fill, which come after the cells' own and take the place of what they write for the same attributes.
    pub(crate) fn fx_ops(&self) -> Vec<Op> {
        match (self.fx, self.fx_off) {
            (Some(f), _) => f.ops(),
            (None, Some(kind)) => fill_ops(kind),
            (None, None) => Vec::new(),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.parent.is_none() && self.fx.is_none() && self.fx_off.is_none()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/stylemap/style_edit/tests.rs"]
mod tests;
