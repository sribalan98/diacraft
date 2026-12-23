//! The label cells below a connector: which is its text, which are shapes of their own, and which are neither.

use std::sync::Arc;

use super::{Ex, geometry_of};
use crate::error::DrawioError;
use crate::model::Builder;
use crate::read::cells::{Cell, CellId, Graph, Role};
use crate::report::{Reading, Unit, page_case};
use crate::style::{CellKind, Key, Style};

/// A label cell of a connector, and its style when saying what the cell is needed it: a style is resolved once, so that the keys it names are counted once.
pub(super) struct Label {
    pub(super) cid: CellId,
    pub(super) style: Option<Arc<Style>>,
    /// The cell has a shape or a paint of its own and a size: it is drawn as a vertex is.
    pub(super) figure: bool,
}

/// The labels of a connector: the cell that is its text (its own label has none), and the others that are shapes.
pub(super) struct Parts {
    pub(super) text: Option<Label>,
    pub(super) rest: Vec<Label>,
}

impl Builder {
    /// Which cell below the connector `cid` is its text, and which are shapes of their own; the cells below a label, and the children that are no label, are left out and counted.
    /// `shown` is whether the connector is shown.
    pub(super) fn label_parts(
        &mut self,
        reading: &mut Reading<'_>,
        ex: &Ex<'_, '_>,
        (cid, cell): (CellId, &Cell),
        shown: bool,
    ) -> Result<Parts, DrawioError> {
        let graph = ex.cx.graph;
        let children = graph.children(cid);
        reading.charge(Unit::ModelItems, u64::try_from(children.len()).unwrap_or(u64::MAX))?;
        let own = has_text(cell);
        let mut parts = Parts { text: None, rest: Vec::new() };
        for child in children {
            let Some(c) = graph.cell(*child) else { continue };
            if !is_label(c.role) {
                self.drop_cells(reading, graph, *child, true)?;
                continue;
            }
            self.drop_cells(reading, graph, *child, false)?;
            let sized = c.role == Role::Label && {
                let g = geometry_of(c);
                g.width > 0.0 && g.height > 0.0
            };
            let style = if sized { Some(self.styles.resolve(Some(&c.style), CellKind::Shape, reading)?) } else { None };
            let label = Label { cid: *child, figure: style.as_deref().is_some_and(is_figure), style };
            if !own && parts.text.is_none() && has_text(c) && !label.figure && may_be_text(c, shown) {
                parts.text = Some(label);
            } else if label.figure || has_text(c) || c.user.is_some() {
                parts.rest.push(label);
            }
        }
        Ok(parts)
    }

    /// The style of the label cell `cell`: the one read to say what it is, or else read now.
    pub(super) fn label_style(&mut self, reading: &mut Reading<'_>, cell: &Cell, known: Option<Arc<Style>>) -> Result<Arc<Style>, DrawioError> {
        match known {
            Some(style) => Ok(style),
            None => self.styles.resolve(Some(&cell.style), CellKind::Shape, reading),
        }
    }

    /// Counts the cells below `id` (and `id` itself when `with_self`) as left out, `drawio_cell_dropped`: each is visited once.
    fn drop_cells(&self, reading: &mut Reading<'_>, graph: &Graph, id: CellId, with_self: bool) -> Result<(), DrawioError> {
        let mut stack: Vec<CellId> = if with_self { vec![id] } else { graph.children(id).to_vec() };
        while let Some(top) = stack.pop() {
            reading.charge(Unit::ModelCells, 1)?;
            let label = &self.label;
            let name = graph.cell(top).map_or("", |c| c.id.as_str());
            reading.note_lazy(crate::read::cells::warn::CELL_DROPPED, || page_case(label, name));
            stack.extend(graph.children(top).iter().copied());
        }
        Ok(())
    }
}

/// Whether the style of a sized label cell makes it a figure: it names a shape other than the two that draw no more than their words, or gives a fill or a line a colour.
fn is_figure(style: &Style) -> bool {
    style.text(Key::Shape).is_some_and(|name| !matches!(name, "label" | "text")) || style.is_set(Key::FillColor) || style.is_set(Key::StrokeColor)
}

/// Whether a cell below a connector is a label: a shape inside it (with a relative geometry, or an absolute one) or a port.
fn is_label(role: Role) -> bool {
    matches!(role, Role::Label | Role::Shape | Role::Port)
}

/// Whether a cell has a text: a label that is not empty (an empty one is the same as none).
pub(super) fn has_text(cell: &Cell) -> bool {
    cell.label.as_deref().is_some_and(|l| !l.is_empty())
}

/// Whether the label cell `cell` may be the text of its connector. A connector's text has no box, no data and no visibility of its own, so a cell that has one of them stays a shape
/// of its own: a hidden one while the connector is shown, one whose wrapper holds data, and one with a border.
fn may_be_text(cell: &Cell, shown: bool) -> bool {
    !(shown && !cell.visible) && !has_data(cell) && !has_border(cell)
}

/// Whether the wrapper of a cell holds what a connector's text cannot keep: a property, a link, a tooltip or tags. `placeholders` alone is no data.
fn has_data(cell: &Cell) -> bool {
    let filled = |text: &Option<String>| text.as_deref().is_some_and(|t| !t.is_empty());
    cell.user.as_deref().is_some_and(|user| !user.props.is_empty() || user.link.is_some() || filled(&user.tooltip) || filled(&user.tags))
}

/// Whether a label cell's own style puts a border round its label, which makes it a box.
/// Read from the style's text, so that the style is not counted a second time among those the cells have.
fn has_border(cell: &Cell) -> bool {
    let mut pieces = cell.style.split(';').filter_map(|piece| piece.split_once('='));
    pieces.rfind(|(key, _)| *key == "labelBorderColor").is_some_and(|(_, value)| !value.is_empty() && value != "none")
}
