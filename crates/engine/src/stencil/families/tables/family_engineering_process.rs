//! The family of the mechanical and process engineering stencils: the eight Mechanical Engineering stencils (fluid power, fasteners, springs and
//! bearings, welding symbols, geometric dimensioning and tolerancing) and the eight Process Engineering stencils of a P&ID, series 980 to 995, 526
//! masters.
//!
//! Every figure is DiaCraft's own drawing, written in the family's drawing words (`kit.rs`) from its spec's words (M18) and built by the family's
//! finisher (`look.rs`). Each stencil's module holds its observed facts (`facts.rs`), its descriptors (`masters.rs`) and what the catalogue knows of
//! each master (`tables.rs`). The family's rules are (the
//! reference's names are import keys and search words only, [`tables::ALIASES`]), (a report master's drop runs
//! the shape report of its class, `crate::report`, and places no shape).

pub(in crate::stencil) mod behave;
pub(in crate::stencil) mod kit;
pub(in crate::stencil) mod look;
pub(in crate::stencil) mod tables;

use diacraft_doc::Shape;

use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, StencilSpec, names, tree};
use look::Eng;

pub(in crate::stencil) mod valve_assembly {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod fluid_equipment {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod fluid_valves {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod fasteners_1 {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod fasteners_2 {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod springs_bearings {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod welding {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod gdt {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod equipment_general {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod heat_exchangers {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod pumps {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod vessels {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod instruments {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod pipelines {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod valves_fittings {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod annotations {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

static STENCILS: [StencilSpec; 16] = [
    StencilSpec::closed(
        "me-fluid-power-valve-assembly",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-valve-assembly"),
        &tree::MECHANICAL,
        &valve_assembly::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-valve-assembly.2-position-2-3-4-port",
        "me-fluid-power-valve-assembly.2-position-5-port",
        "me-fluid-power-valve-assembly.3-position-2-3-4-port",
        "me-fluid-power-valve-assembly.3-position-5-port",
    ]),
    StencilSpec::closed(
        "me-fluid-power-equipment",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-equipment"),
        &tree::MECHANICAL,
        &fluid_equipment::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-equipment.pump-motor-simple",
        "me-fluid-power-equipment.pump-motor-1",
        "me-fluid-power-equipment.pump-motor-2",
        "me-fluid-power-equipment.air-compressor",
    ]),
    StencilSpec::closed(
        "me-fluid-power-valves",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-valves"),
        &tree::MECHANICAL,
        &fluid_valves::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-valves.2-2-valve",
        "me-fluid-power-valves.3-2-valve",
        "me-fluid-power-valves.4-2-valve",
        "me-fluid-power-valves.5-2-valve",
    ]),
    StencilSpec::closed(
        "me-fasteners-1",
        names::in_table(&tables::STENCIL_NAMES, "me-fasteners-1"),
        &tree::MECHANICAL,
        &fasteners_1::masters::MASTERS,
    )
    .quick(&["me-fasteners-1.square-head", "me-fasteners-1.square-head-top", "me-fasteners-1.square-nut", "me-fasteners-1.hex-head"]),
    StencilSpec::closed(
        "me-fasteners-2",
        names::in_table(&tables::STENCIL_NAMES, "me-fasteners-2"),
        &tree::MECHANICAL,
        &fasteners_2::masters::MASTERS,
    )
    .quick(&[
        "me-fasteners-2.square-head-set",
        "me-fasteners-2.square-set-top",
        "me-fasteners-2.round-head-rivet",
        "me-fasteners-2.slotted-head-set",
    ]),
    StencilSpec::closed(
        "me-springs-bearings",
        names::in_table(&tables::STENCIL_NAMES, "me-springs-bearings"),
        &tree::MECHANICAL,
        &springs_bearings::masters::MASTERS,
    )
    .quick(&["me-springs-bearings.general", "me-springs-bearings.deep-groove"]),
    StencilSpec::closed(
        "me-welding-symbols",
        names::in_table(&tables::STENCIL_NAMES, "me-welding-symbols"),
        &tree::MECHANICAL,
        &welding::masters::MASTERS,
    )
    .quick(&[
        "me-welding-symbols.spot",
        "me-welding-symbols.resistance-seam",
        "me-welding-symbols.slot-plug",
        "me-welding-symbols.stud",
        "me-welding-symbols.arrow",
        "me-welding-symbols.arrow-with-bend",
    ]),
    StencilSpec::closed("me-gdt", names::in_table(&tables::STENCIL_NAMES, "me-gdt"), &tree::MECHANICAL, &gdt::masters::MASTERS)
        .quick(&["me-gdt.datum-symbol", "me-gdt.datum-old"]),
    StencilSpec::closed(
        "pe-equipment-general",
        names::in_table(&tables::STENCIL_NAMES, "pe-equipment-general"),
        &tree::PROCESS,
        &equipment_general::masters::MASTERS,
    )
    .quick(&["pe-equipment-general.breaker", "pe-equipment-general.crusher", "pe-equipment-general.mixer", "pe-equipment-general.cyclone-1"]),
    StencilSpec::closed(
        "pe-heat-exchangers",
        names::in_table(&tables::STENCIL_NAMES, "pe-heat-exchangers"),
        &tree::PROCESS,
        &heat_exchangers::masters::MASTERS,
    )
    .quick(&[
        "pe-heat-exchangers.heat-exchanger-1",
        "pe-heat-exchangers.boiler",
        "pe-heat-exchangers.cooling-tower-1",
        "pe-heat-exchangers.condenser",
    ]),
    StencilSpec::closed("pe-pumps", names::in_table(&tables::STENCIL_NAMES, "pe-pumps"), &tree::PROCESS, &pumps::masters::MASTERS).quick(&[
        "pe-pumps.in-line-pump",
        "pe-pumps.centrifugal-pump",
        "pe-pumps.selectable-compressor-1",
        "pe-pumps.selectable-fan-1",
    ]),
    StencilSpec::closed("pe-vessels", names::in_table(&tables::STENCIL_NAMES, "pe-vessels"), &tree::PROCESS, &vessels::masters::MASTERS).quick(&[
        "pe-vessels.vessel",
        "pe-vessels.column",
        "pe-vessels.autoclave",
        "pe-vessels.tank",
    ]),
    StencilSpec::closed("pe-instruments", names::in_table(&tables::STENCIL_NAMES, "pe-instruments"), &tree::PROCESS, &instruments::masters::MASTERS)
        .quick(&["pe-instruments.indicator", "pe-instruments.indicator-2", "pe-instruments.pressure-gauges", "pe-instruments.thermometers"]),
    StencilSpec::closed("pe-pipelines", names::in_table(&tables::STENCIL_NAMES, "pe-pipelines"), &tree::PROCESS, &pipelines::masters::MASTERS)
        .quick(&[]),
    StencilSpec::closed(
        "pe-valves-fittings",
        names::in_table(&tables::STENCIL_NAMES, "pe-valves-fittings"),
        &tree::PROCESS,
        &valves_fittings::masters::MASTERS,
    )
    .quick(&[
        "pe-valves-fittings.gate-valve",
        "pe-valves-fittings.globe-valve",
        "pe-valves-fittings.check-valve",
        "pe-valves-fittings.powered-valve",
    ]),
    StencilSpec::closed("pe-annotations", names::in_table(&tables::STENCIL_NAMES, "pe-annotations"), &tree::PROCESS, &annotations::masters::MASTERS)
        .quick(&["pe-annotations.interface-point-1", "pe-annotations.interface-point-2"]),
];

/// The observed facts and the figures of each stencil.
static FIGURES: [(&[Eng], Figure); 16] = [
    (&valve_assembly::facts::FACTS, valve_assembly::draw::figure),
    (&fluid_equipment::facts::FACTS, fluid_equipment::draw::figure),
    (&fluid_valves::facts::FACTS, fluid_valves::draw::figure),
    (&fasteners_1::facts::FACTS, fasteners_1::draw::figure),
    (&fasteners_2::facts::FACTS, fasteners_2::draw::figure),
    (&springs_bearings::facts::FACTS, springs_bearings::draw::figure),
    (&welding::facts::FACTS, welding::draw::figure),
    (&gdt::facts::FACTS, gdt::draw::figure),
    (&equipment_general::facts::FACTS, equipment_general::draw::figure),
    (&heat_exchangers::facts::FACTS, heat_exchangers::draw::figure),
    (&pumps::facts::FACTS, pumps::draw::figure),
    (&vessels::facts::FACTS, vessels::draw::figure),
    (&instruments::facts::FACTS, instruments::draw::figure),
    (&pipelines::facts::FACTS, pipelines::draw::figure),
    (&valves_fittings::facts::FACTS, valves_fittings::draw::figure),
    (&annotations::facts::FACTS, annotations::draw::figure),
];

pub(in crate::stencil) static FAMILY: crate::stencil::family::Family = crate::stencil::family::Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("me-fluid-power-valve-assembly", 980),
        ("me-fluid-power-equipment", 981),
        ("me-fluid-power-valves", 982),
        ("me-fasteners-1", 983),
        ("me-fasteners-2", 984),
        ("me-springs-bearings", 985),
        ("me-welding-symbols", 986),
        ("me-gdt", 987),
        ("pe-equipment-general", 988),
        ("pe-heat-exchangers", 989),
        ("pe-pumps", 990),
        ("pe-vessels", 991),
        ("pe-instruments", 992),
        ("pe-pipelines", 993),
        ("pe-valves-fittings", 994),
        ("pe-annotations", 995),
    ],
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..crate::stencil::family::Family::EMPTY
};

/// A drawing function of a stencil: the figure of a master in the family's drawing words.
type Figure = fn(&str) -> &'static str;

/// The facts and the figure of master `id`; `None` for a master of another family or a report master.
fn figure_of(id: &str) -> Option<(&'static Eng, Figure)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|e| e.facts.id == id).map(|e| (e, *draw)))
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((eng, draw)) = figure_of(spec.id) {
        look::finish(eng, draw(spec.id), units, shape);
        behave::after(spec, eng, units, shape);
    } else if spec.report().is_some() {
        behave::report_picture(shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_engineering_process/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_engineering_process/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
