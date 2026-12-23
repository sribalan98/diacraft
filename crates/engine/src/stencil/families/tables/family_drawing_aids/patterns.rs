//! **The pattern masters** of Custom Line Patterns and Custom Patterns - Scaled and - Unscaled (each spec's S-R7): a master is a pattern's definition, and its page is the tile
//! (`Catalog.pattern`; picking it in the Format Shape pane's fill or line pattern list, or `shape.format` with `fill_pattern_master` or `line_pattern_master`, fills or
//! strokes a shape with it). The tiles are DiaCraft's own drawings from each pattern's name and meaning (each spec's Q3): no reference tile crosses.
//!
//! * (ours, the Q16 default): the fill patterns repeat their tile, `PatternFlags` 4, and the scaled stencil's scale with the page, 16388; the line patterns are 1 (deformed
//!   along the line, not scaled: whether the reference scales them is unknown).
//! * **Pattern help** (ours): an ordinary master, no pattern: a framed note in DiaCraft's own words. Every other master of the three stencils is a pattern.
//! * Our rule: a line pattern's tile is a sample stroke through the middle of its box, four repeats of its dashes; its own line weight is the line's it is put on (S-R4
//!   of that spec). A dot tile is eight filled black dots half as tall as the box, with no line. A fill tile draws what repeats, its lines in the tile's own colour.

use super::build::{Figure, number};
use super::looks;
use super::spec::Extra;
use crate::stencil::bands::Ends;
use crate::stencil::family_general::figure::{E, Facts, Path, Seg, banded, h, w};
use crate::stencil::{MasterSpec, Units};

/// The fill tiles, in drawing words (shares of the tile, y up).
const FILLS: [(&str, &str); 55] = [
    ("brick-running-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    ("brick-english-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0 L 0 0.5; M 0.25 0.5 L 0.25 1; M 0.75 0.5 L 0.75 1"),
    ("herringbone-brick", "M 0 0 L 0.5 0.5 L 1 0; M 0 0.5 L 0.5 1 L 1 0.5; M 0.25 0.25 L 0 0.5; M 0.75 0.25 L 1 0.5; M 0.5 0.5 L 0.5 1"),
    ("brick", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    ("brick-and-stone", "M 0 0 L 1 0; M 0 0.33 L 1 0.33; M 0 1 L 1 1; M 0.5 0 L 0.5 0.33; M 0 0.33 L 0 1; M 0.6 0.33 L 0.6 1"),
    ("block-8x16-stretcher-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    (
        "block-8x16-with-joints",
        "M 0 0 L 1 0; M 0 0.02 L 1 0.02; M 0 0.5 L 1 0.5; M 0 0.52 L 1 0.52; M 0.5 0 L 0.5 0.5; M 0.52 0 L 0.52 0.5; M 0 0.5 L 0 1; M 0.02 0.5 L 0.02 1",
    ),
    ("block-8x8", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 0 L 0 0.5; M 0.5 0.5 L 0.5 1"),
    (
        "roof-shakes",
        "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0.2 0 L 0.2 0.45; M 0.55 0 L 0.55 0.5; M 0.8 0 L 0.8 0.4; M 0.1 0.5 L 0.1 0.95; M 0.4 0.5 L 0.4 1; M 0.7 0.5 L 0.7 0.9",
    ),
    ("diagonal-lines", "M 0 0 L 1 1"),
    ("diagonal-double-lines", "M 0 0 L 1 1; M 0.1 0 L 1 0.9; M 0 0.9 L 0.1 1"),
    (
        "diagonal-lines-solid-and-dashed",
        "M 0 0 L 1 1; M 0.5 0 L 0.6 0.1; M 0.7 0.2 L 0.8 0.3; M 0.9 0.4 L 1 0.5; M 0 0.5 L 0.1 0.6; M 0.2 0.7 L 0.3 0.8; M 0.4 0.9 L 0.5 1",
    ),
    ("diagonal-bands", "M 0 0 L 1 1; M 0.06 0 L 1 0.94; M 0 0.94 L 0.06 1; M 0.12 0 L 1 0.88; M 0 0.88 L 0.12 1"),
    ("diagonal-lines-solid-and-double", "M 0 0 L 1 1; M 0.5 0 L 1 0.5; M 0 0.5 L 0.5 1; M 0.6 0 L 1 0.4; M 0 0.4 L 0.6 1"),
    ("diagonal-dash-dot-lines", "M 0 0 L 0.6 0.6; M 0.75 0.75 L 0.8 0.8"),
    ("diagonal-cross-hatch", "M 0 0 L 1 1; M 1 0 L 0 1"),
    ("diagonal-cross-hatch-dashed", "M 0 0 L 1 1; M 1 0 L 0.75 0.25; M 0.6 0.4 L 0.4 0.6; M 0.25 0.75 L 0 1"),
    ("dashed-lines-iso-02", "M 0 0.5 L 0.6 0.5"),
    ("dashed-lines-iso-03", "M 0 0.5 L 0.4 0.5"),
    ("line", "M 0 0.5 L 1 0.5"),
    ("dash", "M 0 0.25 L 0.5 0.25; M 0.5 0.75 L 1 0.75"),
    ("cross", "M 0.35 0.5 L 0.65 0.5; M 0.5 0.35 L 0.5 0.65"),
    ("angle", "M 0.3 0.7 L 0.3 0.3 L 0.7 0.3"),
    (
        "stars",
        "S 0.25 0.36 0.28 0.29 0.35 0.29 0.29 0.25 0.31 0.18 0.25 0.22 0.19 0.18 0.21 0.25 0.15 0.29 0.22 0.29; S 0.75 0.86 0.78 0.79 0.85 0.79 0.79 0.75 0.81 0.68 0.75 0.72 0.69 0.68 0.71 0.75 0.65 0.79 0.72 0.79",
    ),
    ("triangle", "~G 0.15 0.1 0.35 0.1 0.25 0.35; ~G 0.65 0.6 0.85 0.6 0.75 0.85"),
    ("tessellated-triangles", "M 0 0 L 1 1; M 1 0 L 0 1; M 0 0.5 L 1 0.5"),
    ("zigzag", "M 0 0.3 L 0.5 0.7 L 1 0.3"),
    ("square", "M 0 0 L 1 0; M 0 0 L 0 1"),
    ("box", "M 0 0 L 1 0; M 0 0 L 0 1; ~R 0.25 0.25 0.75 0.75"),
    ("hexagons", "M 0 0.5 L 0.17 0 L 0.5 0 L 0.67 0.5 L 0.5 1 L 0.17 1 L 0 0.5; M 0.67 0.5 L 1 0.5"),
    ("honeycomb", "M 0 0.5 L 0.17 0 L 0.5 0 L 0.67 0.5 L 0.5 1 L 0.17 1 L 0 0.5; M 0.67 0.5 L 1 0.5"),
    ("net", "M 0 0 L 1 0; M 0 0 L 0 1; M 0.5 0 L 0.5 1; M 0 0.5 L 1 0.5"),
    ("net3", "M 0 0 L 1 0; M 0 0 L 1 1; M 1 0 L 0 1"),
    ("grate", "M 0 0.5 L 1 0.5"),
    ("houndstooth", "S 0 0 0.5 0 0.5 0.25 0.75 0.5 0.5 0.5 0.25 0.25 0 0.25; S 0.5 0.5 1 0.5 1 0.75 1 1 0.75 0.75 0.5 0.75"),
    ("dots", "D 0.25 0.25 0.12; D 0.75 0.75 0.12"),
    (
        "parquet",
        "M 0 0 L 1 0; M 0 0 L 0 1; M 0 0.17 L 0.5 0.17; M 0 0.33 L 0.5 0.33; M 0.5 0 L 0.5 1; M 0 0.5 L 1 0.5; M 0.67 0.5 L 0.67 1; M 0.83 0.5 L 0.83 1",
    ),
    ("brass", "M 0 0.25 L 1 0.25; M 0 0.75 L 0.3 0.75; M 0.5 0.75 L 0.8 0.75"),
    ("steel", "M 0 0 L 1 1; M 0.25 0 L 1 0.75; M 0 0.75 L 0.25 1"),
    ("plasti", "M 0 0.1 L 1 0.1; M 0 0.3 L 1 0.3; M 0 0.5 L 1 0.5"),
    ("plast", "M 0.1 0.5 L 0.6 0.5"),
    ("cork", "M 0 0 L 1 1; M 0.3 0.5 L 0.5 0.3; M 0.6 0.8 L 0.8 0.6"),
    ("clay", "M 0 0.2 L 0.3 0.2; M 0 0.4 L 0.3 0.4; M 0 0.6 L 0.3 0.6; M 0.5 0.7 L 0.8 0.7"),
    ("concrete", "~G 0.1 0.1 0.25 0.12 0.15 0.25; ~G 0.6 0.5 0.75 0.55 0.62 0.68; D 0.4 0.8 0.02; D 0.85 0.2 0.02"),
    ("sand-and-concrete", "M 0 0 L 1 1; D 0.7 0.3 0.04; D 0.3 0.7 0.04"),
    ("insulation", "M 0 0.5 A 0.5 0.5 0.25 0.9; M 0.5 0.5 A 1 0.5 0.75 0.1"),
    ("flex", "M 0 0.5 A 0.5 0.5 0.25 0.8"),
    ("trans", "M 0 0.5 L 0.4 0.5"),
    ("roof-tiles", "M 0 0.25 L 0.4 0.25; M 0.5 0.75 L 0.9 0.75"),
    ("earth", "M 0.1 0.1 L 0.4 0.1; M 0.1 0.2 L 0.4 0.2; M 0.1 0.3 L 0.4 0.3; M 0.6 0.6 L 0.6 0.9; M 0.7 0.6 L 0.7 0.9; M 0.8 0.6 L 0.8 0.9"),
    (
        "grass",
        "M 0.3 0.3 L 0.25 0.45; M 0.3 0.3 L 0.3 0.47; M 0.3 0.3 L 0.35 0.45; M 0.75 0.75 L 0.7 0.9; M 0.75 0.75 L 0.75 0.92; M 0.75 0.75 L 0.8 0.9",
    ),
    ("swamp", "M 0.1 0.2 L 0.6 0.2; M 0.35 0.2 L 0.3 0.35; M 0.35 0.2 L 0.35 0.37; M 0.35 0.2 L 0.4 0.35"),
    ("mudstone", "M 0 0.3 L 0.4 0.3; M 0.5 0.3 L 0.8 0.3; M 0.2 0.7 L 0.7 0.7"),
    ("dolomite", "M 0 0.25 L 1 0.25; M 0 0.75 L 1 0.75; M 0.3 0.25 L 0.35 0.75; M 0.8 0.75 L 0.85 1; M 0.8 0 L 0.85 0.25"),
    ("none", ""),
];

/// The dashes of one period of a line pattern, as shares of the period: (dash, gap) pairs in order; a dot is a dash of 0.02.
fn period(family: &str) -> (&'static [(f64, f64)], usize) {
    const BORDER: [(f64, f64); 3] = [(0.5, 0.12), (0.02, 0.12), (0.02, 0.22)];
    const CENTER: [(f64, f64); 2] = [(0.65, 0.1), (0.15, 0.1)];
    const DASHDOT: [(f64, f64); 2] = [(0.6, 0.15), (0.02, 0.23)];
    const DASHED: [(f64, f64); 1] = [(0.7, 0.3)];
    const DIVIDE: [(f64, f64); 3] = [(0.5, 0.1), (0.02, 0.1), (0.02, 0.26)];
    const DOT: [(f64, f64); 1] = [(0.04, 0.96)];
    const HIDDEN: [(f64, f64); 1] = [(0.6, 0.4)];
    const PHANTOM: [(f64, f64); 3] = [(0.55, 0.08), (0.1, 0.08), (0.1, 0.09)];
    match family {
        "border" => (&BORDER, 4),
        "center" => (&CENTER, 4),
        "dashdot" => (&DASHDOT, 4),
        "dashed" => (&DASHED, 4),
        "divide" => (&DIVIDE, 4),
        "dot" => (&DOT, 8),
        "hidden" => (&HIDDEN, 4),
        _ => (&PHANTOM, 4),
    }
}

/// Draws a line pattern's tile.
#[expect(clippy::cast_precision_loss, reason = "the line pattern repeats at most eight times, exact in f64")]
pub(super) fn draw_line(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    if short == "pattern-help" {
        help(fig);
        return;
    }
    let family = short.trim_end_matches("x2").trim_end_matches('2');
    let (dashes, repeats) = period(family);
    let mut segs = Vec::new();
    for r in 0..repeats {
        let mut at = r as f64 / repeats as f64;
        for (dash, gap) in dashes {
            let (dash, gap) = (dash / repeats as f64, gap / repeats as f64);
            segs.push(Seg::Move(w(at), h(0.5)));
            segs.push(Seg::Line(w((at + dash).min(1.0)), h(0.5)));
            at += dash + gap;
        }
    }
    let sample = Path { segs, fill: false, stroke: true, hidden: None };
    if family == "dot" {
        // The dots' own line is off (M13, "18. Dot2" and "19. DotX2": LinePattern 0, FillForegnd 0),
        // so each dot is a filled band, half as wide as the tile is tall, in the fill's colour.
        let size = (facts.metric_mm.0 / 25.4, facts.metric_mm.1 / 25.4);
        for dot in banded(&[sample], size, size.1 * 0.5, Ends::Round) {
            fig.pen.path(dot);
        }
        fig.cell("FillForegnd", number(0.0));
    } else {
        fig.pen.path(sample);
    }
    // An invisible box gives the tile its painted size.
    looks::words(fig, "^R 0 0 1 1");
}

/// Draws a fill pattern's tile.
pub(super) fn draw_fill(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    if short == "pattern-help" {
        help(fig);
        return;
    }
    match FILLS.iter().find(|(id, _)| *id == short) {
        Some((_, text)) if !text.is_empty() => looks::words(fig, &format!("^R 0 0 1 1; {text}")),
        _ => looks::plain(facts, fig),
    }
}

/// Pattern help: a framed note in DiaCraft's words.
fn help(fig: &mut Figure) {
    looks::outline(fig);
    fig.pen.words("This stencil holds patterns. While it is open, pick one in the Format Shape pane's pattern lists.");
    let _ = E::N(0.0);
}
