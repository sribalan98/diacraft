//! What the reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order its table has them.
pub mod class {
    pub const CLUSTERS_UNFRAMED: &str = "dot_clusters_unframed";
    pub const PORT_UNSUPPORTED: &str = "dot_port_unsupported";
    pub const LOOP_PORT_MOVED: &str = "dot_loop_port_moved";
    pub const SHAPE_APPROXIMATED: &str = "dot_shape_approximated";
    pub const ATTRIBUTE_UNSUPPORTED: &str = "dot_attribute_unsupported";
    pub const STYLE_UNSUPPORTED: &str = "dot_style_unsupported";
    pub const COLOUR_UNKNOWN: &str = "dot_colour_unknown";
    pub const COLOUR_LIST_APPROXIMATED: &str = "dot_colour_list_approximated";
    pub const ARROW_APPROXIMATED: &str = "dot_arrow_approximated";
    pub const LABEL_HTML_AS_TEXT: &str = "dot_label_html_as_text";
    pub const LABEL_RECORD_AS_TEXT: &str = "dot_label_record_as_text";
    pub const LABEL_DROPPED: &str = "dot_label_dropped";
    pub const LABEL_CUT: &str = "dot_label_cut";
    pub const VALUE_INVALID: &str = "dot_value_invalid";
    pub const EDGE_PATH_EXTRA: &str = "dot_edge_path_extra";
    pub const EDGE_PATH_INVALID: &str = "dot_edge_path_invalid";
    pub const LAYOUT_PARTIAL: &str = "dot_layout_partial";
    pub const LAYOUT_REFUSED: &str = "dot_layout_refused";
    pub const GRAPHS_IGNORED: &str = "dot_graphs_ignored";
    pub const TEXT_NOT_UTF8: &str = "dot_text_not_utf8";
    pub const NUMBER_SPLIT: &str = "dot_number_split";
    pub const EXTERNAL_IGNORED: &str = "dot_external_ignored";

    /// Every class, in the order the card says them.
    pub const ALL: [&str; 22] = [
        CLUSTERS_UNFRAMED,
        PORT_UNSUPPORTED,
        LOOP_PORT_MOVED,
        SHAPE_APPROXIMATED,
        ATTRIBUTE_UNSUPPORTED,
        STYLE_UNSUPPORTED,
        COLOUR_UNKNOWN,
        COLOUR_LIST_APPROXIMATED,
        ARROW_APPROXIMATED,
        LABEL_HTML_AS_TEXT,
        LABEL_RECORD_AS_TEXT,
        LABEL_DROPPED,
        LABEL_CUT,
        VALUE_INVALID,
        EDGE_PATH_EXTRA,
        EDGE_PATH_INVALID,
        LAYOUT_PARTIAL,
        LAYOUT_REFUSED,
        GRAPHS_IGNORED,
        TEXT_NOT_UTF8,
        NUMBER_SPLIT,
        EXTERNAL_IGNORED,
    ];
}

/// The classes of a graph, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a graph.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &class::ALL;
    const INVALID: &'static str = class::VALUE_INVALID;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/notes/tests.rs"]
mod tests;
