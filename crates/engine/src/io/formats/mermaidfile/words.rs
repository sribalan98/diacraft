//! What the open or the paste of a flowchart tells the person: a sentence for each class of note that applied.

use diacraft_mermaid::notes::class;

use crate::import::{Note, cases_of, counted};

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
fn words(class: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match class {
        class::SUBGRAPHS_UNFRAMED => ("subgraph is drawn without its frame", "subgraphs are drawn without their frames", true),
        class::LINK_TO_SUBGRAPH_DROPPED => ("link to or from a subgraph is not drawn", "links to or from subgraphs are not drawn", true),
        class::SHAPE_APPROXIMATED => ("node has a shape that is drawn as a similar one", "nodes have shapes that are drawn as similar ones", true),
        class::ARROW_APPROXIMATED => {
            ("cross at the end of a link is drawn as a slanted stroke", "crosses at the ends of links are drawn as slanted strokes", false)
        }
        class::STYLE_UNSUPPORTED => ("style is not applied", "styles are not applied", true),
        class::COLOUR_UNKNOWN => ("color is not known, and the usual one is used", "colors are not known, and the usual ones are used", true),
        class::LABEL_MARKUP_AS_TEXT => ("label holds HTML tags, which are shown as text", "labels hold HTML tags, which are shown as text", true),
        class::ICON_AS_TEXT => ("label names an icon, which is shown as text", "labels name icons, which are shown as text", true),
        class::ENTITY_UNKNOWN => {
            ("character code is not known and is shown as it is written", "character codes are not known and are shown as they are written", true)
        }
        class::LABEL_CUT => ("label is too long and is cut", "labels are too long and are cut", true),
        class::METADATA_IGNORED => ("setting of a node is left out", "settings of nodes are left out", true),
        class::EDGE_OPTION_IGNORED => ("setting of a link is left out", "settings of links are left out", true),
        class::DIRECTION_IGNORED => (
            "subgraph asks for a direction of its own, which it does not get",
            "subgraphs ask for a direction of their own, which they do not get",
            true,
        ),
        class::CLICK_IGNORED => ("click action is left out", "click actions are left out", true),
        class::EXTERNAL_IGNORED => {
            ("icon or picture is not fetched, and a box stands for it", "icons or pictures are not fetched, and boxes stand for them", true)
        }
        class::CONFIG_IGNORED => ("setting at the start of the text is not applied", "settings at the start of the text are not applied", true),
        class::DIRECTIVE_IGNORED => ("directive is not applied", "directives are not applied", true),
        _ => return None,
    })
}

/// The sentence of `note`, `None` for a class that is no flowchart's.
pub(crate) fn sentence(note: &Note) -> Option<String> {
    if note.class == class::LAYOUT_REFUSED {
        let why = cases_of(note);
        let why = if why.is_empty() { String::new() } else { format!(": {}", why.trim_end_matches('.')) };
        return Some(format!("The flowchart is not laid out, and its shapes stand in rows{why}."));
    }
    words(&note.class).map(|said| counted(note, said))
}

/// The card's first sentence for a flowchart, by the file's name: `None` for any other file.
pub(crate) fn opened(name: &str) -> Option<String> {
    super::is_named(name).then(|| crate::import::opened_for_good(name))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/words/tests.rs"]
mod tests;
