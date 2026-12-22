//! What Auto Align reads of a page: the shapes that connectors join, and the connectors between them.
//!
//! The shapes are those Auto Space spaces ([`read_autospace`]), and the joined ones on a locked layer beside them: these stay, and the shapes joined to them line up with them.
//! A connector that leads to a shape that goes along with another (a container's member, a callout) joins nothing here.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef};

use super::{Closing, Piece, Problem, Scope, glue_ends, join_graphics, read_autospace, tops_and_wires};
use crate::draw::scan;

/// A connector that joins two shapes: the shape it begins on, then the shape it ends on.
#[derive(Clone, Debug)]
pub(in crate::draw::relayout) struct Joint {
    /// The places of the two in [`Alignment::pieces`].
    pub ends: [usize; 2],
}

/// What Auto Align reads of a page ([`read_alignment`]).
#[derive(Debug)]
pub(in crate::draw::relayout) struct Alignment {
    /// The shapes as Auto Space reads them, those on a locked layer apart ([`Scope::held`]).
    pub scope: Scope,
    /// How Auto Space closes the gaps between these shapes.
    pub closing: Closing,
    /// The connectors that join two of the shapes, in the order they are drawn.
    pub joints: Vec<Joint>,
}

impl Alignment {
    /// Every shape read: those that may move, then those on a locked layer.
    pub(in crate::draw::relayout) fn pieces(&self) -> impl Iterator<Item = &Piece> {
        self.scope.nodes.iter().chain(&self.scope.held)
    }
}

/// Reads what Auto Align lines up on page `page`: the joined shapes of the page when `ids` is `None`, the chains of the joined shapes of a selection, and nothing for
/// a selection that holds no joined shape.
pub(in crate::draw::relayout) fn read_alignment(doc: &Document, page: u32, ids: Option<&[u32]>) -> Result<Alignment, Problem> {
    let (mut scope, closing) = read_autospace(doc, page, ids)?;
    if closing == Closing::Every {
        let scope = Scope { inside_groups: scope.inside_groups, ..Scope::default() };
        return Ok(Alignment { scope, closing, joints: Vec::new() });
    }
    join_graphics(doc, page, &mut scope.held)?;
    let joints = joints_of(doc, page, &scope)?;
    Ok(Alignment { scope, closing, joints })
}

/// The connectors at the top of the page that join two shapes of the scope, in the order they are drawn: one pass over the page's top list, one over its `Connect` rows, and one walk of
/// the page for the shapes inside groups that an end is glued to.
fn joints_of(doc: &Document, page: u32, scope: &Scope) -> Result<Vec<Joint>, Problem> {
    let ends = glue_ends(doc, page);
    let (page_tops, wires) = tops_and_wires(doc, page, &ends)?;
    let top_ids: Vec<u32> = page_tops.iter().map(|(id, _)| *id).collect();
    let tops: HashMap<u32, ShapeRef> = page_tops.into_iter().collect();
    let inside: HashSet<u32> =
        wires.iter().filter_map(|(id, _)| ends.get(id)).flatten().flatten().copied().filter(|id| !tops.contains_key(id)).collect();
    let inside = scan::find_named(doc, page, &inside)?;
    let index: HashMap<u32, usize> = scope.nodes.iter().chain(&scope.held).enumerate().map(|(i, piece)| (piece.id, i)).collect();
    // The shape of the scope that an end glued to the shape `id` joins.
    let end_of = |id: u32| -> Option<usize> {
        let at = tops.get(&id).or_else(|| inside.get(&id))?;
        let top = top_ids.get(usize::try_from(*at.path.first()?).ok()?)?;
        index.get(top).copied()
    };
    let joint_of = |wire: u32| -> Option<Joint> {
        let [Some(a), Some(b)] = *ends.get(&wire)? else { return None };
        let (from, to) = (end_of(a)?, end_of(b)?);
        (from != to).then_some(Joint { ends: [from, to] })
    };
    Ok(wires.iter().filter_map(|(wire, _)| joint_of(*wire)).collect())
}
