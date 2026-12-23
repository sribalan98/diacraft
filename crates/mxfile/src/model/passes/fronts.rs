//! The front cell of a group: a last child that draws the group's outline and words over its other members, as a save
//! writes a group that draws in front of them, is no shape of its own, and the group is read with the front cell's look and words.

use std::collections::HashSet;
use std::sync::Arc;

use crate::error::DrawioError;
use crate::model::Builder;
use crate::read::cells::{Cell, CellId, Graph, Link, Role};
use crate::read::geom::Rect;
use crate::report::Reading;
use crate::style::{CellKind, Key, Paints, Style, grammar};

/// The keys of a group's own style that say its connection points and its protection, which its front cell does not hold.
const OWN_KEYS: [&str; 9] = ["points", "locked", "movable", "resizable", "rotatable", "deletable", "editable", "aspect", "connectable"];

/// The widest difference between the front cell's box and the group's, px: two roundings of W-R10.
const BOX_SLACK: f64 = 0.02;

/// What a group's front cell gives it.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Front {
    /// The front cell: its label is the group's text, and its `visible="0"` hides the group's outline and text.
    pub(in crate::model) cell: CellId,
    /// The colours of the style the group is read with.
    pub(in crate::model) paints: Paints,
}

/// The cells that a connector of the page names as its source or target, found when first asked for.
#[derive(Default)]
pub(in crate::model) struct Named(Option<HashSet<CellId>>);

impl Named {
    fn holds(&mut self, graph: &Graph, cell: CellId) -> bool {
        let ends = self.0.get_or_insert_with(|| {
            let connectors = graph.cells.iter().filter(|cell| cell.role == Role::Connector);
            connectors.flat_map(|cell| [cell.source, cell.target]).filter_map(|end| if let Link::Cell(id) = end { Some(id) } else { None }).collect()
        });
        ends.contains(&cell)
    }
}

impl Builder {
    /// The front cell of the group of cell `id`, whose style is `own` and colours `paints`, when its last child is one: that child, and the style the group is then read
    /// with, which is the front cell's with the keys of the group's own that the front cell does not hold.
    ///
    /// # Errors
    /// The work of the style is past the read's budget.
    pub(in crate::model) fn front_of(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        id: CellId,
        (own, paints): (&Style, &Paints),
        named: &mut Named,
    ) -> Result<Option<(CellId, Arc<Style>)>, DrawioError> {
        let children = graph.children(id);
        let (Some(group), Some(&last), true) = (graph.cell(id), children.last(), children.len() >= 2) else { return Ok(None) };
        let Some(front) = graph.cell(last) else { return Ok(None) };
        if !is_plain_front(group, front) || !graph.children(last).is_empty() {
            return Ok(None);
        }
        let draws_nothing = group.label.as_deref().is_none_or(str::is_empty) && paints.fill.is_none() && paints.stroke.is_none();
        if !draws_nothing || own.text(Key::Image).is_some() || named.holds(graph, last) {
            return Ok(None);
        }
        let style = self.styles.resolve(Some(&merged(&group.style, &front.style)), CellKind::Shape, reading)?;
        let same_pose =
            (style.rotation() - own.rotation()).abs() < 0.005 && [Key::FlipH, Key::FlipV].into_iter().all(|k| style.flag(k) == own.flag(k));
        Ok(same_pose.then_some((last, style)))
    }
}

/// Whether `front` is by its id, its kind and its box the front cell of `group`: a plain `mxCell` vertex with an absolute geometry, in the group's own box.
fn is_plain_front(group: &Cell, front: &Cell) -> bool {
    let close =
        |a: Rect, b: Rect| [(a.x, b.x), (a.y, b.y), (a.width, b.width), (a.height, b.height)].into_iter().all(|(a, b)| (a - b).abs() <= BOX_SLACK);
    !group.id.is_empty()
        && front.id.strip_suffix("_front") == Some(group.id.as_str())
        && front.role == Role::Shape
        && front.user.is_none()
        && matches!((group.rect, front.rect), (Some(a), Some(b)) if close(a, b))
}

/// The style a group with a front cell is read with: the front cell's, and after it the keys of the group's own that say its points and protection.
fn merged(own: &str, front: &str) -> String {
    let mut out = front.to_owned();
    for (key, value) in grammar::pieces(own).filter_map(|piece| piece.pair()) {
        if OWN_KEYS.contains(&key) {
            out.push(';');
            out.push_str(key);
            out.push('=');
            out.push_str(value);
        }
    }
    out
}
