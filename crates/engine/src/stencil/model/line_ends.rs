//! The hidden line-end masters (DD18): a line end of DiaCraft's own form (a filled diamond
//! for UML composition) is a hidden built-in master, in no stencil, so no listing, window or search shows it.
//!
//! A connector that uses one names it in `More::brings`, so that `ensure_master` copies it into the drawing first; the masters are series 22 in their
//! GUIDs (`D1AC0016-...`, ids `line-end.<name>`). A master is written so that any program that follows the documented rule draws it, since another
//! program meets it in a saved file: its `PatternFlags` ([`pattern_flags`]), its pin on its tip ([`pin_at_tip`]), a
//! square alignment box as tall as the line is heavy at Medium size, and a filled section with no outline in black, which DiaCraft draws in
//! the line's colour, as it does every mark.

use crate::stencil::{Dress, Flag, MasterSpec, More, Outline, PathSpec, Seg, TextBox, fh, fw, mix};

/// The prefix of the id of every hidden line end.
const ID_PREFIX: &str = "line-end.";

/// `PatternFlags` of a line end that turns with the line and is not scaled: bit 2.
const LINE_END: u32 = 2;

/// The side of the filled diamond's alignment box, in inches: its `Width` and its `Height`, `h`. Any size gives the same end, which is as tall as the weight; this one keeps the
/// numbers of the figure (a diamond 1 inch long and half an inch across) in a range a person reading the master finds ordinary.
const BOX: f64 = 0.05;

/// The filled diamond: the tip on the pin at the middle of the box's right edge, the sides `10 h` behind the tip and `5 h` above and below the line, the back `20 h` behind the tip,
/// back to the tip. A line of the rows of `Width` and `Height`, so that a resize of the master moves every vertex with it.
static FILLED_DIAMOND_PATH: [PathSpec; 1] = [PathSpec {
    fill: true,
    segs: &[
        Seg::Move(fw(1.0), fh(0.5)),
        Seg::Line(mix(1.0, -10.0), fh(5.5)),
        Seg::Line(mix(1.0, -20.0), fh(0.5)),
        Seg::Line(mix(1.0, -10.0), fh(-4.5)),
        Seg::Line(fw(1.0), fh(0.5)),
    ],
    no_show: Flag::Off,
    no_line: Flag::On,
}];

/// What the filled diamond's shape wears: a solid black fill and no outline, for a program that draws a master by its own look.
static FILLED_DIAMOND_DRESS: Dress = Dress { fill: Some("RGB(0,0,0)"), fill_pattern: Some(1), line_pattern: Some(Flag::Off), ..Dress::NONE };

static HIDDEN_FILLED_DIAMOND: More = More { dress: Some(&FILLED_DIAMOND_DRESS), hidden: true, brings: &[] };

/// The hidden line ends, in no stencil: [`crate::stencil::find_any`] finds them for the connectors that bring them.
pub(in crate::stencil) static MASTERS: [MasterSpec; 1] = [MasterSpec {
    id: "line-end.filled-diamond",
    name: crate::stencil::names::master("line-end.filled-diamond"),
    width: BOX,
    height: BOX,
    identity: (22, 1),
    outline: Outline::Paths { paths: &FILLED_DIAMOND_PATH, text: TextBox::FULL },
    points: &[],
    more: &HIDDEN_FILLED_DIAMOND,
}];

/// The `PatternFlags` of the master `spec` is built with: 2 for a line end, 0 for every other master of the catalogue.
pub(in crate::stencil) fn pattern_flags(spec: &MasterSpec) -> u32 {
    if spec.id.starts_with(ID_PREFIX) { LINE_END } else { 0 }
}

/// Puts the pin of a line end on its tip, the middle of its right edge: `LocPinX` is `Width` where the generic master puts it at the middle of the box. Any other master is
/// left as it is built. `width` and `height` are the master's default size.
pub(in crate::stencil) fn pin_at_tip(
    spec: &MasterSpec,
    cells: &mut std::collections::BTreeMap<diacraft_doc::CellName, diacraft_doc::Cell>,
    width: f64,
    height: f64,
) {
    if pattern_flags(spec) == LINE_END {
        crate::stencil::put(cells, "LocPinX", crate::stencil::length_formula("Width", width));
        crate::stencil::put(cells, "LocPinY", crate::stencil::length_formula("Height*0.5", height * 0.5));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/line_ends/tests.rs"]
mod tests;
