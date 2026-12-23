//! How a stencil's space goes into the box of a shape.

use super::{At, Drawing, P};
use crate::model::figures::outlines::{Coord, Ctx, Pnt, Scale};
use crate::style::Direction;

/// How a stencil's space goes into the box of a shape.
pub(super) struct Space {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) fixed: bool,
    /// The box the stencil is built in, in px.
    pub(super) frame: (f64, f64),
    pub(super) direction: Direction,
    pub(super) flip: (bool, bool),
}

impl Space {
    pub(super) fn new(drawing: &Drawing, ctx: &Ctx<'_>, flip: (bool, bool)) -> Space {
        let frame = if ctx.quarter() { (ctx.h, ctx.w) } else { (ctx.w, ctx.h) };
        Space { w: drawing.w, h: drawing.h, fixed: drawing.fixed, frame, direction: ctx.direction, flip }
    }

    /// The place of the stencil's point `p`.
    pub(super) fn at(&self, p: P) -> At {
        if self.fixed {
            At { ku: 0.5, uu: p.0 - self.w / 2.0, kv: 0.5, uv: p.1 - self.h / 2.0 }
        } else {
            At { ku: p.0 / self.w, uu: 0.0, kv: p.1 / self.h, uv: 0.0 }
        }
    }

    /// The scale `MIN(Width*a, Height*b)` given as shares `x` of the built frame's width and `y` of its height, which are the box's height and width after a quarter turn.
    pub(super) fn scale(&self, x: f64, y: f64) -> Scale {
        match self.direction {
            Direction::South | Direction::North => Scale { w: y, h: x },
            Direction::East | Direction::West => Scale { w: x, h: y },
        }
    }

    /// The scale of a fixed stencil: the smaller of the two ratios.
    pub(super) fn fixed_scale(&self) -> Scale {
        if self.fixed { self.scale(1.0 / self.w, 1.0 / self.h) } else { Scale::NONE }
    }

    /// A place of the built frame as a point of the model, turned and mirrored, y up.
    pub(super) fn point(&self, a: At) -> Pnt {
        let (mut x, mut y) = match self.direction {
            Direction::East => ((a.ku, a.uu), (a.kv, a.uv)),
            Direction::South => ((1.0 - a.kv, -a.uv), (a.ku, a.uu)),
            Direction::West => ((1.0 - a.ku, -a.uu), (1.0 - a.kv, -a.uv)),
            Direction::North => ((a.kv, a.uv), (1.0 - a.ku, -a.uu)),
        };
        if self.flip.0 {
            x = (1.0 - x.0, -x.1);
        }
        if self.flip.1 {
            y = (1.0 - y.0, -y.1);
        }
        Pnt { x: Coord { k: x.0, u: x.1 }, y: Coord { k: 1.0 - y.0, u: -y.1 } }
    }

    pub(super) fn map(&self, p: P) -> Pnt {
        self.point(self.at(p))
    }

    /// A direction `d` of the stencil's space as a direction of the model, in px, y up.
    pub(super) fn vector(&self, d: P) -> P {
        let (sx, sy) = if self.fixed {
            let s = (self.frame.0 / self.w).min(self.frame.1 / self.h);
            (s, s)
        } else {
            (self.frame.0 / self.w, self.frame.1 / self.h)
        };
        let (u, v) = (d.0 * sx, d.1 * sy);
        let (mut x, mut y) = match self.direction {
            Direction::East => (u, v),
            Direction::South => (-v, u),
            Direction::West => (-u, -v),
            Direction::North => (v, -u),
        };
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        (x, -y)
    }

    /// The box's size in px, as the model has it: width and height.
    pub(super) fn box_size(&self) -> (f64, f64) {
        match self.direction {
            Direction::South | Direction::North => (self.frame.1, self.frame.0),
            Direction::East | Direction::West => self.frame,
        }
    }
}
