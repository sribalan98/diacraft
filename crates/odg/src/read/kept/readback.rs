//! Whether the reader reads an attribute's text, asked by name: the question the save puts to each attribute it writes, so that a save the
//! reader would then refuse or misread is found before it is given. Each answer is the reader's own parser's, never a copy of it.

use crate::read::elements::geometry::{self, Budget};
pub(crate) use crate::read::elements::text::MOST_SPACES;
use crate::read::values::names::Ns;
use crate::read::{elements::shapes, values::units};

/// Whether the reader reads `text` as the attribute `local` of `ns` on a shape element. An attribute the reader takes as any text is read.
pub(crate) fn reads(ns: Ns, local: &str, text: &str) -> bool {
    match (ns, local) {
        (Ns::Svg, "x" | "y" | "width" | "height" | "cx" | "cy" | "r" | "rx" | "ry" | "x1" | "y1" | "x2" | "y2") => units::length(text).is_some(),
        (Ns::Fo, "page-width" | "page-height" | "margin-left" | "margin-right" | "margin-top" | "margin-bottom") => units::length(text).is_some(),
        (Ns::Fo, "padding-top" | "padding-bottom" | "padding-left" | "padding-right") => units::length(text).is_some(),
        (Ns::Svg, "stroke-width") => units::length(text).is_some(),
        (Ns::Draw, "marker-start-width" | "marker-end-width") => units::length(text).is_some(),
        (Ns::Draw, "marker-start-center" | "marker-end-center") => units::boolean(text).is_some(),
        (Ns::Fo, "font-size") => units::length(text).is_some() || units::percent(text).is_some(),
        (Ns::Fo, "text-indent") => units::length(text).is_some(),
        (Ns::Style, "print-orientation") => matches!(text, "portrait" | "landscape"),
        (Ns::Draw, "points") => matches!(geometry::points(text, usize::MAX, &mut Budget::new(usize::MAX)), Ok(Some(_))),
        (Ns::Draw, "modifiers") => text.split_ascii_whitespace().all(|t| units::number_any(t).is_some()),
        // A custom shape's own glue points: pairs of numbers (no formula there), and their ways out, one angle each.
        (Ns::Draw, "glue-points") => {
            let mut count = 0usize;
            text.split_ascii_whitespace().all(|t| {
                count += 1;
                units::number_any(t).is_some()
            }) && count.is_multiple_of(2)
                && count > 0
        }
        (Ns::Draw, "glue-point-leaving-directions") => text.split_ascii_whitespace().all(|t| units::angle_degrees(t).is_some()),
        (Ns::Draw, "enhanced-path") => text
            .split_ascii_whitespace()
            .all(|t| units::number_any(t).is_some() || t.starts_with(['?', '$']) || (t.len() == 1 && "MLCQZNFSTUABVWGXY".contains(t))),
        (Ns::Draw, "transform") => shapes::transform_reads(text),
        (Ns::Draw, "z-index") => units::integer(text).is_some(),
        (Ns::Draw, "start-glue-point" | "end-glue-point") => units::integer(text).and_then(|n| u32::try_from(n).ok()).is_some(),
        (Ns::Svg, "viewBox") => matches!(geometry::view_box(text), Some(Ok(_))),
        (Ns::Svg, "d") => {
            // A path is read in a unit box and as many commands as it holds: the part's size has bounded them.
            let unit_box = geometry::ViewBox { left: 0.0, top: 0.0, width: 1.0, height: 1.0 };
            matches!(geometry::path(text, &unit_box, (1.0, 1.0), &mut Budget::new(usize::MAX)), Ok(Ok(_)))
        }
        _ => true,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/readback/tests.rs"]
mod tests;
