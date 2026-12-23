//! The first batch's Comm-link as it was before the spec gave `network.comm-link` its length, frame and Shape Data: a fixed one-dimensional zigzag of five legs, 1.5 inches long and
//! 0.2 inch across its line (a copy of `network.rs` under an id of its own), for the tests of the `.odg` writer whose subject is a polyline figure.

use super::SERIES;
use crate::stencil::dress::More;
use crate::stencil::look::{ConnectorLook, Flag, LineEnd};
use crate::stencil::{Co, MasterSpec, Outline, PathSpec, Seg, fk, fw};

const Z: Co = fw(0.0);
const W: Co = fw(1.0);

/// The zigzag: five legs, 0.1 inch to each side of the line, by fixed lengths.
static ZIGZAG: [PathSpec; 1] = [PathSpec {
    fill: false,
    segs: &[
        Seg::Move(Z, Z),
        Seg::Line(fw(0.2), fk(0.1)),
        Seg::Line(fw(0.4), fk(-0.1)),
        Seg::Line(fw(0.6), fk(0.1)),
        Seg::Line(fw(0.8), fk(-0.1)),
        Seg::Line(W, Z),
    ],
    no_show: Flag::Off,
    no_line: Flag::Off,
}];

pub(super) static MASTERS: [MasterSpec; 1] = [MasterSpec {
    id: "legacy.comm-link",
    name: "Legacy Comm-link",
    width: 1.5,
    height: 0.0,
    identity: (SERIES, 21),
    more: &More::NONE,
    outline: Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &ZIGZAG },
    points: &[],
}];
