//! What the reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order its table has them.
pub mod class {
    pub const GRAPHS_PAGED: &str = "graphml_graphs_paged";
    pub const ELEMENT_UNKNOWN: &str = "graphml_element_unknown";
    pub const NODE_INVALID: &str = "graphml_node_invalid";
    pub const EDGE_INVALID: &str = "graphml_edge_invalid";
    pub const KEY_INVALID: &str = "graphml_key_invalid";
    pub const DATA_KEY_UNKNOWN: &str = "graphml_data_key_unknown";
    pub const DATA_STRUCTURED: &str = "graphml_data_structured";
    pub const DATA_UNPLACED: &str = "graphml_data_unplaced";
    pub const DATA_CUT: &str = "graphml_data_cut";
    pub const VALUE_INVALID: &str = "graphml_value_invalid";
    pub const NESTING_UNFRAMED: &str = "graphml_nesting_unframed";
    pub const GROUP_OPENED: &str = "graphml_group_opened";
    pub const HYPEREDGE_DROPPED: &str = "graphml_hyperedge_dropped";
    pub const PORT_UNSUPPORTED: &str = "graphml_port_unsupported";
    pub const SHAPE_APPROXIMATED: &str = "graphml_shape_approximated";
    pub const GRADIENT_APPROXIMATED: &str = "graphml_gradient_approximated";
    pub const ARROW_APPROXIMATED: &str = "graphml_arrow_approximated";
    pub const EDGE_CURVE_APPROXIMATED: &str = "graphml_edge_curve_approximated";
    pub const LABEL_DROPPED: &str = "graphml_label_dropped";
    pub const LABEL_MOVED: &str = "graphml_label_moved";
    pub const LABEL_CUT: &str = "graphml_label_cut";
    pub const LABEL_HTML_AS_TEXT: &str = "graphml_label_html_as_text";
    pub const LABEL_STYLE_DROPPED: &str = "graphml_label_style_dropped";
    pub const EXTERNAL_IGNORED: &str = "graphml_external_ignored";
    pub const IMAGE_DROPPED: &str = "graphml_image_dropped";
    pub const LAYOUT_PARTIAL: &str = "graphml_layout_partial";
    pub const LAYOUT_REFUSED: &str = "graphml_layout_refused";

    /// Every class, in the order the card says them.
    pub const ALL: [&str; 27] = [
        GRAPHS_PAGED,
        ELEMENT_UNKNOWN,
        NODE_INVALID,
        EDGE_INVALID,
        KEY_INVALID,
        DATA_KEY_UNKNOWN,
        DATA_STRUCTURED,
        DATA_UNPLACED,
        DATA_CUT,
        VALUE_INVALID,
        NESTING_UNFRAMED,
        GROUP_OPENED,
        HYPEREDGE_DROPPED,
        PORT_UNSUPPORTED,
        SHAPE_APPROXIMATED,
        GRADIENT_APPROXIMATED,
        ARROW_APPROXIMATED,
        EDGE_CURVE_APPROXIMATED,
        LABEL_DROPPED,
        LABEL_MOVED,
        LABEL_CUT,
        LABEL_HTML_AS_TEXT,
        LABEL_STYLE_DROPPED,
        EXTERNAL_IGNORED,
        IMAGE_DROPPED,
        LAYOUT_PARTIAL,
        LAYOUT_REFUSED,
    ];
}

/// The classes of a graph, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a file.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &class::ALL;
    const INVALID: &'static str = class::VALUE_INVALID;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/notes/tests.rs"]
mod tests;
