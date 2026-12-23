//! UML Component (`uml-component`, GUID series 14): the eleven masters of the reference stencil: the component, its two interfaces, the package and the note, the lines and Composite, filled. The descriptors, facts and figures are the family's
//! (`family_software_notation`); this module holds the stencil's listing in the order the Shapes window shows it.

use crate::stencil::MasterSpec;
use crate::stencil::family_software_notation::masters;

pub(in crate::stencil) static MASTERS: [MasterSpec; 11] = [
    masters::UML_COMPONENT_COMPONENT,
    masters::UML_COMPONENT_PROVIDED_INTERFACE,
    masters::UML_COMPONENT_REQUIRED_INTERFACE,
    masters::UML_COMPONENT_PACKAGE,
    masters::UML_COMPONENT_NOTE,
    masters::UML_COMPONENT_ASSOCIATION,
    masters::UML_COMPONENT_DIRECTED_ASSOCIATION,
    masters::UML_COMPONENT_AGGREGATION,
    masters::UML_COMPONENT_COMPOSITION,
    masters::UML_COMPONENT_DEPENDENCY,
    masters::UML_COMPONENT_COMPOSITE,
];

/// The search words of the master with this id, space separated, or `""`: the family's words are read first (`family_software_notation::tables::words`).
pub(in crate::stencil) fn keywords(_master_id: &str) -> &'static str {
    ""
}
