//! The Building Plan stencils: Resources, Walls, Doors and Windows, Walls, Shell and Structure, Building Core, Electrical and Telecom, Office
//! Furniture, Office Accessories, Office Equipment, Cubicles, Furniture, Appliances, Bath and Kitchen Plan, Cabinets and the three crime-scene
//! stencils (Evidence, Indoor, Outdoor): 453 masters in 16 stencils, series 640 to 655, and the nine older files as "(Classic)" stencils of their own
//! (211 masters, series 656 to 664).
//!
//! What `/*.md` observed of each master (fields M1 to M14) is data in [`tables`], written from the specs, and every drawing is
//! DiaCraft's own ([`looks`], M18). The stencils are drawn to scale: `stencil/model/scale/table.rs` gives each its scale
//! (MAPSCALE), and a master's size is the spec's, on paper or in drawing units as the table's row reads it. The rules are.

mod evidence;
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
    stencil_aliases: &tables::STENCIL_TITLES,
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
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_building/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_building/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
