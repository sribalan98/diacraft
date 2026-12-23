//! What the open of a legacy XML drawing tells, in words: one sentence for each class of note that applies.

use diacraft_vdx::Report;
use diacraft_vdx::report::{self, CLASSES};

use crate::drawiofile::words::{fill, with_names};
use crate::import::{CASES_KEPT, Imported, Note};
use crate::shown;

/// The longest the file's name is, in characters.
const NAME_CHARS: usize = 64;
/// The longest a case is, in characters.
const CASE_CHARS: usize = 120;

/// A class's sentence, with the words a count asks for in braces and no full stop, and whether its cases are names a person knows the things by.
fn says(class: &str) -> Option<(&'static str, bool)> {
    Some(match class {
        report::PICTURE_LEFT_OUT => ("{n} picture{s} or object{s} of a kind DiaCraft does not read {is} not shown", true),
        report::MACROS_LEFT_OUT => ("The macros of the file are left out: DiaCraft does not run macros", false),
        report::PART_LEFT_OUT => ("{n} part{s} of the file that a new drawing has no place for {is} left out", true),
        report::SECTION_LEFT_OUT => ("{n} row{s} or path{s} that DiaCraft does not keep {is} left out", true),
        report::CELL_LEFT_OUT => ("{n} cell{s} that DiaCraft does not know {is} left out", true),
        report::ELEMENT_UNKNOWN => ("{n} element{s} that DiaCraft does not know {is} left out", true),
        report::PARTS_REPEATED => ("{n} part{s}, page{s}, master{s} or style{s} with the number of an earlier one {is} left out", true),
        report::ROW_REPEATED => ("{n} row{s} with the name or number of an earlier one {is} left out", true),
        report::MASTER_MISSING => ("{n} shape{s} of a master that the file does not hold {is} read as plain", false),
        report::INSTANCE_SPARSE => ("{n} shape{s} of a group master {is} without parts that the file does not list", true),
        report::CONNECT_INVALID => ("{n} connection{s} to a shape that is not on the page {is} left out", false),
        report::GLUE_UNSET => {
            ("{n} connected end{s} of connectors {has} no formula for the connection and keep{keeps_s} the place the file gives", true)
        }
        report::STYLE_LINK_INVALID => ("{n} link{s} to a style that is not there, or that goes round in a circle, {was} set to No Style", false),
        report::FONT_UNKNOWN => ("{n} font number{s} name{keeps_s} no font of the file, and the usual font is used", true),
        report::TEXT_MARKER_INVALID => ("{n} run{s} of text with a format the shape does not have take{keeps_s} its first one", false),
        report::TEXT_CUT => ("{n} text{s} longer than a mebibyte {was} cut", true),
        report::BINARY_INVALID => ("{n} picture{s} or icon{s} could not be read and {is} left out", false),
        report::VALUE_INVALID => ("{n} value{s} could not be read, and the usual value is used", true),
        _ => return None,
    })
}

/// The sentence for a note of this import, or `None` for a class of another.
pub(crate) fn sentence(note: &Note) -> Option<String> {
    let (text, named) = says(&note.class)?;
    Some(with_names(fill(text, note.count), note, named))
}

/// The card's first sentence for a file of one of the three types, by its name: `None` for any other.
pub(crate) fn opened(name: &str) -> Option<String> {
    let extension = super::extension_of(std::path::Path::new(name))?;
    let what = if extension == super::STENCIL { "stencil" } else { "drawing" };
    Some(format!("{name} was opened as a new {what}. Save asks for a new file, and {name} stays as it is."))
}

/// What the reader counted, in the order it is told, for the file called `name`.
pub(super) fn from_report(name: &str, report: &Report) -> Imported {
    let notes = CLASSES
        .iter()
        .filter(|class| report.count(class) > 0)
        .map(|class| Note {
            class: (*class).to_owned(),
            count: report.count(class),
            cases: report.cases(class).iter().take(CASES_KEPT).map(|case| shown(case, CASE_CHARS)).collect(),
            libraries: Vec::new(),
        })
        .collect();
    Imported { name: shown(name, NAME_CHARS), notes, routed: 0, left_unrouted: 0 }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/legacyxmlfile/words/tests.rs"]
mod tests;
