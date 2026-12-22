//! What the reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order its table has them.
pub mod class {
    pub const SUBGRAPHS_UNFRAMED: &str = "mermaid_subgraphs_unframed";
    pub const LINK_TO_SUBGRAPH_DROPPED: &str = "mermaid_link_to_subgraph_dropped";
    pub const SHAPE_APPROXIMATED: &str = "mermaid_shape_approximated";
    pub const ARROW_APPROXIMATED: &str = "mermaid_arrow_approximated";
    pub const STYLE_UNSUPPORTED: &str = "mermaid_style_unsupported";
    pub const COLOUR_UNKNOWN: &str = "mermaid_colour_unknown";
    pub const LABEL_MARKUP_AS_TEXT: &str = "mermaid_label_markup_as_text";
    pub const ICON_AS_TEXT: &str = "mermaid_icon_as_text";
    pub const ENTITY_UNKNOWN: &str = "mermaid_entity_unknown";
    pub const LABEL_CUT: &str = "mermaid_label_cut";
    pub const METADATA_IGNORED: &str = "mermaid_metadata_ignored";
    pub const EDGE_OPTION_IGNORED: &str = "mermaid_edge_option_ignored";
    pub const DIRECTION_IGNORED: &str = "mermaid_direction_ignored";
    pub const CLICK_IGNORED: &str = "mermaid_click_ignored";
    pub const EXTERNAL_IGNORED: &str = "mermaid_external_ignored";
    pub const CONFIG_IGNORED: &str = "mermaid_config_ignored";
    pub const DIRECTIVE_IGNORED: &str = "mermaid_directive_ignored";
    pub const LAYOUT_REFUSED: &str = "mermaid_layout_refused";

    /// Every class, in the order the card says them.
    pub const ALL: [&str; 18] = [
        SUBGRAPHS_UNFRAMED,
        LINK_TO_SUBGRAPH_DROPPED,
        SHAPE_APPROXIMATED,
        ARROW_APPROXIMATED,
        STYLE_UNSUPPORTED,
        COLOUR_UNKNOWN,
        LABEL_MARKUP_AS_TEXT,
        ICON_AS_TEXT,
        ENTITY_UNKNOWN,
        LABEL_CUT,
        METADATA_IGNORED,
        EDGE_OPTION_IGNORED,
        DIRECTION_IGNORED,
        CLICK_IGNORED,
        EXTERNAL_IGNORED,
        CONFIG_IGNORED,
        DIRECTIVE_IGNORED,
        LAYOUT_REFUSED,
    ];
}

/// The classes of a flowchart, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a flowchart.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &class::ALL;
    const INVALID: &'static str = class::STYLE_UNSUPPORTED;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/notes/tests.rs"]
mod tests;
