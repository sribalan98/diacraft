//! What the router needs of a shape that may be an obstacle: the candidate the scene keeps, whose placeability depends on whether a connector is glued to it.

use super::{Bounds, NotObstacle, ObjKind};

/// What the router needs of a shape that may be an obstacle: the candidate the scene keeps, whose placeability depends on whether a connector is glued to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ObstacleFacts {
    pub id: u32,
    /// Its box on the page.
    pub bounds: Bounds,
    /// The flags of its effective `ObjType`.
    pub flags: u8,
    pub kind: ObjKind,
    /// `ShapePermeableX` is 1: level legs go through it.
    pub pass_x: bool,
    /// `ShapePermeableY` is 1: upright legs go through it.
    pub pass_y: bool,
    /// Every layer it is on is hidden (a shape on no layer is not).
    pub hidden: bool,
}

impl ObstacleFacts {
    /// Whether the shape is an obstacle when a connector is glued to it (`glued`) or none is: rules 2 and 3, or the reason it is none.
    pub(crate) fn check(&self, glued: bool) -> Result<(), NotObstacle> {
        let kind = self.kind;
        if kind.neither {
            Err(NotObstacle::Neither)
        } else if kind.members && !kind.placeable {
            Err(NotObstacle::GroupMembers)
        } else if !(kind.placeable || kind.undecided && glued) {
            Err(if kind.routable { NotObstacle::Routable } else { NotObstacle::NotPlaced })
        } else if self.hidden {
            Err(NotObstacle::Hidden)
        } else {
            Ok(())
        }
    }

    /// Whether the shape is an obstacle when `glued` says whether a connector is glued to it.
    pub(crate) fn is_obstacle(&self, glued: bool) -> bool {
        self.check(glued).is_ok()
    }
}
