//! **The workflow stencils**: Department, Work Flow Objects and Work Flow Steps with their separate 3-D stencils, and Workflow Actions, Workflow Actions (Classic),
//! Workflow Conditions, Workflow Conditions (Classic), Workflow Stages and Steps and Workflow Terminators (Classic): 290 masters in 12 stencils, series 280 to 291, closed in a new session.
//! The masters follow `/{department,department-3d,work-flow-objects,work-flow-objects-3d,work-flow-steps,work-flow-steps-3d,workflow-actions,workflow-actions-classic,
//! workflow-conditions,workflow-conditions-classic,workflow-stages-and-steps,workflow-terminators-classic}.md`, drawn by DiaCraft from those descriptions:
//! titles are generic where the reference names a vendor's product, and one master is renamed.
//!
//! * [`FAMILY`] is the registration of the family: the stencils, names, series, what is known of each master ([`catalog`]), the aliases, the search words and the finisher;
//! * [`data`] holds each master's fields, [`masters`] the descriptors, names and search words;
//! * [`build`] is the finisher that makes each master's shape: the members of a picture, the boxes and glyphs, the text blocks, controls, menu rows, locks and kind cells;
//! * [`pictures`] and [`glyphs`] are our own drawings on the pen ([`pen`]), and [`relief`] is the one 3-D effect (shared with the other families).

pub(in crate::stencil) mod build;
mod catalog;
mod data;
mod glyphs;
mod masters;
pub(in crate::stencil) mod pen;
pub(in crate::stencil) mod pictures;
pub(in crate::stencil) mod relief;
mod spec;

use diacraft_doc::Shape;

use crate::stencil::container::Side;
use crate::stencil::dress::{Dress, Role};
use crate::stencil::family::Family;
use crate::stencil::look::{ConnectorLook, LineEnd};
use crate::stencil::{MasterSpec, More, Outline, StencilSpec, TextBox, Units, names, tree};
use spec::Def;

/// The series of the first stencil: the family holds 280 to 291.
pub(in crate::stencil) const FIRST_SERIES: u16 = 280;

const MM_PER_INCH: f64 = 25.4;

/// A hidden master of the family.
static HIDDEN: More = More { dress: None, hidden: true, brings: &[] };
/// A master with nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };
/// A stage, a step or a loop is a container (M12): its heading at the top, a margin of 15 mm.
static FRAME_DRESS: Dress = Dress { obj_type: Some(4), role: Role::Container { heading: Side::Top, margin_in: 15.0 / MM_PER_INCH }, ..Dress::NONE };
static FRAME: More = More { dress: Some(&FRAME_DRESS), hidden: false, brings: &[] };

/// The line of the 3-D stencils' Dynamic connector: no mark at its begin, a solid arrowhead at its end, 0.24 points (field M13).
const CONNECTOR_LOOK: ConnectorLook = ConnectorLook {
    begin: LineEnd::None,
    end: LineEnd::Number(4),
    pattern: 1,
    guard_pattern: false,
    route: crate::stencil::look::Route::Page,
    weight_pt: Some(0.24),
    compound: None,
};

/// The registration of the family: its stencils follow the earlier ones in More Shapes, under Flowchart.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &masters::STENCIL_NAMES,
    stencil_aliases: &masters::REFERENCE_TITLES,
    master_names: &masters::MASTER_NAMES,
    series: &masters::SERIES,
    catalog: &catalog::BY_IDENTITY,
    aliases: &catalog::ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// The twelve stencils, in the order of the specs, each with the Quick Shapes its spec names (the tester saw no divider in Terminators, so it takes the catalogue's own default).
static STENCILS: [StencilSpec; 12] = [
    stencil("workflow-departments", &masters::DEPARTMENTS).quick(&masters::DEPARTMENTS_QUICK),
    stencil("workflow-departments-3d", &masters::DEPARTMENTS_3D).quick(&masters::DEPARTMENTS_3D_QUICK),
    stencil("workflow-objects", &masters::OBJECTS).quick(&masters::OBJECTS_QUICK),
    stencil("workflow-objects-3d", &masters::OBJECTS_3D).quick(&masters::OBJECTS_3D_QUICK),
    stencil("workflow-steps", &masters::STEPS).quick(&masters::STEPS_QUICK),
    stencil("workflow-steps-3d", &masters::STEPS_3D).quick(&masters::STEPS_3D_QUICK),
    stencil("workflow-actions", &masters::ACTIONS).quick(&masters::ACTIONS_QUICK),
    stencil("workflow-actions-classic", &masters::ACTIONS_CLASSIC).quick(&masters::ACTIONS_CLASSIC_QUICK),
    stencil("workflow-conditions", &masters::CONDITIONS).quick(&masters::CONDITIONS_QUICK),
    stencil("workflow-conditions-classic", &masters::CONDITIONS_CLASSIC).quick(&masters::CONDITIONS_CLASSIC_QUICK),
    stencil("workflow-stages-steps", &masters::STAGES).quick(&masters::STAGES_QUICK),
    stencil("workflow-terminators-classic", &masters::TERMINATORS),
];

/// The descriptor of one master: a picture or a box is a group whose finisher makes its members, a line is a connector.
const fn master(def: &'static Def, series: u16, container: bool) -> MasterSpec {
    let line = def.is_line();
    let more = if def.hidden {
        &HIDDEN
    } else if container {
        &FRAME
    } else {
        &PLAIN
    };
    MasterSpec {
        identity: (series, def.at),
        id: def.id,
        name: def.name,
        width: def.mm.0 / MM_PER_INCH,
        height: if line { 0.0 } else { def.mm.1 / MM_PER_INCH },
        outline: if line { Outline::Connector(CONNECTOR_LOOK) } else { Outline::Group { members: &[], text: TextBox::FULL } },
        points: def.points,
        more,
    }
}

const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&masters::STENCIL_NAMES, id), &tree::FLOWCHART, held)
}

/// The master data of the stencil of `series`, in the order of its ordinals.
fn table(series: u16) -> Option<&'static [Def]> {
    Some(match series.checked_sub(FIRST_SERIES)? {
        0 => &data::DEPARTMENTS,
        1 => &data::DEPARTMENTS_3D,
        2 => &data::OBJECTS,
        3 => &data::OBJECTS_3D,
        4 => &data::STEPS,
        5 => &data::STEPS_3D,
        6 => &data::ACTIONS,
        7 => &data::ACTIONS_CLASSIC,
        8 => &data::CONDITIONS,
        9 => &data::CONDITIONS_CLASSIC,
        10 => &data::STAGES,
        11 => &data::TERMINATORS,
        _ => return None,
    })
}

/// The data of a master of this family: its stencil is its series and its place in the table its ordinal.
fn def_of(spec: &MasterSpec) -> Option<&'static Def> {
    let (series, at) = spec.identity;
    table(series)?.get(usize::from(at.checked_sub(1)?)).filter(|d| d.id == spec.id)
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`build`]). Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(def) = def_of(spec) {
        build::finish(def, units, shape);
    }
}

/// The search words DiaCraft adds to a master of this family (field M1), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/family_workflow/tests.rs"]
mod tests;
