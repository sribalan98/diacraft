//! What the open of a BPMN model tells the person: a sentence for each class of note that applied.

use diacraft_bpmn::notes::class;

use crate::drawiofile::words::{fill, with_names};
use crate::import::Note;

/// A class's sentence, with the words a count asks for in braces and no full stop, and whether its cases are named after it.
fn says(class: &str) -> Option<(&'static str, bool)> {
    Some(match class {
        class::NOT_DEPICTED => ("{n} element{s} of the model that no diagram shows {is} not drawn", true),
        class::DI_UNRESOLVED => ("{n} shape{s} or line{s} of a diagram {does} not say which element {its} place is for and {is} left out", true),
        class::DEPICTED_TWICE => ("{n} element{s} shown more than once in a diagram {is} drawn once", true),
        class::BOUNDS_INVALID => ("{n} shape{s} with no usable size or place {has} the usual size", true),
        class::EDGE_PATH_INVALID => ("{n} line{s} {has} points that could not be read, so {its} path may differ", true),
        class::RESOLUTION_IGNORED => ("{n} diagram{s} {has} a resolution that could not be used", true),
        class::DIAGRAMS_DROPPED => ("{n} diagram{s} past the most pages DiaCraft makes of a model {is} not opened", true),
        class::SUBPROCESS_CONTENT_HIDDEN => ("{n} sub-process{es} {is} drawn closed, without the steps inside", true),
        class::BOUNDARY_UNATTACHED => ("{n} event{s} on the edge of an activity {does} not move with it", true),
        class::EVENT_DEFINITION_UNSUPPORTED => ("{n} event{s} of a kind that {its} shape has no mark for {is} drawn without one", true),
        class::LANE_NESTING_FLATTENED => ("{n} lane{s} that hold{keeps_s} other lanes {is} left out, and the lanes inside are kept", true),
        class::LANE_SETS_EXTRA => ("{n} more set{s} of lanes for the same process {is} left out", true),
        class::POOL_ADDED => ("{n} pool{s} {was} added round the lanes of a process that has none", true),
        class::EXPRESSION_NOT_KEPT => ("{n} condition{s} or expression{s} {has} no place in the drawing, and the text is left out", true),
        class::MESSAGE_DECORATOR_DROPPED => ("{n} message flow{s} {is} drawn without {its} envelope", true),
        class::DATA_ASSOCIATION_EXTRA_SOURCES => ("{n} data association{s} with more than one source {is} drawn from the first", true),
        class::END_UNGLUED => ("{n} end{s} of lines that meet another line {is} not glued to it", true),
        class::REFERENCE_UNRESOLVED => ("{n} reference{s} name{keeps_s} nothing in this file", true),
        class::ID_REPEATED => ("{n} id{s} {is} held by more than one element: what refers to {one} goes to the first", true),
        class::IMPORT_IGNORED => ("{n} other file{s} that the model names {is} not opened", true),
        class::EXTENSION_IGNORED => ("The settings of {n} other program{s} in the file are left out", true),
        class::ELEMENT_UNSUPPORTED => ("{n} element{s} of a kind DiaCraft does not draw {is} left out", true),
        class::NOT_CARRIED => ("{n} detail{s} of the model {has} no place in the drawing and {is} left out", true),
        class::TEXT_CUT => ("{n} text{s} {is} too long and {is} cut", true),
        _ => return None,
    })
}

/// The sentence of `note`, `None` for a class that is no model's.
pub(crate) fn sentence(note: &Note) -> Option<String> {
    let cases = || note.cases.iter().map(|case| crate::shown(case, 120)).collect::<Vec<_>>();
    match note.class.as_str() {
        class::UNITS_USED => return Some(units(note.count, &cases())),
        class::LAYOUT_MADE => return Some("The file has no diagram, so DiaCraft laid the model out.".to_owned()),
        class::LAYOUT_REFUSED => {
            let why = cases().join(", ");
            let said = "A part of the model is not laid out, and its shapes stand in rows";
            return Some(if why.is_empty() { format!("{said}.") } else { format!("{said}: {}.", why.trim_end_matches('.')) });
        }
        _ => {}
    }
    let (text, named) = says(&note.class)?;
    let one = note.count == 1;
    let text = text.replace("{es}", if one { "" } else { "es" }).replace("{one}", if one { "it" } else { "them" });
    Some(with_names(fill(&text, note.count), note, named))
}

/// What is said of the units per inch each diagram was read with. `cases` are the answers: the units, and where they are from. The output of a run over many files has none, and
/// is told the rule.
fn units(count: u64, cases: &[String]) -> String {
    let diagrams = if count == 1 { "The diagram was read".to_owned() } else { format!("{count} diagrams were read") };
    let answers: Vec<String> = cases
        .iter()
        .map(|case| match case.split_once(": ") {
            Some((units, "resolution")) => format!("{units} units to an inch, as the file says"),
            Some((units, "no resolution")) => format!("{units} units to an inch, the usual number"),
            Some((units, _)) => format!("{units} units to an inch, since the file's own number could not be used"),
            None => case.clone(),
        })
        .collect();
    if answers.is_empty() {
        return format!("{diagrams} with the units to an inch the file says, or with 96 where it says none that can be used.");
    }
    format!("{diagrams} with {}.", answers.join(", or "))
}

/// The card's first sentence for a BPMN model, by its name: `None` for any other file.
pub(crate) fn opened(name: &str) -> Option<String> {
    super::is_named(name).then(|| crate::import::opened_for_good(name))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/words/tests.rs"]
mod tests;
