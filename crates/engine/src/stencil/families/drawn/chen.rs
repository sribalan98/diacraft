//! Chen's Database Notation (`chen`, GUID series 21): the ten masters of the reference stencil, whose descriptors, facts and
//! figures are the family's (`family_software_notation`), and Total Participation, DiaCraft's extra, drawn here: a double line (`CompoundType` 1, of the second batch's
//! notation spec) of 3 points, so that it stays a routed connector and the renderer draws the two bands. The ten keep their ids, GUIDs and ordinals; Key Attribute is now Primary Key attribute,
//! Multivalued Attribute Multi-valued Attribute and Link Relationship Connector (the old names find them too), and none of the figures has connection points.

use crate::stencil::family_software_notation::masters;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, More, Outline, Route};

/// The series of the stencil's masters in their GUIDs (`D1AC0015-...`).
const SERIES: u16 = 21;

/// The double line of total participation: `CompoundType` 1 at 3 points, so that each band is a point wide with a point between them.
const TOTAL_PARTICIPATION: ConnectorLook =
    ConnectorLook { route: Route::Straight, weight_pt: Some(3.0), compound: Some(1), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

/// The masters in the order the Shapes window lists them: the reference's ten, then Total Participation, DiaCraft's extra.
pub(in crate::stencil) static MASTERS: [MasterSpec; 11] = [
    masters::CHEN_ENTITY,
    masters::CHEN_WEAK_ENTITY,
    masters::CHEN_ASSOCIATIVE_ENTITY,
    masters::CHEN_ATTRIBUTE,
    masters::CHEN_KEY_ATTRIBUTE,
    masters::CHEN_MULTIVALUED_ATTRIBUTE,
    masters::CHEN_DERIVED_ATTRIBUTE,
    masters::CHEN_RELATIONSHIP,
    masters::CHEN_IDENTIFYING_RELATIONSHIP,
    masters::CHEN_LINK,
    MasterSpec {
        identity: (SERIES, 11),
        id: "chen.total-participation",
        name: crate::stencil::names::master("chen.total-participation"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(TOTAL_PARTICIPATION),
        points: &[],
        more: &More::NONE,
    },
];

/// The search words of DiaCraft's extra, space separated, or `""`; the family's words of the reference's masters are read first
/// (`family_software_notation::tables::words`).
pub(in crate::stencil) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "chen.total-participation" => "total participation double line mandatory every connector",
        _ => "",
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/chen/tests.rs"]
mod tests;
