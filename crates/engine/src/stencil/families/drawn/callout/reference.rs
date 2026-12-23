//! What the fourteen basic tiles take from the reference gallery (for a metric drawing and for a
//! US one, as the units of the page have it): each tile is nearest to one or more reference styles (S-R6, M19), and a callout made from it takes the reference's size on drop (M5), has no connection point (M7), holds one handle, the end of its leader, in the reference's first place
//! (M8, M12), is on the layer `Callout` (M14), holds its text in 10 points with margins of 4 points, to the left where the reference holds it to the left (M6), and keeps its proportions
//! where the reference locks them (M9). The tile's own figure and name are DiaCraft's and do not change.
//!
//! Our rule, where the spec leaves a choice. Five tiles are nearest to no reference style (the rounded box, the three brackets and the speech box): they take the values
//! the reference styles of their kind share (25 mm wide, 8 mm high for a box or a bracket and 15 mm for a balloon; 1 in wide, 5/16 and 5/8 in high in a US drawing) and the first place of
//! the leader of that kind, mirrored for the tile whose leader leaves by its right side. A tile nearest to several styles (Text with Line to three of them) takes the first one's values: the Orb's 25 mm height and proportion lock are a
//! style of no tile's own.

use super::Look;
use crate::stencil::Units;

/// The reference sizes (8, 15 and 25 mm), in inches, to the nine places a drawing's cells hold, with an even last place: a half of one (`LocPinX`, the pin of a callout beside its target) is
/// then held exactly too, so that what is worked out from a drawing read back from a file is what it was before.
pub(super) const MM_8: f64 = 0.314_960_630;
const MM_15: f64 = 0.590_551_182;
pub(super) const MM_25: f64 = 0.984_251_968;

/// The text of a tile's callout: 10 points (M6).
pub(super) const TEXT_PT: f64 = 10.0;
/// The margins of its text block: 4 points on each side (M6).
pub(super) const MARGIN_PT: f64 = 4.0;

/// The reference gallery's universal names, the keys a drawing's callout of that style is recognised by, each with the tile nearest to it (S-R6). The names are never shown.
const NEAREST: [(&str, &str); 14] = [
    ("Text Callout", "text_line"),
    ("Reverse", "text_line"),
    ("Sled", "underlined_text"),
    ("Orthogonal", "text_line"),
    ("Filled", "box_line"),
    ("Word Box", "box_line"),
    ("Zoom", "box_line"),
    ("Oval", "oval_line"),
    ("Orb", "oval_line"),
    ("Thought Bubble", "thought_cloud"),
    ("Word Balloon", "speech_oval"),
    ("Petal", "speech_round_box"),
    ("Notch", "header_box"),
    ("Price Tag", "double_box"),
];

/// What a tile takes from its reference style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Basic {
    /// The size on drop, in inches.
    pub size: (f64, f64),
    /// The first place of the leader's end, in shares of the box from its bottom-left corner.
    pub tip: (f64, f64),
    /// Whether the text is held to the left.
    pub left: bool,
    /// Whether the reference style keeps its proportions (`LockAspect`).
    pub lock_aspect: bool,
}

const fn tile(size: (f64, f64), tip: (f64, f64)) -> Basic {
    Basic { size, tip, left: false, lock_aspect: false }
}

/// The values of the tile that draws `look`, for a drawing of `units`.
pub(super) const fn of(look: Look, units: Units) -> Basic {
    // The width, and the heights of a box and of a balloon.
    let (wide, low_box, high_box) = match units {
        Units::Metric => (MM_25, MM_8, MM_15),
        Units::Us => (1.0, 0.3125, 0.625),
    };
    let (small, balloon) = ((wide, low_box), (wide, high_box));
    // The leader's end under the box, a quarter of the way along (the plain, filled and oval styles).
    const UNDER: (f64, f64) = (0.25, -0.8);
    // Off the box to the lower left (the bar and tag styles) and the lower left of a balloon: 6 mm left of the box and 9 mm under it, or 0.25 and 0.375 in.
    let (low, low_balloon) = match units {
        Units::Metric => ((-0.24, -1.125), (-0.24, -0.6)),
        Units::Us => ((-0.25, -1.2), (-0.25, -0.6)),
    };
    match look {
        Look::TextLine | Look::BoxLine | Look::RoundBoxLine | Look::OvalLine => tile(small, UNDER),
        Look::LeftBracket | Look::Brackets => tile(small, low),
        // Its leader leaves by the right side, so its end is the mirror of the others'.
        Look::RightBracket => tile(small, (1.0 - low.0, low.1)),
        Look::Underline | Look::HeaderBox | Look::DoubleBox => Basic { left: true, ..tile(small, low) },
        Look::SpeechBox | Look::SpeechOval | Look::Cloud => tile(balloon, low_balloon),
        Look::SpeechRound => Basic { lock_aspect: true, ..tile(balloon, low_balloon) },
    }
}

/// The tile nearest to the reference style of a master of this universal name, if it is one. A drawing that holds two masters of a name numbers the second (`Oval.14`).
pub(super) fn nearest_tile(master: &str) -> Option<&'static str> {
    let name = unnumbered(master);
    NEAREST.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, tile)| *tile)
}

/// `name` without the `.<digits>` a drawing numbers a second master of a name with.
fn unnumbered(name: &str) -> &str {
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((head, tail)) if !head.is_empty() && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => name,
    }
}
