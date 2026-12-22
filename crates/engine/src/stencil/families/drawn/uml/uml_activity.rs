//! UML Activity (`uml-activity`, GUID series 12): the fifteen masters of the reference stencil: the control nodes, the vertical swimlane and the note, then the six hidden parts of a cross-functional structure, filled. The descriptors, facts and figures are the family's
//! (`family_software_notation`); this module holds the stencil's listing in the order the Shapes window shows it.

use crate::stencil::MasterSpec;
use crate::stencil::family_software_notation::masters;

pub(in crate::stencil) static MASTERS: [MasterSpec; 15] = [
    masters::UML_ACTIVITY_INITIAL_NODE,
    masters::UML_ACTIVITY_ACTION,
    masters::UML_ACTIVITY_DECISION,
    masters::UML_ACTIVITY_MERGE_NODE,
    masters::UML_ACTIVITY_FORK_NODE,
    masters::UML_ACTIVITY_JOIN_NODE,
    masters::UML_ACTIVITY_FINAL_NODE,
    masters::UML_ACTIVITY_SWIMLANE_VERTICAL,
    masters::UML_ACTIVITY_NOTE,
    masters::UML_ACTIVITY_CFF_CONTAINER,
    masters::UML_ACTIVITY_SWIMLANE_LIST,
    masters::UML_ACTIVITY_PHASE_LIST,
    masters::UML_ACTIVITY_SWIMLANE,
    masters::UML_ACTIVITY_SEPARATOR_VERTICAL,
    masters::UML_ACTIVITY_SEPARATOR,
];

/// The search words of the master with this id, space separated, or `""`: the family's words are read first (`family_software_notation::tables::words`).
pub(in crate::stencil) fn keywords(_master_id: &str) -> &'static str {
    ""
}
