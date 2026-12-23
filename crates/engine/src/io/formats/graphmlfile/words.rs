//! What the open of a GraphML file tells the person: a sentence for each class of note that applied.

use diacraft_graphml::notes::class;

use crate::import::{Note, cases_of, counted};

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
fn words(class: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match class {
        class::GRAPHS_PAGED => ("more graph in the file has a page of its own", "more graphs in the file have a page each", false),
        class::ELEMENT_UNKNOWN => ("part of the graph is not known and is left out", "parts of the graph are not known and are left out", true),
        class::NODE_INVALID => {
            ("node has no name of its own and is left out", "nodes have no name of their own, or one already used, and are left out", true)
        }
        class::EDGE_INVALID => ("edge names a node that is not there and is left out", "edges name a node that is not there and are left out", true),
        class::KEY_INVALID => {
            ("kind of data has no name of its own and is left out", "kinds of data have no name of their own and are left out", true)
        }
        class::DATA_KEY_UNKNOWN => (
            "value is of a kind the file does not describe there and is left out",
            "values are of a kind the file does not describe there and are left out",
            true,
        ),
        class::DATA_STRUCTURED => {
            ("value holds another program's structure and is left out", "values hold another program's structure and are left out", true)
        }
        class::DATA_UNPLACED => ("value belongs to no shape and is left out", "values belong to no shape and are left out", true),
        class::DATA_CUT => ("value is too long, or one too many, and is cut", "values are too long, or too many for a shape, and are cut", true),
        class::VALUE_INVALID => (
            "value could not be read, and is kept as text or replaced by the usual one",
            "values could not be read, and are kept as text or replaced by the usual ones",
            true,
        ),
        class::NESTING_UNFRAMED => {
            ("node holds a graph of its own, which is drawn beside it", "nodes hold a graph of their own, which is drawn beside them", true)
        }
        class::GROUP_OPENED => ("closed group is drawn open, with its members", "closed groups are drawn open, with their members", true),
        class::HYPEREDGE_DROPPED => {
            ("edge between more or fewer than two nodes is not drawn", "edges between more or fewer than two nodes are not drawn", true)
        }
        class::PORT_UNSUPPORTED => ("edge end at a port is glued to the whole shape", "edge ends at a port are glued to the whole shape", true),
        class::SHAPE_APPROXIMATED => {
            ("node or edge is drawn as a simpler or a similar shape", "nodes or edges are drawn as simpler or similar shapes", true)
        }
        class::GRADIENT_APPROXIMATED => {
            ("fill of two colours is drawn in its first colour", "fills of two colours are drawn in their first colour", true)
        }
        class::ARROW_APPROXIMATED => ("arrow is drawn as the nearest mark", "arrows are drawn as the nearest marks", true),
        class::EDGE_CURVE_APPROXIMATED => ("curved edge is drawn with straight lines", "curved edges are drawn with straight lines", true),
        class::LABEL_DROPPED => ("further label of a node or an edge is not drawn", "further labels of nodes or edges are not drawn", true),
        class::LABEL_MOVED => ("label from outside its node is drawn inside it", "labels from outside their nodes are drawn inside them", true),
        class::LABEL_CUT => ("label is too long and is cut", "labels are too long and are cut", true),
        class::LABEL_HTML_AS_TEXT => ("HTML label is shown as plain text", "HTML labels are shown as plain text", true),
        class::LABEL_STYLE_DROPPED => ("border, turn or icon of a label is not drawn", "borders, turns or icons of labels are not drawn", true),
        class::EXTERNAL_IGNORED => ("address the file names is not opened", "addresses the file names are not opened", true),
        class::IMAGE_DROPPED => ("picture in the file is not drawn", "pictures in the file are not drawn", false),
        _ => return None,
    })
}

/// The sentence of `note`, `None` for a class that is no GraphML file's.
pub(crate) fn sentence(note: &Note) -> Option<String> {
    let cases = cases_of(note);
    // These two are said of the whole file.
    match note.class.as_str() {
        class::LAYOUT_PARTIAL if cases.is_empty() => {
            return Some("The file gives no place for some of its nodes, so DiaCraft laid the graph out.".to_owned());
        }
        class::LAYOUT_PARTIAL => return Some(format!("The file gives no place for some of its nodes ({cases}), so DiaCraft laid the graph out.")),
        class::LAYOUT_REFUSED if cases.is_empty() => return Some("DiaCraft could not arrange the whole drawing.".to_owned()),
        class::LAYOUT_REFUSED => return Some(format!("DiaCraft could not arrange the whole drawing: {}.", cases.trim_end_matches('.'))),
        _ => {}
    }
    words(&note.class).map(|said| counted(note, said))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/words/tests.rs"]
mod tests;
