//! The words the figures of the core Flowchart families are written in. A vertex is a pair of shares of the box, `(x of Width, y of Height)`, unless a macro says otherwise; every
//! figure is DiaCraft's own, drawn from the words of the clean per-master specs under `/` (each master's M18, "our own look"), with the connection points and the text blocks of
//! M7 and M6.

use crate::stencil::{Flag, PathSpec, Point, Seg, TextBox, fh, fw, pc};

#[macro_use]
mod draw_macro {
    /// A filled polygon through shares of the box, closed: `poly![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]`.
    macro_rules! poly {
        (($x0:expr, $y0:expr) $(, ($x:expr, $y:expr))* $(,)?) => {
            $crate::stencil::family_flowchart::draw::solid(&[
                $crate::stencil::Seg::Move($crate::stencil::fw($x0), $crate::stencil::fh($y0)),
                $($crate::stencil::Seg::Line($crate::stencil::fw($x), $crate::stencil::fh($y)),)*
                $crate::stencil::Seg::Line($crate::stencil::fw($x0), $crate::stencil::fh($y0)),
            ])
        };
    }

    /// A stroke through shares of the box, not closed.
    macro_rules! line {
        (($x0:expr, $y0:expr) $(, ($x:expr, $y:expr))+ $(,)?) => {
            $crate::stencil::family_flowchart::draw::open(&[
                $crate::stencil::Seg::Move($crate::stencil::fw($x0), $crate::stencil::fh($y0)),
                $($crate::stencil::Seg::Line($crate::stencil::fw($x), $crate::stencil::fh($y)),)+
            ])
        };
    }

    /// An ellipse that fills the part of the box between the shares `(left, bottom)` and `(right, top)`, in two halves.
    macro_rules! disc {
        ($left:expr, $bottom:expr, $right:expr, $top:expr) => {{
            const L: f64 = $left;
            const B: f64 = $bottom;
            const R: f64 = $right;
            const T: f64 = $top;
            $crate::stencil::family_flowchart::draw::solid(&[
                $crate::stencil::family_flowchart::draw::to(L, (B + T) / 2.0),
                $crate::stencil::family_flowchart::draw::curve((R, (B + T) / 2.0), ((L + R) / 2.0, T), (R - L) / 2.0, (T - B) / 2.0),
                $crate::stencil::family_flowchart::draw::curve((L, (B + T) / 2.0), ((L + R) / 2.0, B), (R - L) / 2.0, (T - B) / 2.0),
            ])
        }};
    }

    pub(crate) use disc;
    pub(crate) use line;
    pub(crate) use poly;
}

pub(super) use draw_macro::{disc, line, poly};

/// The whole box.
pub(super) const BOX: PathSpec = poly![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The whole ellipse of the box.
pub(super) const OVAL: PathSpec = solid(&[Seg::Ellipse]);

/// A path that takes the fill.
pub(super) const fn solid(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path that only strokes (`NoFill` 1).
pub(super) const fn open(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A filled path shown only where the formula `no_show` is false.
pub(super) const fn shown_when_false(no_show: &'static str, fill: bool, segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill, segs, no_show: Flag::Formula(no_show), no_line: Flag::Off }
}

pub(in crate::stencil) const fn text(x: f64, y: f64, w: f64, h: f64) -> TextBox {
    TextBox { x, y, w, h }
}

/// A connection point at the shares `(fx, fy)` of the box, with the direction `(dx, dy)`.
pub(super) const fn at(fx: f64, fy: f64, dx: f64, dy: f64) -> Point {
    pc(fw(fx), fh(fy), dx, dy)
}

/// A circular arc through three shares of the box, from the pen to `to` through `via`.
pub(super) const fn bow(to: (f64, f64), via: (f64, f64)) -> Seg {
    Seg::Arc { to: (fw(to.0), fh(to.1)), via: (fw(via.0), fh(via.1)) }
}

/// An arc of an ellipse whose axes are along the box's, with semi-axes `rx` of the width and `ry` of the height, from the pen to `to` through `via` (shares of the box).
pub(super) const fn curve(to: (f64, f64), via: (f64, f64), rx: f64, ry: f64) -> Seg {
    Seg::Half { to: (fw(to.0), fh(to.1)), via: (fw(via.0), fh(via.1)), rx: fw(rx), ry: fh(ry) }
}

/// A move to the shares `(x, y)`.
pub(super) const fn to(x: f64, y: f64) -> Seg {
    Seg::Move(fw(x), fh(y))
}

/// A line to the shares `(x, y)`.
pub(super) const fn on(x: f64, y: f64) -> Seg {
    Seg::Line(fw(x), fh(y))
}
