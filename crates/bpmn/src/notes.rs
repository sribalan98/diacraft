//! What the reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order its table has them.
pub mod class {
    pub const NOT_DEPICTED: &str = "bpmn_not_depicted";
    pub const DI_UNRESOLVED: &str = "bpmn_di_unresolved";
    pub const DEPICTED_TWICE: &str = "bpmn_depicted_twice";
    pub const BOUNDS_INVALID: &str = "bpmn_bounds_invalid";
    pub const EDGE_PATH_INVALID: &str = "bpmn_edge_path_invalid";
    pub const UNITS_USED: &str = "bpmn_units_used";
    pub const RESOLUTION_IGNORED: &str = "bpmn_resolution_ignored";
    pub const DIAGRAMS_DROPPED: &str = "bpmn_diagrams_dropped";
    pub const LAYOUT_MADE: &str = "bpmn_layout_made";
    pub const LAYOUT_REFUSED: &str = "bpmn_layout_refused";
    pub const SUBPROCESS_CONTENT_HIDDEN: &str = "bpmn_subprocess_content_hidden";
    pub const BOUNDARY_UNATTACHED: &str = "bpmn_boundary_unattached";
    pub const EVENT_DEFINITION_UNSUPPORTED: &str = "bpmn_event_definition_unsupported";
    pub const LANE_NESTING_FLATTENED: &str = "bpmn_lane_nesting_flattened";
    pub const LANE_SETS_EXTRA: &str = "bpmn_lane_sets_extra";
    pub const POOL_ADDED: &str = "bpmn_pool_added";
    pub const EXPRESSION_NOT_KEPT: &str = "bpmn_expression_not_kept";
    pub const MESSAGE_DECORATOR_DROPPED: &str = "bpmn_message_decorator_dropped";
    pub const DATA_ASSOCIATION_EXTRA_SOURCES: &str = "bpmn_data_association_extra_sources";
    pub const END_UNGLUED: &str = "bpmn_end_unglued";
    pub const REFERENCE_UNRESOLVED: &str = "bpmn_reference_unresolved";
    pub const ID_REPEATED: &str = "bpmn_id_repeated";
    pub const IMPORT_IGNORED: &str = "bpmn_import_ignored";
    pub const EXTENSION_IGNORED: &str = "bpmn_extension_ignored";
    pub const ELEMENT_UNSUPPORTED: &str = "bpmn_element_unsupported";
    pub const NOT_CARRIED: &str = "bpmn_not_carried";
    pub const TEXT_CUT: &str = "bpmn_text_cut";

    /// Every class, in the order the card says them.
    pub const ALL: [&str; 27] = [
        NOT_DEPICTED,
        DI_UNRESOLVED,
        DEPICTED_TWICE,
        BOUNDS_INVALID,
        EDGE_PATH_INVALID,
        UNITS_USED,
        RESOLUTION_IGNORED,
        DIAGRAMS_DROPPED,
        LAYOUT_MADE,
        LAYOUT_REFUSED,
        SUBPROCESS_CONTENT_HIDDEN,
        BOUNDARY_UNATTACHED,
        EVENT_DEFINITION_UNSUPPORTED,
        LANE_NESTING_FLATTENED,
        LANE_SETS_EXTRA,
        POOL_ADDED,
        EXPRESSION_NOT_KEPT,
        MESSAGE_DECORATOR_DROPPED,
        DATA_ASSOCIATION_EXTRA_SOURCES,
        END_UNGLUED,
        REFERENCE_UNRESOLVED,
        ID_REPEATED,
        IMPORT_IGNORED,
        EXTENSION_IGNORED,
        ELEMENT_UNSUPPORTED,
        NOT_CARRIED,
        TEXT_CUT,
    ];
}

/// The classes of a process model, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a process model.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &class::ALL;
    const INVALID: &'static str = class::BOUNDS_INVALID;
}

/// A case that names an element by its id and what of it is meant: `f2: targetRef`, or the word alone for an element with no id.
pub(crate) fn case(id: &str, word: &str) -> String {
    if id.is_empty() { word.to_owned() } else { format!("{id}: {word}") }
}
