//! How the two shapes of one connector line up with each other.
//!
//! The boxes say whether the two are nearly in line already, and along which axis ([`lie_of`]), and whether they are further apart than a line of four spacings ([`far_of`]). A
//! shape that is lined up goes to the middle line of its parent, whatever the connector is glued to. Both are read where the shapes stand before the command.

use super::super::scope::{Alignment, Piece};
use super::super::spacing::within_line;
use super::super::turn::{Rect, TOUCH};
use crate::draw::route::P;

/// How the box of a child lies to the box of its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// Beside it: the child is moved up or down into line.
    Level,
    /// Over or under it: the child is moved left or right into line.
    Upright,
    /// Neither: the child keeps its offset.
    Slanted,
}

/// A connector as Auto Align follows it: from the shape it begins on, the parent, to the shape it ends on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Link {
    pub from: usize,
    pub to: usize,
    pub lie: Lie,
    /// Whether the child is too far from its parent to be lined up with it ([`far_of`]).
    pub far: bool,
}

/// The limit of "almost aligned": the boxes are apart along one axis and share some of the other. Boxes that only touch are apart, as Auto Space's columns have it.
pub(super) fn lie_of(parent: Rect, child: Rect) -> Lie {
    let share = |a: (f64, f64), b: (f64, f64)| a.0 < b.1 - TOUCH && b.0 < a.1 - TOUCH;
    match (share((parent.0, parent.2), (child.0, child.2)), share((parent.1, parent.3), (child.1, child.3))) {
        (false, true) => Lie::Level,
        (true, false) => Lie::Upright,
        _ => Lie::Slanted,
    }
}

/// Whether a level or an upright pair is further apart along its link than Auto Space's line: more than four times the `spacing` of that axis, a gap on the line counting as
/// near (the bound of [`within_line`]). Such a child keeps its offset, as a slanted one does. A slanted pair is never far.
pub(super) fn far_of(lie: Lie, parent: Rect, child: Rect, spacing: P) -> bool {
    let apart = |a: (f64, f64), b: (f64, f64)| (b.0 - a.1).max(a.0 - b.1);
    let (gap, spacing) = match lie {
        Lie::Level => (apart((parent.0, parent.2), (child.0, child.2)), spacing.0),
        Lie::Upright => (apart((parent.1, parent.3), (child.1, child.3)), spacing.1),
        Lie::Slanted => return false,
    };
    !within_line(gap, spacing)
}

/// The connectors of `read` as links, in the order they are drawn. `limit` is the page's two spacings when the link length counts (nothing selected), `None` when it does not.
pub(super) fn links_of(read: &Alignment, limit: Option<P>) -> Vec<Link> {
    let pieces: Vec<&Piece> = read.pieces().collect();
    read.joints
        .iter()
        .filter_map(|joint| {
            let [from, to] = joint.ends;
            let (parent, child) = (*pieces.get(from)?, *pieces.get(to)?);
            let lie = lie_of(parent.extent(), child.extent());
            let far = limit.is_some_and(|spacing| far_of(lie, parent.extent(), child.extent(), spacing));
            Some(Link { from, to, lie, far })
        })
        .collect()
}
