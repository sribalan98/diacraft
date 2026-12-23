//! What the open of a graph tells the person: a sentence for each class of note that applied.

use diacraft_dot::notes::class;

use crate::import::{Note, cases_of, counted};

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
fn words(class: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match class {
        class::CLUSTERS_UNFRAMED => ("cluster is drawn without its frame", "clusters are drawn without their frames", true),
        class::PORT_UNSUPPORTED => {
            ("edge end names a port and is glued to the whole shape", "edge ends name a port and are glued to the whole shape", true)
        }
        class::LOOP_PORT_MOVED => (
            "loop leaves and returns at one port, and its end is moved to the next free side of the node",
            "loops leave and return at one port, and their ends are moved to the next free side of the node",
            true,
        ),
        class::SHAPE_APPROXIMATED => ("node has a shape that is drawn as a simpler one", "nodes have a shape that is drawn as a simpler one", true),
        class::ATTRIBUTE_UNSUPPORTED => {
            ("attribute has no place in a drawing and is left out", "attributes have no place in a drawing and are left out", true)
        }
        class::STYLE_UNSUPPORTED => ("style is not drawn", "styles are not drawn", true),
        class::COLOUR_UNKNOWN => ("colour is not known, and the usual one is used", "colours are not known, and the usual ones are used", true),
        class::COLOUR_LIST_APPROXIMATED => ("list of colours is drawn in its first colour", "lists of colours are drawn in their first colour", true),
        class::ARROW_APPROXIMATED => {
            ("arrow is drawn as the nearest mark, or without one", "arrows are drawn as the nearest mark, or without one", true)
        }
        class::LABEL_HTML_AS_TEXT => {
            ("HTML-like label is shown as text, a line for each cell", "HTML-like labels are shown as text, a line for each cell", true)
        }
        class::LABEL_RECORD_AS_TEXT => {
            ("record label is shown as text, a line for each field", "record labels are shown as text, a line for each field", true)
        }
        class::LABEL_DROPPED => {
            ("label beside a node or an edge, or of the graph, is not drawn", "labels beside nodes and edges, or of the graph, are not drawn", true)
        }
        class::LABEL_CUT => ("label is too long and is cut", "labels are too long and are cut", true),
        class::VALUE_INVALID => ("value could not be read, and the usual one is used", "values could not be read, and the usual ones are used", true),
        class::EDGE_PATH_EXTRA => {
            ("edge has more than one path, and the first is drawn", "edges have more than one path, and the first is drawn", true)
        }
        class::EDGE_PATH_INVALID => {
            ("edge has a path that could not be read and is routed anew", "edges have a path that could not be read and are routed anew", true)
        }
        class::GRAPHS_IGNORED => ("more graph in the file is not opened", "more graphs in the file are not opened", false),
        class::TEXT_NOT_UTF8 => ("text holds characters that could not be read", "texts hold characters that could not be read", false),
        class::NUMBER_SPLIT => ("name starts with a digit and is read as two names", "names start with a digit and are read as two names each", true),
        class::EXTERNAL_IGNORED => {
            ("picture, file or folder the graph names is not opened", "pictures, files or folders the graph names are not opened", true)
        }
        _ => return None,
    })
}

/// The sentence of `note`, `None` for a class that is no graph's.
pub(crate) fn sentence(note: &Note) -> Option<String> {
    let cases = cases_of(note);
    // These two are said of the whole graph, and their case is the reason.
    match note.class.as_str() {
        class::LAYOUT_PARTIAL if cases.is_empty() => {
            return Some("The file gives no place for some of its nodes, so DiaCraft laid the graph out.".to_owned());
        }
        class::LAYOUT_PARTIAL => return Some(format!("The file gives no place for some of its nodes ({cases}), so DiaCraft laid the graph out.")),
        class::LAYOUT_REFUSED if cases.is_empty() => return Some("The graph is not laid out, and its shapes stand in rows.".to_owned()),
        class::LAYOUT_REFUSED => return Some(format!("The graph is not laid out, and its shapes stand in rows: {}.", cases.trim_end_matches('.'))),
        _ => {}
    }
    words(&note.class).map(|said| counted(note, said))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/dotfile/words/tests.rs"]
mod tests;
