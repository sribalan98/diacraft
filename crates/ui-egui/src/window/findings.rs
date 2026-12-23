//! What the window could not draw or read as the file says, in plain words.
//!
//! The renderer counts what it left out or drew by a stand-in, by kind ([`diacraft_render::Skipped`]), and `file.open` reports what
//! was odd in the file. The window says so in one place: a small mark in the status bar that opens a list (`status_bar.rs`). Nothing
//! here is a dialog and nothing says a class name: each kind has a sentence, with the count in it.
//!
//! Two lists make the whole: what is **not shown** (a picture the renderer cannot yet draw, a shape cut for time) and what is
//! **drawn approximately** (an arrowhead at a size DiaCraft had to estimate, a gradient the rasteriser steps). A guide is an editing aid that a
//! drawing does not show, so it is no gap and is not listed.

use diacraft_engine::shown;
use diacraft_render::{SkipKind, Skipped};
use diacraft_sort::SharedSort as _;

/// The most characters of a note a line holds.
const LINE_CHARS: usize = 200;

/// The most characters of an example a line holds.
const DETAIL_CHARS: usize = 160;

/// Where a finding belongs in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Left out, or shown as a box in the place of the real thing.
    NotShown,
    /// Drawn, by a rule that is not quite the picture's own.
    Approximate,
    /// Said by the reader of the file.
    Reading,
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub group: Group,
    /// The sentence, with its count.
    pub text: String,
    /// An example, for a tooltip: the first one the renderer met.
    pub detail: Option<String>,
}

impl Group {
    /// The heading of the group in the list.
    pub fn heading(self) -> &'static str {
        match self {
            Group::NotShown => "Not shown",
            Group::Approximate => "Drawn approximately",
            Group::Reading => "When the file was read",
        }
    }
}

/// `n` and the noun in its number: `1 picture`, `12 pictures`.
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The sentence for what the renderer left out or approximated, and where it goes. `None` for what is no gap.
fn describe(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    match kind {
        SkipKind::Guide => None,
        SkipKind::MetafilePlaceholder
        | SkipKind::MetafileGdiFallback
        | SkipKind::MetafileEmfPlusMisplaced
        | SkipKind::MetafileRecordSkipped
        | SkipKind::MetafileGlyphIndexText
        | SkipKind::MetafileFontMissing
        | SkipKind::MetafileBitmapUndecodable
        | SkipKind::MetafileCutShort
        | SkipKind::MetafileCapReached
        | SkipKind::PictureUndecoded
        | SkipKind::PictureAdjustment
        | SkipKind::InkNoPicture
        | SkipKind::NoPicture
        | SkipKind::ObjectPlaceholder
        | SkipKind::FrameBudget => describe_objects(kind, n),
        SkipKind::Cancelled
        | SkipKind::LineEndNoDirection
        | SkipKind::ShapeLimit
        | SkipKind::RowLimit
        | SkipKind::WorkLimit
        | SkipKind::OutOfRange
        | SkipKind::GeometryFailed
        | SkipKind::SectionsCut
        | SkipKind::InfiniteLine
        | SkipKind::TextBudget
        | SkipKind::TextCharBudget
        | SkipKind::GlyphsCut
        | SkipKind::MissingGlyphs => describe_pictures_and_work(kind, n),
        SkipKind::CustomLineEnd
        | SkipKind::TooDeep
        | SkipKind::ViewRefused
        | SkipKind::NoSuchPage
        | SkipKind::Recovered
        | SkipKind::ShapeFailed
        | SkipKind::GeometryRow
        | SkipKind::TextNote
        | SkipKind::FaceStandIn
        | SkipKind::PatternApproximate
        | SkipKind::CustomPattern
        | SkipKind::DashesTooMany
        | SkipKind::PatternOutsideTable
        | SkipKind::StrokeClamped
        | SkipKind::LineEndApproximate
        | SkipKind::CompoundApproximate
        | SkipKind::GradientApproximate
        | SkipKind::ShadowApproximate
        | SkipKind::ShadowInner
        | SkipKind::BlurFlattened => describe_line_ends(kind, n),
        SkipKind::Glow
        | SkipKind::SoftEdges
        | SkipKind::Reflection
        | SkipKind::Bevel
        | SkipKind::Rotation3d
        | SkipKind::Sketch
        | SkipKind::ThemeUnanswered
        | SkipKind::UnsavedUnanswered
        | SkipKind::DanglingLink => describe_effects_and_sketches(kind, n),
        SkipKind::TextAsOutlines => describe_letters(kind, n),
    }
}

/// The words for pictures and objects the renderer cannot draw or left out by its work budget.
fn describe_objects(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    use Group::{Approximate, NotShown};
    Some(match kind {
        SkipKind::MetafilePlaceholder => (NotShown, format!("{} not shown yet (EMF or WMF)", count(n, "picture", "pictures"))),
        SkipKind::MetafileGdiFallback => (Approximate, format!("{} drawn from its older half", count(n, "EMF+ picture", "EMF+ pictures"))),
        SkipKind::MetafileEmfPlusMisplaced => (Approximate, format!("{} played as a plain EMF", count(n, "picture", "pictures"))),
        SkipKind::MetafileRecordSkipped => {
            (Approximate, format!("{} drawn without some of its records", count(n, "EMF or WMF picture", "EMF or WMF pictures")))
        }
        SkipKind::MetafileGlyphIndexText => {
            (Approximate, format!("{} whose text is glyph numbers, not drawn", count(n, "EMF or WMF picture", "EMF or WMF pictures")))
        }
        SkipKind::MetafileFontMissing => (
            Approximate,
            format!("{} whose text is in a symbol font DiaCraft cannot find, not drawn", count(n, "EMF or WMF picture", "EMF or WMF pictures")),
        ),
        SkipKind::MetafileBitmapUndecodable => {
            (Approximate, format!("{} with a bitmap that could not be read", count(n, "EMF or WMF picture", "EMF or WMF pictures")))
        }
        SkipKind::MetafileCutShort => {
            (Approximate, format!("{} cut short by a record of the wrong size", count(n, "EMF or WMF picture", "EMF or WMF pictures")))
        }
        SkipKind::MetafileCapReached => {
            (Approximate, format!("{} cut short because it is bigger than DiaCraft draws", count(n, "EMF or WMF picture", "EMF or WMF pictures")))
        }
        SkipKind::PictureUndecoded => (NotShown, format!("{} that could not be read, shown as a box", count(n, "picture", "pictures"))),
        SkipKind::PictureAdjustment => {
            let (noun, their) = if n == 1 { ("picture", "its") } else { ("pictures", "their") };
            (Approximate, format!("{n} {noun} drawn without {their} brightness, contrast or other adjustments"))
        }
        SkipKind::InkNoPicture => (NotShown, format!("{} not shown", count(n, "handwritten drawing", "handwritten drawings"))),
        SkipKind::NoPicture => (NotShown, format!("{} with no picture in them", count(n, "picture shape", "picture shapes"))),
        // An object the file holds that DiaCraft cannot draw (a table, an embedded object, a 3-D scene, ...), with no picture of its own: its frame is a box with its name.
        SkipKind::ObjectPlaceholder => {
            let (noun, boxes) = if n == 1 { ("object", "a labelled box") } else { ("objects", "labelled boxes") };
            (NotShown, format!("{n} {noun} DiaCraft cannot draw, shown as {boxes}"))
        }
        SkipKind::FrameBudget => (NotShown, format!("{} left out because the page took too long to draw", count(n, "shape", "shapes"))),
        _ => return None,
    })
}

/// The words for pictures and other work the renderer left out.
fn describe_pictures_and_work(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    use Group::NotShown;
    Some(match kind {
        // A picture that was stopped is never shown, so this line is never seen; it has words because every kind does.
        SkipKind::Cancelled => (NotShown, format!("{} left out because the view moved on", count(n, "shape", "shapes"))),
        SkipKind::LineEndNoDirection => {
            let (noun, pronoun) = if n == 1 { ("line", "its line end is") } else { ("lines", "their line ends are") };
            (NotShown, format!("{n} {noun} with no length to point along, so {pronoun} left off"))
        }
        SkipKind::ShapeLimit => (NotShown, format!("{} left out: the page has more than DiaCraft draws at once", count(n, "shape", "shapes"))),
        SkipKind::RowLimit => (NotShown, format!("{} left out: their outlines are more than DiaCraft builds at once", count(n, "shape", "shapes"))),
        // A window's frame has no work budget (a saved file's preview has), so this line is not seen there; it has words because every kind does.
        SkipKind::WorkLimit => (NotShown, format!("{} left out: the page holds more than DiaCraft draws at once", count(n, "shape", "shapes"))),
        SkipKind::OutOfRange => (NotShown, format!("{} too far from the page to be drawn", count(n, "shape", "shapes"))),
        SkipKind::GeometryFailed => (NotShown, format!("{} whose outline could not be built", count(n, "shape", "shapes"))),
        SkipKind::SectionsCut => (NotShown, format!("{} with more outlines than DiaCraft draws", count(n, "shape", "shapes"))),
        SkipKind::InfiniteLine => (NotShown, format!("{} that go on without end, not drawn", count(n, "line", "lines"))),
        SkipKind::TextBudget | SkipKind::TextCharBudget => {
            (NotShown, format!("{} left out: the page has more text than DiaCraft lays out at once", count(n, "text block", "text blocks")))
        }
        SkipKind::GlyphsCut => (NotShown, format!("{} cut short", count(n, "long text block", "long text blocks"))),
        SkipKind::MissingGlyphs => (NotShown, format!("{} with letters no installed font can draw", count(n, "text block", "text blocks"))),
        _ => return None,
    })
}

/// The words for line ends and other drawing the renderer described approximately or left out.
fn describe_line_ends(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    use Group::{Approximate, NotShown};
    Some(match kind {
        // A custom end is drawn from its master; the renderer notes one only when the master cannot be drawn as a line end and number 4 is drawn instead.
        SkipKind::CustomLineEnd => {
            let (noun, why) = if n == 1 {
                ("custom line end", "its master cannot be drawn as a line end")
            } else {
                ("custom line ends", "their masters cannot be drawn as line ends")
            };
            (Approximate, format!("{n} {noun} drawn as line end number 4, because {why}"))
        }
        SkipKind::TooDeep => (NotShown, format!("{} nested too deeply to draw", count(n, "group", "groups"))),
        SkipKind::ViewRefused => (NotShown, "The picture was too large to draw at this zoom".to_owned()),
        SkipKind::NoSuchPage => (NotShown, "The page is not in the drawing".to_owned()),
        SkipKind::Recovered => (NotShown, "The page met an internal problem while drawing and may be incomplete".to_owned()),
        SkipKind::ShapeFailed => (NotShown, format!("{} left out because DiaCraft met an internal problem drawing it", count(n, "shape", "shapes"))),
        SkipKind::GeometryRow => {
            (Approximate, format!("{} skipped or drawn by a fallback rule", count(n, "piece of an outline", "pieces of outlines")))
        }
        SkipKind::TextNote => (Approximate, format!("{} cut short or laid out approximately", count(n, "text block", "text blocks"))),
        // The faces are named after the sentence, from the renderer's sample (`from_render`): which the file asks for and what drew it.
        SkipKind::FaceStandIn => (
            Approximate,
            format!("{} drawn in a stand-in font, as the font the file names is not on this machine", count(n, "text block", "text blocks")),
        ),
        SkipKind::PatternApproximate => (Approximate, format!("{} drawn approximately", count(n, "patterned fill", "patterned fills"))),
        SkipKind::CustomPattern => {
            (Approximate, format!("{} drawn solid where the file uses a custom pattern", count(n, "fill or line", "fills and lines")))
        }
        SkipKind::DashesTooMany => (Approximate, format!("{} drawn solid because the dashes were too fine", count(n, "dashed line", "dashed lines"))),
        SkipKind::PatternOutsideTable => {
            (Approximate, format!("{} drawn solid because the pattern's number is not in the list", count(n, "fill or line", "fills and lines")))
        }
        SkipKind::StrokeClamped => (Approximate, format!("{} wider than DiaCraft draws, drawn at the widest it can", count(n, "line", "lines"))),
        // The kind of end is always drawn as its own art; what is estimated is its size (a box no source measures, or a size class that is none).
        SkipKind::LineEndApproximate => (Approximate, format!("{} drawn at a size DiaCraft had to estimate", count(n, "line end", "line ends"))),
        SkipKind::CompoundApproximate => {
            (Approximate, format!("{} drawn as bands of one line", count(n, "double or triple line", "double or triple lines")))
        }
        SkipKind::GradientApproximate => (Approximate, format!("{} drawn approximately", count(n, "gradient", "gradients"))),
        SkipKind::ShadowApproximate => (Approximate, format!("{} drawn approximately", count(n, "shadow", "shadows"))),
        SkipKind::ShadowInner => (NotShown, format!("{} left out or drawn narrower", count(n, "inner shadow", "inner shadows"))),
        SkipKind::BlurFlattened => (Approximate, format!("{} drawn with a hard edge", count(n, "blurred shadow", "blurred shadows"))),
        _ => return None,
    })
}

/// The words for effects, bevels, turns, sketches and themes the renderer described approximately or left out.
fn describe_effects_and_sketches(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    use Group::{Approximate, NotShown};
    Some(match kind {
        // A glow, soft edges and a reflection are left out where the output cannot hold them or the page asks for too many, and drawn smaller where they are very large.
        SkipKind::Glow => (NotShown, format!("{} left out or drawn smaller", count(n, "glow", "glows"))),
        SkipKind::SoftEdges => (NotShown, format!("{} whose soft edges are left out or drawn narrower", count(n, "shape", "shapes"))),
        SkipKind::Reflection => (NotShown, format!("{} left out or drawn narrower", count(n, "reflection", "reflections"))),
        // A bevel is drawn; this is one that asks for a light or a material there is none of (drawn with the usual ones), one on a turn that is not
        // drawn, or a contour that could not be made.
        SkipKind::Bevel => (Approximate, format!("{} not drawn quite as asked", count(n, "bevel", "bevels"))),
        // A turn is drawn, but for a perspective view, the lift from the ground and the text on the turned face.
        SkipKind::Rotation3d => (NotShown, format!("{} not shown in full yet", count(n, "3-D turn", "3-D turns"))),
        // A sketch is drawn; this is one too long for its shape's points, or one the page had no work left for.
        SkipKind::Sketch => (NotShown, count(n, "shape drawn without its hand-drawn look", "shapes drawn without their hand-drawn look")),
        SkipKind::ThemeUnanswered => (Approximate, format!("{} drawn with plain colours where the file uses a theme", count(n, "shape", "shapes"))),
        SkipKind::UnsavedUnanswered => (
            Approximate,
            format!("{} left at their defaults: the page holds more formulas than DiaCraft works out at once", count(n, "cell", "cells")),
        ),
        SkipKind::DanglingLink => (Approximate, format!("{} drawn without the master or style the file does not have", count(n, "shape", "shapes"))),
        _ => return None,
    })
}

/// The words for letters written as outlines.
fn describe_letters(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    use Group::Approximate;
    Some(match kind {
        // Only an export meets this (the window draws letters as outlines always): the sentence is for a list an export's report is shown in.
        SkipKind::TextAsOutlines => {
            (Approximate, format!("{} written as outlines, so it cannot be selected or searched", count(n, "piece of text", "pieces of text")))
        }
        _ => return None,
    })
}

/// The lines for what a picture of a page left out, not shown first.
pub(crate) fn from_render(skipped: &[Skipped]) -> Vec<Finding> {
    let mut lines: Vec<Finding> = skipped
        .iter()
        .filter_map(|s| {
            let (group, text) = describe(s.kind, s.count)?;
            // The fonts a stand-in drew are in the line itself: a person reads which font is missing and what the text is drawn in without a tooltip.
            if s.kind == SkipKind::FaceStandIn && !s.first.is_empty() {
                return Some(Finding { group, text: shown(&format!("{text}: {}", s.first), LINE_CHARS), detail: None });
            }
            let detail = (!s.first.is_empty()).then(|| format!("For example: {}", shown(&s.first, DETAIL_CHARS)));
            Some(Finding { group, text, detail })
        })
        .collect();
    lines.shared_sort_by_key(|f| f.group == Group::Approximate);
    lines
}

/// Takes `sentence` out of the reader's notes once it is no longer true (a stencil of the drawing has been opened after all): where it is a note of its own, the note goes and
/// `total` counts one fewer; where a note joins it to others with "; " (a drawing's list of stencils), it is taken out of that note.
pub(crate) fn forget_sentence(warnings: &mut Vec<String>, total: &mut u64, sentence: &str) {
    if sentence.is_empty() {
        return;
    }
    let (first, later) = (format!("{sentence}; "), format!("; {sentence}"));
    for warning in warnings.iter_mut() {
        if warning == sentence {
            warning.clear();
        } else if let Some(rest) = warning.strip_prefix(&first) {
            *warning = rest.to_owned();
        } else if warning.contains(&later) {
            *warning = warning.replacen(&later, "", 1);
        }
    }
    let before = warnings.len();
    warnings.retain(|warning| !warning.is_empty());
    *total = total.saturating_sub((before - warnings.len()) as u64);
}

/// The lines for what the reader of a file said: its first notes in its words, then how many more there were.
pub(crate) fn from_reading(warnings: &[String], total: u64) -> Vec<Finding> {
    let mut lines: Vec<Finding> = warnings.iter().map(|w| Finding { group: Group::Reading, text: shown(w, LINE_CHARS), detail: None }).collect();
    let more = total.saturating_sub(warnings.len() as u64);
    if more > 0 {
        let text = format!("and {more} more {}", if more == 1 { "note" } else { "notes" });
        lines.push(Finding { group: Group::Reading, text, detail: None });
    }
    lines
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/findings/tests.rs"]
mod tests;
