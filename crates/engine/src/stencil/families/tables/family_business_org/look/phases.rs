//! The designs of the position looks with shapes and parts of their own: Tab, Stack, Raised and Compact.

use crate::formatting::Rgb;

use super::super::spec::Kind;
use super::{
    Design, Figure, Fill, INK, Member, Path, SOFT, Step, WHITE, Words, X, card, dark, darken, frame_member, group_card, look_member, rect, region,
    round_box, rule_over, square, tint, weight,
};

/// The Staff's frame is the square at its left end, the whole height (M4: 0.25 by 0.25 in on a 1 by 0.25 in box).
pub(super) fn left_frame(kind: Kind, inset: f64) -> (X, X, X, X) {
    if kind == Kind::Staff { square((0.0, 0.0), 0.0, 1.0) } else { square((0.0, inset), inset * 1.6, 1.0 - inset * 3.2) }
}

/// The Tab design: a card with a tab at its top right.
pub(super) fn tab_design(kind: Kind, ink: Rgb, words: (Rgb, Rgb), slim: bool) -> Design {
    let tab = Path {
        fill: true,
        line: true,
        steps: vec![
            Step::Move((0.0, 0.0), (0.0, 0.0)),
            Step::Line((1.0, 0.0), (0.0, 0.0)),
            Step::Line((1.0, 0.0), (0.0, 0.78)),
            Step::Line((0.52, 0.0), (0.0, 0.78)),
            Step::Line((0.48, 0.0), (0.0, 1.0)),
            Step::Line((0.0, 0.0), (0.0, 1.0)),
            Step::Line((0.0, 0.0), (0.0, 0.0)),
        ],
    };
    let frame = if slim { square((1.0, -1.0), 0.0, 1.0) } else { square((1.0, -0.66), 0.1, 0.56) };
    Design {
        card: group_card(vec![tab], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words),
        members: vec![
            look_member(region((0.0, 0.0), (0.0, 0.8), (0.46, 0.0), (0.0, 0.98)), tint(ink, 0.7)),
            frame_member(kind, frame, false, ink),
            look_member(region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.04)), ink),
        ],
    }
}

/// The Stack design: a band with a picture above the words or at the card's left.
pub(super) fn stack_design(kind: Kind, ink: Rgb, words: (Rgb, Rgb), slim: bool, size: (f64, f64)) -> Design {
    let wide = size.0 > size.1 * 1.4;
    let (band, frame) = if wide || slim {
        (region((0.0, 0.0), (0.0, 0.0), (0.0, 0.08), (0.0, 1.0)), left_frame(kind, 0.12))
    } else {
        (region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.38)), region((0.12, 0.0), (0.0, 0.44), (0.88, 0.0), (0.0, 0.92)))
    };
    if wide || slim {
        Design {
            card: group_card(vec![card(true, true)], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words),
            members: vec![look_member(band, tint(ink, 0.5)), frame_member(kind, frame, false, ink), look_member(rule_over(band), ink)],
        }
    } else {
        // The card is the band's ink, and a white panel above the band holds the picture frame: no member covers the words in the band.
        let band_ink = tint(ink, if dark(kind) { 0.0 } else { 0.5 });
        let text = if dark(kind) { (WHITE, WHITE) } else { words };
        let panel = region((0.0, 0.0), (0.0, 0.38), (1.0, 0.0), (0.0, 1.0));
        Design {
            card: group_card(vec![card(true, true)], Fill::Solid(band_ink), Some((ink, weight(kind), 1)), text),
            members: vec![look_member(panel, WHITE), frame_member(kind, frame, false, ink), look_member(rule_over(band), ink)],
        }
    }
}

/// The Raised design: a bevel with a highlight strip above the words.
pub(super) fn raised_design(kind: Kind, ink: Rgb, words: (Rgb, Rgb)) -> Design {
    let base = tint(ink, 0.82);
    // The highlight strip stands where the control handle says, kept inside the box (ORS M8, M18).
    let strip = region((0.04, 0.0), (0.0, 0.0), (0.96, 0.0), (0.0, 0.0));
    // The face and, to its right and below it, the depth: a bevel drawn by the card's own outlines (DiaCraft's shared depth effect, M18), inside the box.
    let d = 0.08;
    let face = rect((0.0, 0.0), (0.0, d), (1.0, -d), (0.0, 1.0), true, true);
    let depth = Path {
        fill: true,
        line: true,
        steps: vec![
            Step::Move((0.0, 0.0), (0.0, d)),
            Step::Line((0.0, d), (0.0, 0.0)),
            Step::Line((1.0, 0.0), (0.0, 0.0)),
            Step::Line((1.0, 0.0), (0.0, 1.0 - d)),
            Step::Line((1.0, -d), (0.0, 1.0)),
            Step::Line((1.0, -d), (0.0, d)),
            Step::Line((0.0, 0.0), (0.0, d)),
        ],
    };
    Design {
        card: group_card(vec![depth, face], Fill::Solid(base), Some((darken(ink, 0.2), weight(kind), 1)), words),
        members: vec![
            Member { part: "look", region: strip, figure: Figure::Rect, fill: Some(tint(ink, 0.97)), line: None, words: None },
            frame_member(kind, left_frame(kind, 0.14), false, darken(ink, 0.2)),
        ],
    }
}

/// The Compact design: a rounded card with a circular portrait and the title and name lines.
pub(super) fn compact_design(kind: Kind, ink: Rgb, words: (Rgb, Rgb)) -> Design {
    let word = kind.word().unwrap_or("Position");
    Design {
        card: group_card(vec![card(false, false)], Fill::None, None, words),
        members: vec![
            Member {
                part: "look",
                region: region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0)),
                figure: Figure::Rounded(0.3),
                fill: Some(tint(ink, 0.8)),
                line: Some((ink, 0.75)),
                words: None,
            },
            Member {
                part: "look",
                region: round_box((0.0, 0.42), (0.0, 0.5), 0.24),
                figure: Figure::Ellipse,
                fill: Some(ink),
                line: None,
                words: None,
            },
            Member {
                part: "title",
                region: region((0.0, 0.8), (0.0, 0.55), (0.97, 0.0), (0.0, 0.95)),
                figure: Figure::Rect,
                fill: None,
                line: None,
                words: Some(Words { text: word, pt: 7.0, bold: false, ink: SOFT }),
            },
            Member {
                part: "name",
                region: region((0.0, 0.8), (0.0, 0.05), (0.97, 0.0), (0.0, 0.55)),
                figure: Figure::Rect,
                fill: None,
                line: None,
                words: Some(Words { text: "Name", pt: 12.0, bold: true, ink: INK }),
            },
        ],
    }
}
