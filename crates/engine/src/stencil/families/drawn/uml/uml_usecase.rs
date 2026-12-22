//! UML Use Case (`uml-usecase`, GUID series 10): the eight masters of the use case diagram the reference stencil holds, whose
//! descriptors, facts and figures are the family's (`family_software_notation`), and DiaCraft's two extras beside them, drawn here: the Note (the Class stencil's dog-eared box) and the Note
//! Link (a dashed straight line). Actor, Use Case, Subject (now Subsystem), Association, Include, Extend and Generalization keep their ids, GUIDs and ordinals; Dependency is
//! ordinal 10. Actor and Use Case have no connection points now: a connector glues to their outline.

use crate::stencil::family_software_notation::masters;
use crate::stencil::uml_class::NOTE_MORE;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, More, Outline, Route, TextBox, kit};

/// The GUID series of this stencil's masters.
const SERIES: u16 = 10;

/// The masters in the order the Shapes window lists them: the reference's eight, the Note after Subsystem, Note Link last.
pub(in crate::stencil) static MASTERS: [MasterSpec; 10] = [
    masters::UML_USECASE_ACTOR,
    masters::UML_USECASE_USE_CASE,
    masters::UML_USECASE_SUBJECT,
    MasterSpec {
        id: "uml-usecase.note",
        name: crate::stencil::names::master("uml-usecase.note"),
        width: 1.4,
        height: 0.8,
        identity: (SERIES, 4),
        outline: Outline::Code { build: kit::note, text: TextBox::FULL },
        points: &kit::SIDES,
        more: &NOTE_MORE,
    },
    masters::UML_USECASE_ASSOCIATION,
    masters::UML_USECASE_INCLUDE,
    masters::UML_USECASE_EXTEND,
    masters::UML_USECASE_GENERALIZATION,
    masters::UML_USECASE_DEPENDENCY,
    line("uml-usecase.note-link", crate::stencil::names::master("uml-usecase.note-link"), 9, straight(LineEnd::None, LineEnd::None, 2), &More::NONE),
];

/// A straight line with these ends.
const fn straight(begin: LineEnd, end: LineEnd, pattern: u8) -> ConnectorLook {
    ConnectorLook { begin, end, pattern, guard_pattern: false, route: Route::Straight, weight_pt: None, compound: None }
}

const fn line(id: &'static str, name: &'static str, ordinal: u16, look: ConnectorLook, more: &'static More) -> MasterSpec {
    MasterSpec { id, name, width: 1.5, height: 0.0, identity: (SERIES, ordinal), outline: Outline::Connector(look), points: &[], more }
}

/// The search words of DiaCraft's extras, space separated, or `""`; the family's words of the reference's masters are read first
/// (`family_software_notation::tables::words`).
pub(in crate::stencil) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "uml-usecase.note" => "comment annotation remark text",
        "uml-usecase.note-link" => "comment annotation anchor connector",
        _ => "",
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/uml/uml_usecase/tests.rs"]
mod tests;
