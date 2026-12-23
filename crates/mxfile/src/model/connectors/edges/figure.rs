//! A figure on a connector: a label cell with a shape or a paint of its own keeps its outline, fill and line, and is tied to the route as a label shape is.

use std::sync::Arc;

use diacraft_doc::Shape;

use super::label_ways::LabelWays;
use super::parts::Label;
use super::{Anchor, Ex, Made, Page, geometry_of, turn_of};
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::passes::shapes::Input;
use crate::model::passes::walk::Place;
use crate::read::cells::Cell;
use crate::read::geom::{Pt, Rect, anchor_t};
use crate::report::{LabelTurn, Reading};
use crate::style::Parent;

impl Builder {
    /// The shape of the figure `label`: what a vertex of its style and size is, its top-left corner at the anchor plus the offset, turned by its own `rotation`.
    pub(super) fn figure_shape(
        &mut self,
        reading: &mut Reading<'_>,
        ex: &Ex<'_, '_>,
        page: &mut Page,
        made: &Made<'_>,
        (label, cell): (&Label, &Cell),
        ways: &LabelWays<'_>,
    ) -> Result<Arc<Shape>, DrawioError> {
        let id = ex.cx.walk.places.get(label.cid.index()).map_or(0, |p| p.id);
        let style = self.label_style(reading, cell, label.style.clone())?;
        let g = geometry_of(cell);
        let tied = self.tie(reading, page, cell);
        // The centre on the page and its offset from the route: half the size on from the offset the file writes, which puts the corner there.
        let (at, offset) = ways.place(&g, true, !tied);
        let turn = turn_of(style.rotation());
        let rotation = turn.unwrap_or(0.0);
        page.label_box(at, g.width, g.height, rotation);
        let pins = self.anchor_pin(ex, made, tied, (g.x, g.y), offset, ex.space.map(at))?;
        if let Some(rotation) = turn {
            let anchor = Anchor { t: anchor_t(g.x), d: diacraft_doc::round9(g.y / 100.0), offset: (0.0, 0.0) };
            self.note_turn(reading, LabelTurn { page: ex.facts.position, connector: made.place.id, label: Some(id), rotation, anchor, tied })?;
        }
        let rect = Rect { x: at.x - g.width * 0.5, y: at.y - g.height * 0.5, width: g.width, height: g.height };
        let place = Place { rect, rotation, id, group: 0, layer: made.place.layer, hidden: made.hidden || !cell.visible, frame: Pt::default() };
        let input = Input {
            cell,
            words: None,
            cid: label.cid,
            style: &style,
            paints: style.paints(Parent::Layer),
            place,
            parent: ex.space.group,
            members: Vec::new(),
            connectors: false,
            added: Vec::new(),
            figure: Some(pins),
        };
        self.make_shape(reading, input, ex.facts)
    }
}
