//! The path builders and segment helpers of the Business Process figures.

use crate::stencil::{Flag, PathSpec, Seg, fh, fw};

/// A path that takes the fill.
pub(super) const fn solid(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path that only strokes.
pub(super) const fn open(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path drawn only while `hidden` is false.
pub(super) const fn unless(hidden: &'static str, fill: bool, segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill, segs, no_show: Flag::Formula(hidden), no_line: Flag::Off }
}

/// A path that takes the fill and draws no line.
pub(super) const fn paper(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::On }
}

pub(super) const fn to(x: f64, y: f64) -> Seg {
    Seg::Move(fw(x), fh(y))
}

pub(super) const fn on(x: f64, y: f64) -> Seg {
    Seg::Line(fw(x), fh(y))
}

/// A circular or elliptical arc to `to` through `via`, its semi-axes `rx` of the width and `ry` of the height.
pub(super) const fn arc(to: (f64, f64), via: (f64, f64), rx: f64, ry: f64) -> Seg {
    Seg::Half { to: (fw(to.0), fh(to.1)), via: (fw(via.0), fh(via.1)), rx: fw(rx), ry: fh(ry) }
}
