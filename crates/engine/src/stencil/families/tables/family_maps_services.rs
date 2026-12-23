//! The building services, plant and security stencils: HVAC Ductwork, HVAC Equipment, Registers Grills and Diffusers, HVAC Controls, HVAC Controls
//! Equipment, Plumbing, the four Pipes and Valves stencils, Shop Floor - Machines and Equipment, Warehouse - Shipping and Receiving, Shop Floor -
//! Storage and Distribution, Alarm and Access Control, Initiation and Annunciation and Video Surveillance: 346 masters in 16 stencils, series 910 to
//! 925.
//!
//! What `/*.md` observed of each master (fields M1 to M14) is data in [`tables`], written from the specs, every drawing is
//! DiaCraft's own ([`looks`], M18), and `stencil/model/scale/table.rs` gives each stencil its scale (MAPSCALE). [`finish`] writes the ports
//! and the ducts' size rows, and ducts join by `hooks::duct_join` (item 6).
//! **Corner letters** (ours): a security symbol's corner letters are drawn from its Shape Data (mount type top right,
//! technology bottom right, function bottom left), each the letters before " - " of the row's value.

mod finish;
mod looks;
mod spec;
mod tables;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::{MasterSpec, Units};

/// The registration of the family.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &tables::STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_services/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_services/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
