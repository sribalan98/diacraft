//! The first batch's gane-sarson masters as they were before the spec's figures took their ids: test-only copies under ids, names
//! and a series of their own (`legacy.gane-sarson.<id>`, series 905), for the tests whose subject is an operation on such a shape (compartments that follow their text, a group, a
//! connector glued to its points) rather than the master itself (`synthetic::legacy`).
#![allow(dead_code, reason = "a copy of a first-batch module: what its masters do not read is kept as it was")]
use crate::stencil::{Co, ConnectorLook, Flag, MasterSpec, More, Outline, PathSpec, SIDES, Seg, TextBox, fh, fw, pt};

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);

const R: Co = corner(0.0, 0.0, 1.0);
const WR: Co = corner(1.0, 0.0, -1.0);
const HR: Co = corner(0.0, 1.0, -1.0);

// A quarter-circle's midpoint is (1 - sqrt(.5)) radii from its bounding corner.
const INSET: f64 = 0.2928932188134524;
const Q: Co = corner(0.0, 0.0, INSET);
const WQ: Co = corner(1.0, 0.0, -INSET);
const HQ: Co = corner(0.0, 1.0, -INSET);
const LABEL: TextBox = TextBox { x: 0.08, y: 0.08, w: 0.84, h: 0.84 };

pub(in crate::stencil::synthetic) static MASTERS: [MasterSpec; 4] = [
    MasterSpec {
        id: "legacy.gane-sarson.interface",
        name: "Legacy Interface",
        width: 1.6,
        height: 0.9,
        identity: (905, 1),
        more: &More::PLACEABLE,
        outline: Outline::Paths {
            paths: &[PathSpec {
                fill: true,
                segs: &[Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)],
                no_show: Flag::Off,
                no_line: Flag::Off,
            }],
            text: LABEL,
        },
        points: &SIDES,
    },
    MasterSpec {
        id: "legacy.gane-sarson.process",
        name: "Legacy Process",
        width: 1.6,
        height: 1.0,
        identity: (905, 2),
        more: &More::PLACEABLE,
        outline: Outline::Paths {
            paths: &[PathSpec {
                fill: true,
                no_show: Flag::Off,
                no_line: Flag::Off,
                segs: &[
                    Seg::Move(R, Z),
                    Seg::Line(WR, Z),
                    Seg::Arc { to: (W, R), via: (WQ, Q) },
                    Seg::Line(W, HR),
                    Seg::Arc { to: (WR, H), via: (WQ, HQ) },
                    Seg::Line(R, H),
                    Seg::Arc { to: (Z, HR), via: (Q, HQ) },
                    Seg::Line(Z, R),
                    Seg::Arc { to: (R, Z), via: (Q, Q) },
                ],
            }],
            text: LABEL,
        },
        points: &SIDES,
    },
    MasterSpec {
        id: "legacy.gane-sarson.data-store",
        name: "Legacy Data Store",
        width: 1.8,
        height: 0.8,
        identity: (905, 3),
        more: &More::PLACEABLE,
        // One open, unfilled path: neither page rendering nor preview may close its right side.
        outline: Outline::Paths {
            paths: &[PathSpec {
                fill: false,
                segs: &[Seg::Move(W, H), Seg::Line(Z, H), Seg::Line(Z, Z), Seg::Line(W, Z)],
                no_show: Flag::Off,
                no_line: Flag::Off,
            }],
            text: LABEL,
        },
        points: &[pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 1.0, 1.0, 0.0)],
    },
    MasterSpec {
        id: "legacy.gane-sarson.data-flow",
        name: "Legacy Data Flow",
        width: 1.5,
        height: 0.0,
        identity: (905, 4),
        more: &More::NONE,
        outline: Outline::Connector(ConnectorLook::DATA_FLOW),
        points: &[],
    },
];

/// A corner coordinate: shares of width, height and the shorter side. The radius
/// is .12 of that shorter side even after a nonuniform resize.
const fn corner(w: f64, h: f64, radius: f64) -> Co {
    Co { w, h, min: radius * 0.12, k: 0.0, rad: 0.0, rs: 0.0 }
}
