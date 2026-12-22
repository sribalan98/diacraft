//! The family of the electrical engineering stencils: More Shapes > Engineering > Electrical Engineering, fifteen current stencils and five
//! "(Classic)" files, 630 masters (series 930 to 949).
//!
//! Every figure is DiaCraft's own drawing, written in code from its spec's words (M18) and drawn by the family's finisher (`look.rs`) with the words
//! of `kit.rs`. Each stencil's module holds its observed facts (`facts.rs`), its descriptors (`masters.rs`), the builder of each master (`draw.rs`,
//! dispatched by `looks.rs`) and what the catalogue knows of each master (`tables.rs`). The family's rules are
//! (a name a classic stencil shares is found in
//! it first, `find_master_in`), (no look names a standard or claims to conform to one).

pub(in crate::stencil) mod kit;
pub(in crate::stencil) mod look;
pub(in crate::stencil) mod parts;
pub(in crate::stencil) mod tables;

use diacraft_doc::Shape;

use crate::stencil::family::{Alias, Family};
use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, StencilSpec, names, tree};
use look::Ee;

macro_rules! stencil_modules {
    ($($name:ident),* $(,)?) => {
        $(
            pub(in crate::stencil) mod $name {
                pub(in crate::stencil) mod draw;
                pub(in crate::stencil) mod facts;
                pub(in crate::stencil) mod looks;
                pub(in crate::stencil) mod masters;
            }
        )*
    };
}

stencil_modules!(
    fundamental_items,
    fundamental_items_classic,
    semiconductors,
    semiconductors_classic,
    switches_relays,
    switches_relays_classic,
    transmission_paths,
    transmission_paths_classic,
    qualifying_symbols,
    qualifying_symbols_classic,
    ic_components,
    composite_assemblies,
    analog_digital_logic,
    maintenance_symbols,
    maps_charts,
    rotating_mechanical,
    telecom,
    terminals_connectors,
    transformers_windings,
    vhf_uhf_shf,
);

static STENCILS: [StencilSpec; 20] = [
    ee(
        "ee-fundamental-items",
        &fundamental_items::masters::MASTERS,
        &[
            "ee-fundamental-items.resistor",
            "ee-fundamental-items.capacitor",
            "ee-fundamental-items.ac-source",
            "ee-fundamental-items.dc-source",
            "ee-fundamental-items.equipotentiality",
            "ee-fundamental-items.ground",
            "ee-fundamental-items.inductor",
            "ee-fundamental-items.crystal",
        ],
    ),
    ee(
        "ee-fundamental-items-classic",
        &fundamental_items_classic::masters::MASTERS,
        &[
            "ee-fundamental-items-classic.resistor",
            "ee-fundamental-items-classic.capacitor",
            "ee-fundamental-items-classic.ac-source",
            "ee-fundamental-items-classic.dc-source",
            "ee-fundamental-items-classic.equipotentiality",
            "ee-fundamental-items-classic.ground",
            "ee-fundamental-items-classic.inductor",
            "ee-fundamental-items-classic.crystal",
        ],
    ),
    ee(
        "ee-semiconductors",
        &semiconductors::masters::MASTERS,
        &["ee-semiconductors.bipolar", "ee-semiconductors.diode", "ee-semiconductors.photodiode", "ee-semiconductors.mosfet-n-type"],
    ),
    ee(
        "ee-semiconductors-classic",
        &semiconductors_classic::masters::MASTERS,
        &[
            "ee-semiconductors-classic.bipolar",
            "ee-semiconductors-classic.diode",
            "ee-semiconductors-classic.photodiode",
            "ee-semiconductors-classic.mosfet",
        ],
    ),
    ee(
        "ee-switches-relays",
        &switches_relays::masters::MASTERS,
        &["ee-switches-relays.relay", "ee-switches-relays.relay-contacts", "ee-switches-relays.switch-disconnector", "ee-switches-relays.fuse"],
    ),
    ee(
        "ee-switches-relays-classic",
        &switches_relays_classic::masters::MASTERS,
        &[
            "ee-switches-relays-classic.relay",
            "ee-switches-relays-classic.relay-contacts",
            "ee-switches-relays-classic.switch-disconnector",
            "ee-switches-relays-classic.fuse",
        ],
    ),
    ee("ee-transmission-paths", &transmission_paths::masters::MASTERS, &["ee-transmission-paths.bus-width", "ee-transmission-paths.straight-bus"]),
    ee(
        "ee-transmission-paths-classic",
        &transmission_paths_classic::masters::MASTERS,
        &["ee-transmission-paths-classic.bus-width", "ee-transmission-paths-classic.straight-bus"],
    ),
    ee("ee-qualifying-symbols", &qualifying_symbols::masters::MASTERS, &["ee-qualifying-symbols.3-phase-zigzag", "ee-qualifying-symbols.4-phase"]),
    ee(
        "ee-qualifying-symbols-classic",
        &qualifying_symbols_classic::masters::MASTERS,
        &["ee-qualifying-symbols-classic.3-phase-zigzag", "ee-qualifying-symbols-classic.4-phase"],
    ),
    ee(
        "ee-ic-components",
        &ic_components::masters::MASTERS,
        &[
            "ee-ic-components.4x-building-block-complete",
            "ee-ic-components.negative-logic-dot",
            "ee-ic-components.mux-4",
            "ee-ic-components.4-bit-counter",
            "ee-ic-components.4-bit-d-a-converter",
            "ee-ic-components.4-bit-register",
        ],
    ),
    ee(
        "ee-composite-assemblies",
        &composite_assemblies::masters::MASTERS,
        &[
            "ee-composite-assemblies.amplifier",
            "ee-composite-assemblies.rectifier",
            "ee-composite-assemblies.1-way-repeater",
            "ee-composite-assemblies.2-way-repeater",
            "ee-composite-assemblies.bridge-rectifier",
            "ee-composite-assemblies.demodulator",
        ],
    ),
    ee(
        "ee-analog-digital-logic",
        &analog_digital_logic::masters::MASTERS,
        &[
            "ee-analog-digital-logic.logic-gate-2",
            "ee-analog-digital-logic.inverter",
            "ee-analog-digital-logic.flip-flop",
            "ee-analog-digital-logic.negative-logic-dot",
            "ee-analog-digital-logic.i-o-port",
            "ee-analog-digital-logic.signal-waveforms",
        ],
    ),
    ee(
        "ee-maintenance-symbols",
        &maintenance_symbols::masters::MASTERS,
        &["ee-maintenance-symbols.signal-generator", "ee-maintenance-symbols.linear-element"],
    ),
    ee(
        "ee-maps-charts",
        &maps_charts::masters::MASTERS,
        &["ee-maps-charts.radio-station-1", "ee-maps-charts.radio-station-2", "ee-maps-charts.portable-station", "ee-maps-charts.mobile-station"],
    ),
    ee(
        "ee-rotating-mechanical",
        &rotating_mechanical::masters::MASTERS,
        &[
            "ee-rotating-mechanical.rotating-machine",
            "ee-rotating-mechanical.armature",
            "ee-rotating-mechanical.brush",
            "ee-rotating-mechanical.field",
        ],
    ),
    ee("ee-telecom", &telecom::masters::MASTERS, &["ee-telecom.frequency-band", "ee-telecom.frequency-spectrum-element"]),
    ee(
        "ee-terminals-connectors",
        &terminals_connectors::masters::MASTERS,
        &["ee-terminals-connectors.adapter", "ee-terminals-connectors.circuit-terminal"],
    ),
    ee(
        "ee-transformers-windings",
        &transformers_windings::masters::MASTERS,
        &[
            "ee-transformers-windings.transformer",
            "ee-transformers-windings.magnetic-core",
            "ee-transformers-windings.inductor",
            "ee-transformers-windings.choke",
        ],
    ),
    ee(
        "ee-vhf-uhf-shf",
        &vhf_uhf_shf::masters::MASTERS,
        &[
            "ee-vhf-uhf-shf.discontinuity",
            "ee-vhf-uhf-shf.equivalent-series",
            "ee-vhf-uhf-shf.capacitive-reactance",
            "ee-vhf-uhf-shf.inductive-reactance",
        ],
    ),
];

/// The observed facts and the builders of each stencil, in the order of [`STENCILS`].
static FIGURES: [(&[Ee], look::Builders); 20] = [
    (&fundamental_items::facts::FACTS, fundamental_items::looks::builder),
    (&fundamental_items_classic::facts::FACTS, fundamental_items_classic::looks::builder),
    (&semiconductors::facts::FACTS, semiconductors::looks::builder),
    (&semiconductors_classic::facts::FACTS, semiconductors_classic::looks::builder),
    (&switches_relays::facts::FACTS, switches_relays::looks::builder),
    (&switches_relays_classic::facts::FACTS, switches_relays_classic::looks::builder),
    (&transmission_paths::facts::FACTS, transmission_paths::looks::builder),
    (&transmission_paths_classic::facts::FACTS, transmission_paths_classic::looks::builder),
    (&qualifying_symbols::facts::FACTS, qualifying_symbols::looks::builder),
    (&qualifying_symbols_classic::facts::FACTS, qualifying_symbols_classic::looks::builder),
    (&ic_components::facts::FACTS, ic_components::looks::builder),
    (&composite_assemblies::facts::FACTS, composite_assemblies::looks::builder),
    (&analog_digital_logic::facts::FACTS, analog_digital_logic::looks::builder),
    (&maintenance_symbols::facts::FACTS, maintenance_symbols::looks::builder),
    (&maps_charts::facts::FACTS, maps_charts::looks::builder),
    (&rotating_mechanical::facts::FACTS, rotating_mechanical::looks::builder),
    (&telecom::facts::FACTS, telecom::looks::builder),
    (&terminals_connectors::facts::FACTS, terminals_connectors::looks::builder),
    (&transformers_windings::facts::FACTS, transformers_windings::looks::builder),
    (&vhf_uhf_shf::facts::FACTS, vhf_uhf_shf::looks::builder),
];

/// The reference's names DiaCraft writes otherwise: import keys, and search words but the maker's word. A classic stencil's key holds in it alone.
static ALIASES: [Alias; 24] = [
    Alias::name("Junction/ crossing", "ee-transmission-paths-classic.junction-crossing").in_stencil("ee-transmission-paths-classic"),
    Alias::name("3-phase  delta 1", "ee-qualifying-symbols.3-phase-delta-1"),
    Alias::name("3-phase  delta 2", "ee-qualifying-symbols.3-phase-delta-2"),
    Alias::name("3-phase  delta 3", "ee-qualifying-symbols.3-phase-delta-3"),
    Alias::name("3-phase  delta 4", "ee-qualifying-symbols.3-phase-delta-4"),
    Alias::name("3-phase  zigzag", "ee-qualifying-symbols.3-phase-zigzag"),
    Alias::name("6-phase  fork", "ee-qualifying-symbols.6-phase-fork"),
    Alias::name("3-phase  delta 1", "ee-qualifying-symbols-classic.3-phase-delta-1").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name("3-phase  delta 2", "ee-qualifying-symbols-classic.3-phase-delta-2").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name("3-phase  delta 3", "ee-qualifying-symbols-classic.3-phase-delta-3").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name("3-phase  delta 4", "ee-qualifying-symbols-classic.3-phase-delta-4").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name("3-phase  zigzag", "ee-qualifying-symbols-classic.3-phase-zigzag").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name(" 6-phase double star", "ee-qualifying-symbols-classic.6-phase-double-star").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name(" 6-phase  fork", "ee-qualifying-symbols-classic.6-phase-fork").in_stencil("ee-qualifying-symbols-classic"),
    Alias::name("2 - 4 decoder", "ee-ic-components.2-4-decoder"),
    Alias::name("3 - 8 decoder", "ee-ic-components.3-8-decoder"),
    Alias::id("Position transmitter Desynn", "ee-composite-assemblies.position-transmitter-dc-resistive"),
    Alias::name("Fire ext. actuator", "ee-composite-assemblies.fire-extinguisher-actuator"),
    Alias::name("Fire ext. double", "ee-composite-assemblies.fire-extinguisher-double"),
    Alias::name("Radio  station 1", "ee-maps-charts.radio-station-1"),
    Alias::name("Radio  station 2", "ee-maps-charts.radio-station-2"),
    Alias::name("Pot. trans. 3 windings", "ee-transformers-windings.potential-transformer-3-windings"),
    Alias::name("1-phase induction volt. reg.", "ee-transformers-windings.1-phase-induction-voltage-regulator"),
    Alias::name("Triplex induction volt. reg.", "ee-transformers-windings.triplex-induction-voltage-regulator"),
];

/// The reference titles of the classic files, without the product's name.
static STENCIL_ALIASES: [(&str, &str); 5] = [
    ("Fundamental Items - 2013", "ee-fundamental-items-classic"),
    ("Semiconductors and Electron Tubes - 2013", "ee-semiconductors-classic"),
    ("Switches and Relays - 2013", "ee-switches-relays-classic"),
    ("Transmission Paths - 2013", "ee-transmission-paths-classic"),
    ("Qualifying Symbols - 2013", "ee-qualifying-symbols-classic"),
];

pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    stencil_aliases: &STENCIL_ALIASES,
    series: &[
        ("ee-fundamental-items", 930),
        ("ee-fundamental-items-classic", 931),
        ("ee-semiconductors", 932),
        ("ee-semiconductors-classic", 933),
        ("ee-switches-relays", 934),
        ("ee-switches-relays-classic", 935),
        ("ee-transmission-paths", 936),
        ("ee-transmission-paths-classic", 937),
        ("ee-qualifying-symbols", 938),
        ("ee-qualifying-symbols-classic", 939),
        ("ee-ic-components", 940),
        ("ee-composite-assemblies", 941),
        ("ee-analog-digital-logic", 942),
        ("ee-maintenance-symbols", 943),
        ("ee-maps-charts", 944),
        ("ee-rotating-mechanical", 945),
        ("ee-telecom", 946),
        ("ee-terminals-connectors", 947),
        ("ee-transformers-windings", 948),
        ("ee-vhf-uhf-shf", 949),
    ],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};

/// One stencil of the family: its id, its masters and its Quick Shapes.
const fn ee(id: &'static str, masters: &'static [MasterSpec], quick: &'static [&'static str]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&tables::STENCIL_NAMES, id), &tree::ELECTRICAL, masters).quick(quick)
}

/// The facts and the builder table of master `id`; `None` for a master of another family.
fn figure_of(id: &str) -> Option<(&'static Ee, look::Builders)> {
    if !id.starts_with("ee-") {
        return None;
    }
    FIGURES.iter().find_map(|(facts, builders)| facts.iter().find(|e| e.facts.id == id).map(|e| (e, *builders)))
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((ee, builders)) = figure_of(spec.id) {
        look::finish(ee, builders, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_engineering_electrical/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_engineering_electrical/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
